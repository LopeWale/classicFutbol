# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 3-1-2 | +0.33 (1.75) | +0.00 / +0.67 | 45.71 | 49.95 |
| 11v11 | professional vs semi_pro | 6 | 2-2-2 | +0.17 (1.17) | +0.33 / +0.00 | 41.71 | 40.11 |
| 11v11 | world_class vs professional | 6 | 5-0-1 | +0.83 (1.47) | +1.33 / +0.33 | 58.13 | 62.47 |
| 11v11 | legendary vs world_class | 6 | 3-2-1 | +0.17 (1.17) | +0.33 / +0.00 | 48.39 | 52.04 |
| 11v11 | legendary vs amateur | 6 | 5-1-0 | +2.00 (1.55) | +2.67 / +1.33 | 78.31 | 75.39 |
| 5v5 | semi_pro vs amateur | 6 | 5-0-1 | +3.67 (4.18) | +0.67 / +6.67 | 50.08 | 55.94 |
| 5v5 | professional vs semi_pro | 6 | 4-0-2 | +1.17 (2.32) | +2.00 / +0.33 | 53.34 | 54.83 |
| 5v5 | world_class vs professional | 6 | 6-0-0 | +4.83 (2.32) | +5.67 / +4.00 | 59.82 | 65.11 |
| 5v5 | legendary vs world_class | 6 | 5-0-1 | +2.00 (1.67) | +1.00 / +3.00 | 46.36 | 42.26 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +10.50 (2.74) | +8.67 / +12.33 | 66.45 | 74.42 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 4 | H | 1-1 | 7-12 | 1.39-1.78 | 36.84 | 43.93 |
| 11v11 | semi_pro vs amateur | 5 | H | 1-2 | 9-8 | 1.60-1.28 | 52.94 | 55.62 |
| 11v11 | semi_pro vs amateur | 6 | H | 1-0 | 13-8 | 3.11-1.58 | 61.90 | 66.28 |
| 11v11 | semi_pro vs amateur | 4 | A | 1-3 | 2-8 | 0.30-0.97 | 20 | 23.74 |
| 11v11 | semi_pro vs amateur | 5 | A | 1-0 | 4-8 | 0.50-1.51 | 33.33 | 25.09 |
| 11v11 | semi_pro vs amateur | 6 | A | 3-0 | 9-4 | 2.23-0.39 | 69.23 | 85.07 |
| 11v11 | professional vs semi_pro | 4 | H | 2-3 | 10-9 | 2.23-2.71 | 52.63 | 45.14 |
| 11v11 | professional vs semi_pro | 5 | H | 0-0 | 5-8 | 0.78-1.11 | 38.46 | 41.29 |
| 11v11 | professional vs semi_pro | 6 | H | 3-1 | 15-11 | 3.88-1.72 | 57.69 | 69.29 |
| 11v11 | professional vs semi_pro | 4 | A | 1-1 | 2-10 | 0.50-2.18 | 16.67 | 18.68 |
| 11v11 | professional vs semi_pro | 5 | A | 0-1 | 2-5 | 0.18-1.61 | 28.57 | 9.85 |
| 11v11 | professional vs semi_pro | 6 | A | 2-1 | 9-7 | 1.60-1.23 | 56.25 | 56.42 |
| 11v11 | world_class vs professional | 4 | H | 3-1 | 5-7 | 1.14-1.22 | 41.67 | 48.24 |
| 11v11 | world_class vs professional | 5 | H | 2-1 | 7-3 | 1.63-0.22 | 70 | 88.18 |
| 11v11 | world_class vs professional | 6 | H | 2-1 | 4-6 | 1.10-1.00 | 40 | 52.59 |
| 11v11 | world_class vs professional | 4 | A | 1-0 | 11-4 | 1.94-0.49 | 73.33 | 79.76 |
| 11v11 | world_class vs professional | 5 | A | 0-2 | 4-3 | 0.44-0.57 | 57.14 | 43.22 |
| 11v11 | world_class vs professional | 6 | A | 2-0 | 8-4 | 1.21-0.71 | 66.67 | 62.83 |
| 11v11 | legendary vs world_class | 4 | H | 2-1 | 7-4 | 1.54-0.58 | 63.64 | 72.57 |
| 11v11 | legendary vs world_class | 5 | H | 1-1 | 6-5 | 0.85-0.57 | 54.55 | 59.81 |
| 11v11 | legendary vs world_class | 6 | H | 1-1 | 4-5 | 0.64-0.64 | 44.44 | 50.01 |
| 11v11 | legendary vs world_class | 4 | A | 1-0 | 6-3 | 1.27-0.56 | 66.67 | 69.51 |
| 11v11 | legendary vs world_class | 5 | A | 0-2 | 3-4 | 0.29-0.63 | 42.86 | 31.62 |
| 11v11 | legendary vs world_class | 6 | A | 2-1 | 2-9 | 0.46-1.13 | 18.18 | 28.74 |
| 11v11 | legendary vs amateur | 4 | H | 4-0 | 11-1 | 2.99-0.80 | 91.67 | 78.90 |
| 11v11 | legendary vs amateur | 5 | H | 2-1 | 9-5 | 2.14-1.27 | 64.29 | 62.70 |
| 11v11 | legendary vs amateur | 6 | H | 3-0 | 13-2 | 3.05-0.28 | 86.67 | 91.60 |
| 11v11 | legendary vs amateur | 4 | A | 2-1 | 5-4 | 0.94-0.69 | 55.56 | 57.89 |
| 11v11 | legendary vs amateur | 5 | A | 3-0 | 16-4 | 3.41-1.28 | 80 | 72.70 |
| 11v11 | legendary vs amateur | 6 | A | 0-0 | 11-1 | 1.42-0.18 | 91.67 | 88.53 |
| 5v5 | semi_pro vs amateur | 4 | H | 3-4 | 18-19 | 4.47-3.23 | 48.65 | 58.02 |
| 5v5 | semi_pro vs amateur | 5 | H | 6-4 | 21-20 | 4.28-3.17 | 51.22 | 57.45 |
| 5v5 | semi_pro vs amateur | 6 | H | 6-5 | 20-29 | 4.30-7.48 | 40.82 | 36.49 |
| 5v5 | semi_pro vs amateur | 4 | A | 5-1 | 19-19 | 3.75-3.32 | 50 | 53.05 |
| 5v5 | semi_pro vs amateur | 5 | A | 14-3 | 26-24 | 6.95-3.87 | 52 | 64.21 |
| 5v5 | semi_pro vs amateur | 6 | A | 7-2 | 26-19 | 5.43-2.74 | 57.78 | 66.45 |
| 5v5 | professional vs semi_pro | 4 | H | 8-4 | 22-18 | 4.64-4.03 | 55 | 53.55 |
| 5v5 | professional vs semi_pro | 5 | H | 6-3 | 21-22 | 5.43-4.16 | 48.84 | 56.62 |
| 5v5 | professional vs semi_pro | 6 | H | 4-5 | 28-15 | 6.54-3.65 | 65.12 | 64.19 |
| 5v5 | professional vs semi_pro | 4 | A | 3-2 | 19-15 | 3.79-2.84 | 55.88 | 57.22 |
| 5v5 | professional vs semi_pro | 5 | A | 3-5 | 24-26 | 5.07-5.85 | 48 | 46.44 |
| 5v5 | professional vs semi_pro | 6 | A | 4-2 | 17-19 | 3.63-3.49 | 47.22 | 50.97 |
| 5v5 | world_class vs professional | 4 | H | 7-0 | 12-8 | 2.95-1.73 | 60 | 63.07 |
| 5v5 | world_class vs professional | 5 | H | 5-3 | 13-14 | 3.15-2.67 | 48.15 | 54.08 |
| 5v5 | world_class vs professional | 6 | H | 8-0 | 15-7 | 3.72-0.95 | 68.18 | 79.63 |
| 5v5 | world_class vs professional | 4 | A | 6-1 | 19-7 | 4.75-1.08 | 73.08 | 81.44 |
| 5v5 | world_class vs professional | 5 | A | 3-0 | 11-10 | 1.92-1.58 | 52.38 | 54.87 |
| 5v5 | world_class vs professional | 6 | A | 5-1 | 12-9 | 2.63-1.94 | 57.14 | 57.56 |
| 5v5 | legendary vs world_class | 4 | H | 3-1 | 7-12 | 1.48-2.61 | 36.84 | 36.14 |
| 5v5 | legendary vs world_class | 5 | H | 4-5 | 8-15 | 2.28-4.41 | 34.78 | 34.13 |
| 5v5 | legendary vs world_class | 6 | H | 3-1 | 8-8 | 1.67-1.87 | 50 | 47.19 |
| 5v5 | legendary vs world_class | 4 | A | 5-2 | 11-6 | 2.25-2.30 | 64.71 | 49.36 |
| 5v5 | legendary vs world_class | 5 | A | 4-2 | 8-10 | 1.52-1.88 | 44.44 | 44.80 |
| 5v5 | legendary vs world_class | 6 | A | 5-1 | 9-10 | 1.85-2.57 | 47.37 | 41.92 |
| 5v5 | legendary vs amateur | 4 | H | 13-2 | 25-13 | 5.75-2.27 | 65.79 | 71.68 |
| 5v5 | legendary vs amateur | 5 | H | 10-2 | 21-12 | 4.64-2.01 | 63.64 | 69.73 |
| 5v5 | legendary vs amateur | 6 | H | 7-0 | 17-13 | 4.29-1.89 | 56.67 | 69.45 |
| 5v5 | legendary vs amateur | 4 | A | 10-0 | 24-8 | 5.59-1.13 | 75 | 83.16 |
| 5v5 | legendary vs amateur | 5 | A | 13-0 | 20-10 | 4.90-1.28 | 66.67 | 79.33 |
| 5v5 | legendary vs amateur | 6 | A | 14-0 | 22-9 | 4.99-1.83 | 70.97 | 73.15 |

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
| 5v5_semi_pro_vs_amateur_10min_3x4 | 19.67 **high** / 22.67 **high** | 55.53 **high** / 41.68 | 1 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 85.02 / 84.31 |
| 5v5_amateur_vs_semi_pro_10min_3x4 | 20.67 **high** / 23.67 **high** | 26.90 **low** / 53.78 **high** | 1 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 82.89 / 86.02 |
| 5v5_professional_vs_semi_pro_10min_3x4 | 23.67 **high** / 18.33 **high** | 60.35 **high** / 37.74 **low** | 0.67 / 1 | 0.33 / 0.33 | 0 / 0 | 85.24 / 87.87 |
| 5v5_semi_pro_vs_professional_10min_3x4 | 20 **high** / 20 **high** | 41.82 / 51.49 **high** | 0.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 86.60 / 86.15 |
| 5v5_world_class_vs_professional_10min_3x4 | 13.33 **high** / 9.67 | 62.95 **high** / 52.38 **high** | 0.67 / 1 | 0 **low** / 0 **low** | 0 / 0 | 84.32 / 86.53 |
| 5v5_professional_vs_world_class_10min_3x4 | 8.67 / 14 **high** | 43.49 / 59.70 **high** | 1 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 85.05 / 84.94 |
| 5v5_legendary_vs_world_class_10min_3x4 | 7.67 **low** / 11.67 | 64.88 **high** / 45.28 | 2.33 **high** / 0.67 | 0.33 / 0.33 | 0 / 0 | 84.50 / 86.85 |
| 5v5_world_class_vs_legendary_10min_3x4 | 8.67 / 9.33 | 46.67 / 81.90 **high** | 0.67 / 2.33 **high** | 0 **low** / 0.33 | 0 / 0 | 87.67 / 84.94 |
| 5v5_legendary_vs_amateur_10min_3x4 | 21 **high** / 12.67 **high** | 53.65 **high** / 39.32 **low** | 1.67 / 1.33 | 0.33 / 0.33 | 0 / 0 | 87.33 / 87.76 |
| 5v5_amateur_vs_legendary_10min_3x4 | 9 / 22 **high** | 17.50 **low** / 67.42 **high** | 0.33 / 2 | 0.33 / 1 **high** | 0 / 0 | 85.65 / 87.15 |
| 11v11_semi_pro_vs_amateur_10min_3x4 | 9.67 **high** / 9.33 **high** | 28.04 **low** / 20.83 **low** | 0 **low** / 1.67 | 0 **low** / 1.67 **high** | 0 / 0.33 **high** | 77.04 **low** / 79.24 |
| 11v11_amateur_vs_semi_pro_10min_3x4 | 6.67 / 5 | 29.17 **low** / 47.22 | 1.33 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 78.51 / 74.15 **low** |
| 11v11_professional_vs_semi_pro_10min_3x4 | 10 **high** / 9.33 **high** | 53.33 / 47.31 | 1.33 / 1 | 1 **high** / 0 **low** | 0 / 0 | 75.40 **low** / 75.37 **low** |
| 11v11_semi_pro_vs_professional_10min_3x4 | 7.33 **high** / 4.33 | 37.62 **low** / 64.81 **high** | 1 / 1.67 | 0.33 / 1 **high** | 0 / 0 | 74.91 **low** / 72.99 **low** |
| 11v11_world_class_vs_professional_10min_3x4 | 5.33 / 5.33 | 60.48 **high** / 40.48 **low** | 1.33 / 1.67 | 0.67 **high** / 0.67 **high** | 0 / 0 | 74.65 **low** / 74.31 **low** |
| 11v11_professional_vs_world_class_10min_3x4 | 3.67 **low** / 7.67 **high** | 38.89 **low** / 26.89 **low** | 2 / 1 | 0.67 **high** / 0 **low** | 0 / 0 | 74.58 **low** / 75.59 **low** |
| 11v11_legendary_vs_world_class_10min_3x4 | 5.67 / 4.67 | 50.40 / 51.67 | 1.33 / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 77.07 **low** / 76.67 **low** |
| 11v11_world_class_vs_legendary_10min_3x4 | 5.33 / 3.67 **low** | 47.22 / 66.67 **high** | 1.67 / 1.67 | 0.33 / 0 **low** | 0 / 0.33 **high** | 74.80 **low** / 75.63 **low** |
| 11v11_legendary_vs_amateur_10min_3x4 | 11 **high** / 2.67 **low** | 55.12 **high** / 63.33 **high** | 1.33 / 2.33 **high** | 0 **low** / 1 **high** | 0 / 0 | 78.39 / 76.36 **low** |
| 11v11_amateur_vs_legendary_10min_3x4 | 3 **low** / 10.67 **high** | 75 **high** / 44.81 **low** | 2 / 1.67 | 0.67 **high** / 0.33 | 0 / 0 | 76.89 **low** / 76.89 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `751b48743741755d` | |
| 5 | `22938a3f27767489` | |
| 6 | `cb2924d4e6201c95` | |

Match meta (mean over seeds): goals_total = 9.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 89.96, shots_total = 42.33, ticks_simulated = 40043.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 5 | 4.33 | **4.67** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 84.70 | 86.86 | **85.78** |
| possession_pct | 49.13 | 50.87 | **50** |
| shots | 19.67 | 22.67 | **21.17** |
| shots_on_target | 11 | 9.33 | **10.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 19.67 | 22.67 | **21.17** |
| goals_per_shot | 0.25 | 0.19 | **0.22** |
| mean_distance_m | 10.41 | 11.48 | **10.94** |
| outside_box_pct | 45.50 | 52.06 | **48.78** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 19.66 | 22.66 | **21.16** |
| sot_pct | 55.53 | 41.68 | **48.60** |
| xg | 4.35 | 4.63 | **4.49** |
| xg_per_10min | 4.35 | 4.63 | **4.49** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.6 | 137.6 | **142.6** |
| clearances_per_10min | 3.00 | 1.33 | **2.17** |
| completion.ground_pct | 92.33 | 87.96 | **90.15** |
| completion.lofted_pct | 47.62 | 58.92 | **53.27** |
| completion.switch_pct | 8.33 | 50 | **29.17** |
| completion.through_pct | 79.91 | 80.65 | **80.28** |
| completion_pct | 85.02 | 84.31 | **84.67** |
| forward_share_pct | 56.09 | 55.73 | **55.91** |
| ground_share_pct | 56.14 | 73.40 | **64.77** |
| intercepted_pct | 13.13 | 11.64 | **12.38** |
| lofted_share_pct | 5.65 | 5.56 | **5.60** |
| mean_length_m | 12.59 | 12.25 | **12.42** |
| restart_passes_per_10min | 15.99 | 16.99 | **16.49** |
| switch_share_pct | 1.54 | 1.16 | **1.35** |
| through_share_pct | 38.21 | 21.04 | **29.63** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.33 | 20.66 | **17.99** |
| interceptions_per_10min | 15.99 | 19.32 | **17.66** |
| tackle_attempts_per_10min | 18.66 | 8.66 | **13.66** |
| tackle_success_pct | 59.46 | 81.75 | **70.60** |
| tackles_won_per_10min | 10.66 | 7.00 | **8.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.37 | **0.38** |
| closing_down_median_s | 0.09 | 0.18 | **0.14** |
| closing_down_unpressed_pct | 41.99 | 42.75 | **42.37** |
| pressure_share_pct | 38.34 | 39.20 | **38.77** |
| receptions_per_10min | 159.3 | 170.9 | **165.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 21.00 | 21.21 | **21.11** |
| goals_within_10s_per_10min | 1.67 | 2.33 | **2.00** |
| high_turnovers_won_per_10min | 8.66 | 9.33 | **9.00** |
| shot_pct_of_high_turnovers | 51.89 | 65.15 | **58.52** |
| shots_within_10s_per_10min | 5.00 | 6.66 | **5.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 1.00 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.67 | **0.83** |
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
| carrier_episodes_per_10min | 11.66 | 11.66 | **11.66** |
| controlled_player_episodes_per_10min | 73.30 | 69.97 | **71.63** |
| episodes_per_10min | 102.0 | 102.0 | **102.0** |
| initiated_per_10min | 49.98 | 51.97 | **50.98** |
| off_ball_episodes_per_10min | 78.63 | 78.63 | **78.63** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 13.10 | 52.31 | **32.71** |
| catches | 1 | 4.33 | **2.67** |
| claims_non_save | 2 | 0.67 | **1.33** |
| dive.count | 10.33 | 8 | **9.17** |
| dive.down_max_ticks | 35.67 | 40 | **37.83** |
| dive.down_mean_ticks | 16.94 | 20.00 | **18.47** |
| dive.duration_max_ticks | 52 | 56.33 | **54.17** |
| dive.duration_mean_ticks | 26.88 | 29.24 | **28.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 9.44 | 7.50 | **8.47** |
| dive.live_ball_down.airborne_ticks_per_10min | 130.6 | 75.29 | **102.9** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 151.9 | 79.61 | **115.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 42.98 | 9.33 | **26.16** |
| dive.live_ball_down_ticks | 195 | 89 | **142** |
| dive.live_ball_down_ticks_per_10min | 194.9 | 88.94 | **141.9** |
| dive.per_10min | 10.33 | 8.00 | **9.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.06 | 60.56 | **56.31** |
| excursion_mean_s | 0 | 0.07 | **0.04** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 5 | **4** |
| goals_conceded | 4.33 | 5 | **4.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 3 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.06 | 1.73 | **1.39** |
| hands.hold_mean_s | 1.17 | 1.37 | **1.27** |
| hands.holds | 2 | 4.67 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 2.83 | 2.68 | **2.75** |
| line_dist_max_m | 5.13 | 5.32 | **5.22** |
| line_dist_mean_m | 3.05 | 3.08 | **3.07** |
| parries | 5 | 3.67 | **4.33** |
| parry_central_rest_pct | 19.44 | 0 | **9.72** |
| pct_outside_6yd | 0 | 0.01 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 8 | 8.33 | **8.17** |
| tips_over | 2 | 0.33 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.99 | 9.56 | **9.27** |
| attacking.anchor_dist_m.forward | 12.25 | 13.15 | **12.70** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.20 | **1.16** |
| attacking.anchor_dist_m.midfielder | 14.86 | 14.42 | **14.64** |
| attacking.anchor_dist_shape_m.defender | 5.22 | 5.68 | **5.45** |
| attacking.anchor_dist_shape_m.forward | 8.78 | 9.73 | **9.25** |
| attacking.anchor_dist_shape_m.midfielder | 8.94 | 8.47 | **8.70** |
| attacking.bbox_area_m2 | 353.5 | 350.1 | **351.8** |
| attacking.bbox_depth_m | 20.56 | 19.66 | **20.11** |
| attacking.bbox_width_m | 17.03 | 17.60 | **17.32** |
| attacking.length_m | 20.56 | 19.66 | **20.11** |
| attacking.nearest_mate_mean_m | 11.11 | 10.91 | **11.01** |
| attacking.nearest_mate_p10_m | 4.60 | 4.30 | **4.45** |
| attacking.pct_of_open_play | 48.26 | 51.74 | **50** |
| attacking.stretch_m | 9.87 | 9.77 | **9.82** |
| attacking.width_m | 17.03 | 17.60 | **17.32** |
| defending.anchor_dist_m.defender | 8.52 | 8.85 | **8.68** |
| defending.anchor_dist_m.forward | 14.36 | 14.73 | **14.55** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 13.16 | 13.11 | **13.14** |
| defending.anchor_dist_shape_m.defender | 7.58 | 7.70 | **7.64** |
| defending.anchor_dist_shape_m.forward | 8.81 | 8.78 | **8.79** |
| defending.anchor_dist_shape_m.midfielder | 7.11 | 6.80 | **6.95** |
| defending.bbox_area_m2 | 305.6 | 285.4 | **295.5** |
| defending.bbox_depth_m | 16.80 | 15.94 | **16.37** |
| defending.bbox_width_m | 17.50 | 17.30 | **17.40** |
| defending.length_m | 16.80 | 15.94 | **16.37** |
| defending.line_x_std_m | 4.85 | 4.38 | **4.62** |
| defending.line_x_variance_m2 | 34.73 | 28.54 | **31.64** |
| defending.nearest_mate_mean_m | 10.50 | 10.23 | **10.36** |
| defending.nearest_mate_p10_m | 5.38 | 4.95 | **5.17** |
| defending.pct_of_open_play | 51.74 | 48.26 | **50** |
| defending.pct_outfield_behind_ball | 61.30 | 62.34 | **61.82** |
| defending.stretch_m | 8.85 | 8.55 | **8.70** |
| defending.swarm2_pct | 0.05 | 0.09 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.50 | 17.30 | **17.40** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.32 | 25.99 | **26.15** |
| counterpress_pct | 35.42 | 31.43 | **33.43** |
| forward_recovery_speed_mps_0_5s | 5.96 | 5.87 | **5.91** |
| forward_sprint_share_0_5s | 50.88 | 49.63 | **50.25** |
| forward_sprint_share_0_5s_7mps | 38.54 | 37.47 | **38.01** |
| forwards_staying_high_mean | 0.82 | 0.88 | **0.85** |
| in_shape_at_turnover_pct | 46.70 | 38.18 | **42.44** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.04 | **6.10** |
| mid_sprint_share_0_5s | 54.19 | 52.67 | **53.43** |
| mid_sprint_share_0_5s_7mps | 44.19 | 40.76 | **42.48** |
| outfield_stamina_end_permille | 987.4 | 983.1 | **985.2** |
| pct_outfield_behind_ball_at_3s | 55.96 | 58.81 | **57.38** |
| pct_outfield_behind_ball_at_6s | 59.09 | 64.96 | **62.02** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.57 | 12.99 | **14.78** |
| time_to_shape_s | 1.17 | 1.21 | **1.19** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.75 | 30.95 | **33.85** |
| time_to_shape_static_s | 1.16 | 1.02 | **1.09** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.37 | 22.50 | **22.43** |
| cluster_pct | 1.94 | 1.41 | **1.68** |
| depth_m | 20.95 | 20.17 | **20.56** |
| forward_options_mean | 0.21 | 0.16 | **0.19** |
| nearest_option_dist_m | 13.23 | 12.93 | **13.08** |
| open_options_mean | 1.15 | 1.16 | **1.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.66 | 61.90 | **59.78** |
| passes_completed_tracked | 123.3 | 111.7 | **117.5** |
| release_pass_completed_pct | 52.27 | 69.26 | **60.77** |
| releases_per_10min | 17.99 | 9.66 | **13.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 3.67 | **3.67** |
| ticks_with_le1_option_pct | 61.24 | 59.79 | **60.51** |
| width_m | 16.83 | 17.59 | **17.21** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.72 | 11.84 | **11.78** |
| accel_gt10_pct | 43.53 | 43.64 | **43.58** |
| accel_mean_mps2 | 11.68 | 11.78 | **11.73** |
| class_time_pct.0 | 12.27 | 12.37 | **12.32** |
| class_time_pct.1 | 7.26 | 7.12 | **7.19** |
| class_time_pct.2 | 61.23 | 61.34 | **61.29** |
| class_time_pct.3 | 19.24 | 19.17 | **19.21** |
| dspeed_max_mps_per_tick | 6.61 | 6.97 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 4.49 | 4.37 | **4.43** |
| heading_change_pct.0_10 | 98.19 | 98.20 | **98.20** |
| heading_change_pct.10_45 | 1.80 | 1.78 | **1.79** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.67 | 9.94 | **10.81** |
| lateral_accel_mean_mps2 | 7.80 | 7.63 | **7.71** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.11 | 84.36 | **91.24** |
| side_flips_by_class.0_share_pct | 44.95 | 41.76 | **43.36** |
| side_flips_by_class.1_per_player_min | 20.55 | 23.68 | **22.11** |
| side_flips_by_class.1_share_pct | 5.53 | 6.72 | **6.12** |
| side_flips_by_class.2_per_player_min | 16.99 | 16.95 | **16.97** |
| side_flips_by_class.2_share_pct | 38.87 | 41.62 | **40.24** |
| side_flips_by_class.3_per_player_min | 14.82 | 13.00 | **13.91** |
| side_flips_by_class.3_share_pct | 10.65 | 9.90 | **10.27** |
| side_flips_cause.desired_per_player_min | 12.05 | 11.03 | **11.54** |
| side_flips_cause.filter_per_player_min | 11.83 | 11.50 | **11.67** |
| side_flips_cause.limiter_per_player_min | 1.35 | 1.24 | **1.30** |
| side_flips_cause.sampler_per_player_min | 1.52 | 1.25 | **1.38** |
| side_flips_per_player_min | 26.75 | 25.01 | **25.88** |
| side_flips_schmitt_per_player_min | 40.07 | 38.57 | **39.32** |
| side_flips_speed_ge3_per_player_min | 34.97 | 32.11 | **33.54** |
| side_flips_speed_lt3_per_player_min | 10.81 | 10.92 | **10.87** |
| speed_oscillation_pct | 4.74 | 4.92 | **4.83** |
| turn_rate_mean_deg_per_s | 102.5 | 99.75 | **101.1** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 11.94 | 11.78 | **11.86** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.81 | 12.80 | **12.81** |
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
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 1.00 | 1.00 | **1.00** |
| depth.onset_closing_speed_mean_mps | 11.13 | 11.13 | **11.13** |
| depth.onset_closing_speed_shallow_mean_mps | 11.13 | 11.13 | **11.13** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.58 | 31.52 | **31.05** |
| dual_chaser_pct_of_loose | 16.30 | 15.27 | **15.79** |
| dual_chaser_ticks_per_min | 315.0 | 295.0 | **305.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.14 | 0.04 | **0.09** |
| max_simultaneous_chasers | 3 | 4 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 7.67 | **6.33** |
| headers_clear | 0.67 | 2.33 | **1.50** |
| headers_pass | 2.67 | 2.67 | **2.67** |
| headers_shot | 1.67 | 2.67 | **2.17** |
| jumps_gk | 9 | 7 | **8** |
| jumps_outfield | 14 | 13.67 | **13.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.11 | 16.37 | 31-46 |
| width_m | 17.32 | 17.40 | 35-48 |
| stretch_m | 9.82 | 8.70 | 7-16 |
| nearest_mate_mean_m | 11.01 | 10.36 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.45 | 5.17 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `c73dfe78f7d0445f` | |
| 5 | `31eaa39e48405736` | |
| 6 | `280d18b4e37d012b` | |

Match meta (mean over seeds): goals_total = 10.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 89.25, shots_total = 44.33, ticks_simulated = 40388.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 2 | 8.67 | **5.33** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 87.07 | 85.68 | **86.37** |
| possession_pct | 45.90 | 54.10 | **50** |
| shots | 20.67 | 23.67 | **22.17** |
| shots_on_target | 5.67 | 13 | **9.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20.67 | 23.67 | **22.17** |
| goals_per_shot | 0.09 | 0.36 | **0.23** |
| mean_distance_m | 12.63 | 10.15 | **11.39** |
| outside_box_pct | 62.94 | 35.36 | **49.15** |
| penalties | 0 | 0 | **0** |
| per_10min | 20.66 | 23.66 | **22.16** |
| sot_pct | 26.90 | 53.78 | **40.34** |
| xg | 3.31 | 5.38 | **4.34** |
| xg_per_10min | 3.31 | 5.38 | **4.34** |
| xg_per_shot | 0.16 | 0.22 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 124.7 | 154.0 | **139.3** |
| clearances_per_10min | 2.33 | 2.00 | **2.17** |
| completion.ground_pct | 83.73 | 90.91 | **87.32** |
| completion.lofted_pct | 65.28 | 50 | **57.64** |
| completion.switch_pct | 50 | 33.33 | **41.67** |
| completion.through_pct | 84.03 | 80.01 | **82.02** |
| completion_pct | 82.89 | 86.02 | **84.45** |
| forward_share_pct | 60.98 | 51.57 | **56.27** |
| ground_share_pct | 70.86 | 63.51 | **67.19** |
| intercepted_pct | 15.23 | 10.94 | **13.09** |
| lofted_share_pct | 3.29 | 3.05 | **3.17** |
| mean_length_m | 12.53 | 12.46 | **12.50** |
| restart_passes_per_10min | 16.33 | 16.66 | **16.50** |
| switch_share_pct | 1.60 | 1.07 | **1.33** |
| through_share_pct | 25.84 | 33.43 | **29.64** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.66 | 14.67 | **18.16** |
| interceptions_per_10min | 16.66 | 19.00 | **17.83** |
| tackle_attempts_per_10min | 7.33 | 16.00 | **11.67** |
| tackle_success_pct | 90.74 | 44.19 | **67.47** |
| tackles_won_per_10min | 6.67 | 7.00 | **6.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.41 | **0.42** |
| closing_down_median_s | 0.16 | 0.17 | **0.16** |
| closing_down_unpressed_pct | 40.56 | 43.42 | **41.99** |
| pressure_share_pct | 36.52 | 34.55 | **35.54** |
| receptions_per_10min | 176.0 | 148.6 | **162.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.43 | 37.44 | **24.44** |
| goals_within_10s_per_10min | 0.67 | 4.00 | **2.33** |
| high_turnovers_won_per_10min | 5.00 | 10.67 | **7.83** |
| shot_pct_of_high_turnovers | 79.05 | 59.53 | **69.29** |
| shots_within_10s_per_10min | 4.33 | 6.67 | **5.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 1.00 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.67 | **0.83** |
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
| carrier_episodes_per_10min | 6.00 | 16.33 | **11.17** |
| controlled_player_episodes_per_10min | 59.99 | 59.99 | **59.99** |
| episodes_per_10min | 84.32 | 84.32 | **84.32** |
| initiated_per_10min | 40.00 | 44.33 | **42.16** |
| off_ball_episodes_per_10min | 61.99 | 61.99 | **61.99** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 26.92 | 36.51 | **31.72** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.67 | 2 | **1.33** |
| dive.count | 11.33 | 6 | **8.67** |
| dive.down_max_ticks | 27 | 30 | **28.50** |
| dive.down_mean_ticks | 14.83 | 20.30 | **17.57** |
| dive.duration_max_ticks | 36 | 38 | **37** |
| dive.duration_mean_ticks | 23.81 | 31.06 | **27.44** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 18.10 | 3.70 | **10.90** |
| dive.live_ball_down.airborne_ticks_per_10min | 150.0 | 76.33 | **113.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 177.7 | 88.00 | **132.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 37.00 | 10 | **23.50** |
| dive.live_ball_down_ticks | 214.7 | 98 | **156.3** |
| dive.live_ball_down_ticks_per_10min | 214.7 | 98.00 | **156.3** |
| dive.per_10min | 11.33 | 6.00 | **8.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.38 | 59.83 | **54.61** |
| excursion_mean_s | 0.11 | 0.32 | **0.21** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 3.67 | **3.50** |
| goals_conceded | 8.67 | 2 | **5.33** |
| goals_conceded_gk_gt3m_off_line | 4 | 1 | **2.50** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.61 | 1.58 | **1.59** |
| hands.hold_mean_s | 1.15 | 1.36 | **1.26** |
| hands.holds | 2.67 | 2 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.08 | 2.87 | **2.97** |
| line_dist_max_m | 5.42 | 5.80 | **5.61** |
| line_dist_mean_m | 3.05 | 3.10 | **3.08** |
| parries | 6.33 | 3.33 | **4.83** |
| parry_central_rest_pct | 11.11 | 0 | **5.56** |
| pct_outside_6yd | 0.02 | 0.05 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0.33 | **0.50** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 9.67 | 5.67 | **7.67** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.71 | 9.40 | **9.06** |
| attacking.anchor_dist_m.forward | 13.37 | 11.95 | **12.66** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.11 | **1.14** |
| attacking.anchor_dist_m.midfielder | 14.38 | 14.98 | **14.68** |
| attacking.anchor_dist_shape_m.defender | 5.20 | 4.92 | **5.06** |
| attacking.anchor_dist_shape_m.forward | 9.67 | 9.08 | **9.37** |
| attacking.anchor_dist_shape_m.midfielder | 8.64 | 8.77 | **8.71** |
| attacking.bbox_area_m2 | 339.1 | 365.3 | **352.2** |
| attacking.bbox_depth_m | 19.74 | 20.78 | **20.26** |
| attacking.bbox_width_m | 17.10 | 17.64 | **17.37** |
| attacking.length_m | 19.74 | 20.78 | **20.26** |
| attacking.nearest_mate_mean_m | 10.86 | 11.47 | **11.16** |
| attacking.nearest_mate_p10_m | 4.48 | 4.83 | **4.65** |
| attacking.pct_of_open_play | 48.56 | 51.44 | **50** |
| attacking.stretch_m | 9.66 | 10.08 | **9.87** |
| attacking.width_m | 17.10 | 17.64 | **17.37** |
| defending.anchor_dist_m.defender | 8.13 | 8.57 | **8.35** |
| defending.anchor_dist_m.forward | 15.50 | 14.30 | **14.90** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.30 | **1.32** |
| defending.anchor_dist_m.midfielder | 13.12 | 13.28 | **13.20** |
| defending.anchor_dist_shape_m.defender | 7.75 | 7.43 | **7.59** |
| defending.anchor_dist_shape_m.forward | 8.78 | 8.83 | **8.81** |
| defending.anchor_dist_shape_m.midfielder | 6.46 | 7.32 | **6.89** |
| defending.bbox_area_m2 | 289.0 | 310.3 | **299.7** |
| defending.bbox_depth_m | 16.01 | 16.66 | **16.33** |
| defending.bbox_width_m | 17.25 | 18.00 | **17.63** |
| defending.length_m | 16.01 | 16.66 | **16.33** |
| defending.line_x_std_m | 4.57 | 4.78 | **4.67** |
| defending.line_x_variance_m2 | 31.74 | 33.95 | **32.85** |
| defending.nearest_mate_mean_m | 10.18 | 10.69 | **10.44** |
| defending.nearest_mate_p10_m | 4.95 | 5.37 | **5.16** |
| defending.pct_of_open_play | 51.44 | 48.56 | **50** |
| defending.pct_outfield_behind_ball | 59.42 | 65.52 | **62.47** |
| defending.stretch_m | 8.56 | 8.92 | **8.74** |
| defending.swarm2_pct | 0.29 | 0.16 | **0.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.25 | 18.00 | **17.63** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.00 | 25.00 | **26.00** |
| counterpress_pct | 35.70 | 46.27 | **40.99** |
| forward_recovery_speed_mps_0_5s | 5.79 | 6.30 | **6.04** |
| forward_sprint_share_0_5s | 48.54 | 56.76 | **52.65** |
| forward_sprint_share_0_5s_7mps | 36.38 | 43.27 | **39.83** |
| forwards_staying_high_mean | 0.82 | 0.86 | **0.84** |
| in_shape_at_turnover_pct | 44.78 | 55.19 | **49.98** |
| mid_recovery_speed_mps_0_5s | 5.98 | 6.38 | **6.18** |
| mid_sprint_share_0_5s | 50.91 | 57.77 | **54.34** |
| mid_sprint_share_0_5s_7mps | 39.50 | 47.37 | **43.43** |
| outfield_stamina_end_permille | 995.9 | 984.6 | **990.2** |
| pct_outfield_behind_ball_at_3s | 53.82 | 57.05 | **55.43** |
| pct_outfield_behind_ball_at_6s | 64.81 | 53.67 | **59.24** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.81 | 13.92 | **17.36** |
| time_to_shape_s | 1.01 | 0.99 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 42.48 | 26.86 | **34.67** |
| time_to_shape_static_s | 1.37 | 0.95 | **1.16** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.49 | 25.41 | **23.45** |
| cluster_pct | 1.65 | 0.89 | **1.27** |
| depth_m | 20.19 | 20.87 | **20.53** |
| forward_options_mean | 0.19 | 0.14 | **0.17** |
| nearest_option_dist_m | 12.76 | 12.96 | **12.86** |
| open_options_mean | 1.25 | 1.21 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.72 | 62.02 | **61.87** |
| passes_completed_tracked | 100.7 | 129.3 | **115** |
| release_pass_completed_pct | 71.38 | 50.04 | **60.71** |
| releases_per_10min | 9.67 | 15.66 | **12.66** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.33 | 5.33 | **4.83** |
| ticks_with_le1_option_pct | 56.65 | 57.45 | **57.05** |
| width_m | 17.06 | 17.86 | **17.46** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.75 | 11.68 | **11.71** |
| accel_gt10_pct | 43.86 | 43.28 | **43.57** |
| accel_mean_mps2 | 11.71 | 11.65 | **11.68** |
| class_time_pct.0 | 11.82 | 12.22 | **12.02** |
| class_time_pct.1 | 7.87 | 6.98 | **7.43** |
| class_time_pct.2 | 61.18 | 61.78 | **61.48** |
| class_time_pct.3 | 19.12 | 19.02 | **19.07** |
| dspeed_max_mps_per_tick | 6.50 | 6.88 | **6.69** |
| heading_change_p95_deg_per_tick_gt3mps | 4.38 | 4.39 | **4.39** |
| heading_change_pct.0_10 | 98.20 | 98.30 | **98.25** |
| heading_change_pct.10_45 | 1.79 | 1.69 | **1.74** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.14 | 10.26 | **10.20** |
| lateral_accel_mean_mps2 | 7.56 | 7.80 | **7.68** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 85.55 | 97.33 | **91.44** |
| side_flips_by_class.0_share_pct | 39.63 | 45.09 | **42.36** |
| side_flips_by_class.1_per_player_min | 21.12 | 23.09 | **22.11** |
| side_flips_by_class.1_share_pct | 6.55 | 6.10 | **6.33** |
| side_flips_by_class.2_per_player_min | 18.08 | 17.30 | **17.69** |
| side_flips_by_class.2_share_pct | 43.29 | 40.57 | **41.93** |
| side_flips_by_class.3_per_player_min | 14.13 | 11.41 | **12.77** |
| side_flips_by_class.3_share_pct | 10.53 | 8.24 | **9.39** |
| side_flips_cause.desired_per_player_min | 10.45 | 12.40 | **11.43** |
| side_flips_cause.filter_per_player_min | 12.42 | 11.49 | **11.96** |
| side_flips_cause.limiter_per_player_min | 1.15 | 1.05 | **1.10** |
| side_flips_cause.sampler_per_player_min | 1.52 | 1.42 | **1.47** |
| side_flips_per_player_min | 25.55 | 26.37 | **25.96** |
| side_flips_schmitt_per_player_min | 38.90 | 38.91 | **38.91** |
| side_flips_speed_ge3_per_player_min | 33.13 | 35.40 | **34.26** |
| side_flips_speed_lt3_per_player_min | 10.97 | 8.59 | **9.78** |
| speed_oscillation_pct | 4.85 | 4.81 | **4.83** |
| turn_rate_mean_deg_per_s | 100.5 | 99.39 | **99.96** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.46 | **0.43** |
| correction_vel_corrected_p99_mps | 10.65 | 12.26 | **11.45** |
| correction_vel_corrected_pct | 0.07 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.11 | 12.94 | **12.53** |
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
| cruise_over72_pct | 30.65 | 31.40 | **31.02** |
| dual_chaser_pct_of_loose | 17.64 | 15.31 | **16.48** |
| dual_chaser_ticks_per_min | 331.0 | 287.1 | **309.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.06 | 0.07 | **0.07** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.33 | **4.17** |
| headers_clear | 1 | 1.33 | **1.17** |
| headers_pass | 2 | 0.67 | **1.33** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 9 | 8 | **8.50** |
| jumps_outfield | 10 | 9.67 | **9.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.26 | 16.33 | 31-46 |
| width_m | 17.37 | 17.63 | 35-48 |
| stretch_m | 9.87 | 8.74 | 7-16 |
| nearest_mate_mean_m | 11.16 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.65 | 5.16 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `64af6bd5d13a0f4a` | |
| 5 | `8d2132c5f3e117f4` | |
| 6 | `a0207922c2d025c8` | |

Match meta (mean over seeds): goals_total = 10, open_play_minutes = 10.00, open_play_pct_of_ticks = 89.65, shots_total = 42, ticks_simulated = 40165.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 6 | 4 | **5** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 85.77 | 88.36 | **87.06** |
| possession_pct | 48.70 | 51.30 | **50** |
| shots | 23.67 | 18.33 | **21** |
| shots_on_target | 14.33 | 7 | **10.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23.67 | 18.33 | **21** |
| goals_per_shot | 0.26 | 0.23 | **0.25** |
| mean_distance_m | 10.17 | 10.33 | **10.25** |
| outside_box_pct | 33.15 | 36.16 | **34.66** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 23.66 | 18.33 | **21.00** |
| sot_pct | 60.35 | 37.74 | **49.05** |
| xg | 5.54 | 3.95 | **4.74** |
| xg_per_10min | 5.54 | 3.95 | **4.74** |
| xg_per_shot | 0.23 | 0.22 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 165.0 | 167.0 | **166.0** |
| clearances_per_10min | 4.00 | 2 | **3.00** |
| completion.ground_pct | 88.64 | 91.49 | **90.06** |
| completion.lofted_pct | 56.94 | 58.33 | **57.64** |
| completion.switch_pct | 50 | 61.90 | **55.95** |
| completion.through_pct | 80.88 | 85.20 | **83.04** |
| completion_pct | 85.24 | 87.87 | **86.55** |
| forward_share_pct | 56.45 | 56.77 | **56.61** |
| ground_share_pct | 60.09 | 56.91 | **58.50** |
| intercepted_pct | 11.93 | 10.13 | **11.03** |
| lofted_share_pct | 2.94 | 3.73 | **3.34** |
| mean_length_m | 12.61 | 12.62 | **12.61** |
| restart_passes_per_10min | 16.66 | 15.33 | **16.00** |
| switch_share_pct | 0.36 | 1.91 | **1.13** |
| through_share_pct | 36.97 | 39.35 | **38.16** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.66 | 22.00 | **19.33** |
| interceptions_per_10min | 17.00 | 19.66 | **18.33** |
| tackle_attempts_per_10min | 23.66 | 19.33 | **21.50** |
| tackle_success_pct | 58.19 | 48.48 | **53.34** |
| tackles_won_per_10min | 13.00 | 9.33 | **11.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.38 | **0.35** |
| closing_down_median_s | 0.10 | 0.11 | **0.11** |
| closing_down_unpressed_pct | 46.08 | 42.70 | **44.39** |
| pressure_share_pct | 30.86 | 34.84 | **32.85** |
| receptions_per_10min | 190.6 | 190.6 | **190.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 16.03 | 7.87 | **11.95** |
| goals_within_10s_per_10min | 1.67 | 0.67 | **1.17** |
| high_turnovers_won_per_10min | 12.33 | 9.00 | **10.67** |
| shot_pct_of_high_turnovers | 57.53 | 49.35 | **53.44** |
| shots_within_10s_per_10min | 6.67 | 4.67 | **5.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 1.00 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.00 | **0.83** |
| fouls_per_yellow | 1 | 2 | **1.50** |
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
| carrier_episodes_per_10min | 20.33 | 14.66 | **17.50** |
| controlled_player_episodes_per_10min | 66.66 | 63.99 | **65.32** |
| episodes_per_10min | 100.3 | 100.3 | **100.3** |
| initiated_per_10min | 52.66 | 47.66 | **50.16** |
| off_ball_episodes_per_10min | 65.32 | 65.32 | **65.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 37.16 | **31.08** |
| catches | 2.33 | 4.33 | **3.33** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 8.33 | 13 | **10.67** |
| dive.down_max_ticks | 32 | 30 | **31** |
| dive.down_mean_ticks | 17.02 | 18.72 | **17.87** |
| dive.duration_max_ticks | 48 | 38.67 | **43.33** |
| dive.duration_mean_ticks | 28.33 | 27.10 | **27.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.13 | 7.41 | **6.27** |
| dive.live_ball_down.airborne_ticks_per_10min | 102.0 | 142.6 | **122.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 122.6 | 173.6 | **148.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.66 | 32.33 | **22.50** |
| dive.live_ball_down_ticks | 135.3 | 206 | **170.7** |
| dive.live_ball_down_ticks_per_10min | 135.3 | 206.0 | **170.6** |
| dive.per_10min | 8.33 | 13.00 | **10.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.82 | 52.81 | **52.82** |
| excursion_mean_s | 0.27 | 0.06 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 5.33 | **4.17** |
| goals_conceded | 4 | 6 | **5** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 2.67 | **2** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 1.63 | **1.51** |
| hands.hold_mean_s | 1.72 | 1.54 | **1.63** |
| hands.holds | 2.33 | 4.33 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 2.80 | 2.36 | **2.58** |
| line_dist_max_m | 5.56 | 5.34 | **5.45** |
| line_dist_mean_m | 3.10 | 3.05 | **3.07** |
| parries | 3.67 | 5.33 | **4.50** |
| parry_central_rest_pct | 0 | 10.37 | **5.19** |
| pct_outside_6yd | 0.04 | 0.01 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1.00 | 0.33 | **0.67** |
| saves | 7.33 | 12 | **9.67** |
| tips_over | 1.33 | 2.33 | **1.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.37 | 9.05 | **9.21** |
| attacking.anchor_dist_m.forward | 12.18 | 13.41 | **12.80** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.11 | 14.47 | **14.79** |
| attacking.anchor_dist_shape_m.defender | 4.95 | 5.32 | **5.13** |
| attacking.anchor_dist_shape_m.forward | 9.27 | 9.50 | **9.38** |
| attacking.anchor_dist_shape_m.midfielder | 9.06 | 8.42 | **8.74** |
| attacking.bbox_area_m2 | 357.8 | 349.7 | **353.7** |
| attacking.bbox_depth_m | 20.58 | 19.66 | **20.12** |
| attacking.bbox_width_m | 17.29 | 17.51 | **17.40** |
| attacking.length_m | 20.58 | 19.66 | **20.12** |
| attacking.nearest_mate_mean_m | 11.15 | 10.96 | **11.05** |
| attacking.nearest_mate_p10_m | 4.62 | 4.56 | **4.59** |
| attacking.pct_of_open_play | 48.56 | 51.44 | **50** |
| attacking.stretch_m | 9.90 | 9.71 | **9.81** |
| attacking.width_m | 17.29 | 17.51 | **17.40** |
| defending.anchor_dist_m.defender | 8.33 | 8.53 | **8.43** |
| defending.anchor_dist_m.forward | 14.39 | 15.86 | **15.13** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.34 | **1.32** |
| defending.anchor_dist_m.midfielder | 13.80 | 12.90 | **13.35** |
| defending.anchor_dist_shape_m.defender | 7.26 | 7.88 | **7.57** |
| defending.anchor_dist_shape_m.forward | 8.55 | 8.92 | **8.73** |
| defending.anchor_dist_shape_m.midfielder | 7.64 | 6.71 | **7.17** |
| defending.bbox_area_m2 | 298.0 | 265.3 | **281.6** |
| defending.bbox_depth_m | 17.43 | 15.61 | **16.52** |
| defending.bbox_width_m | 16.53 | 16.45 | **16.49** |
| defending.length_m | 17.43 | 15.61 | **16.52** |
| defending.line_x_std_m | 5.11 | 4.24 | **4.68** |
| defending.line_x_variance_m2 | 38.37 | 26.26 | **32.32** |
| defending.nearest_mate_mean_m | 10.35 | 9.78 | **10.07** |
| defending.nearest_mate_p10_m | 5.25 | 4.73 | **4.99** |
| defending.pct_of_open_play | 51.44 | 48.56 | **50** |
| defending.pct_outfield_behind_ball | 64.12 | 62.50 | **63.31** |
| defending.stretch_m | 8.78 | 8.26 | **8.52** |
| defending.swarm2_pct | 0.06 | 0.22 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.53 | 16.45 | **16.49** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.33 | 33.66 | **33.49** |
| counterpress_pct | 52.45 | 38.59 | **45.52** |
| forward_recovery_speed_mps_0_5s | 6.05 | 5.75 | **5.90** |
| forward_sprint_share_0_5s | 53.71 | 47.76 | **50.74** |
| forward_sprint_share_0_5s_7mps | 41.06 | 36.39 | **38.72** |
| forwards_staying_high_mean | 0.89 | 0.86 | **0.88** |
| in_shape_at_turnover_pct | 52.70 | 43.21 | **47.95** |
| mid_recovery_speed_mps_0_5s | 6.08 | 5.95 | **6.01** |
| mid_sprint_share_0_5s | 53.53 | 51.64 | **52.58** |
| mid_sprint_share_0_5s_7mps | 42.52 | 39.88 | **41.20** |
| outfield_stamina_end_permille | 975.9 | 986.7 | **981.3** |
| pct_outfield_behind_ball_at_3s | 64.79 | 63.23 | **64.01** |
| pct_outfield_behind_ball_at_6s | 59.72 | 61.86 | **60.79** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.11 | 11.88 | **12.50** |
| time_to_shape_s | 0.93 | 0.95 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.89 | 32.71 | **29.30** |
| time_to_shape_static_s | 0.89 | 0.74 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.24 | 23.98 | **23.61** |
| cluster_pct | 2.61 | 1.92 | **2.26** |
| depth_m | 20.76 | 20.02 | **20.39** |
| forward_options_mean | 0.23 | 0.24 | **0.23** |
| nearest_option_dist_m | 12.92 | 12.77 | **12.84** |
| open_options_mean | 1.26 | 1.33 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.61 | 63.73 | **62.17** |
| passes_completed_tracked | 138.3 | 140.7 | **139.5** |
| release_pass_completed_pct | 58.38 | 65.56 | **61.97** |
| releases_per_10min | 28.33 | 15.66 | **22.00** |
| run_abandon_per_10min | 1.00 | 0 | **0.50** |
| runs_in_behind_per_10min | 6.33 | 4.67 | **5.50** |
| ticks_with_le1_option_pct | 56.45 | 52.84 | **54.64** |
| width_m | 17.31 | 17.77 | **17.54** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.89 | 12.19 | **12.04** |
| accel_gt10_pct | 44.59 | 45.20 | **44.90** |
| accel_mean_mps2 | 11.85 | 12.11 | **11.98** |
| class_time_pct.0 | 12.16 | 12.38 | **12.27** |
| class_time_pct.1 | 7.30 | 7.56 | **7.43** |
| class_time_pct.2 | 61.89 | 60.74 | **61.31** |
| class_time_pct.3 | 18.65 | 19.32 | **18.99** |
| dspeed_max_mps_per_tick | 6.22 | 6.25 | **6.23** |
| heading_change_p95_deg_per_tick_gt3mps | 4.48 | 4.48 | **4.48** |
| heading_change_pct.0_10 | 98.15 | 98.07 | **98.11** |
| heading_change_pct.10_45 | 1.84 | 1.92 | **1.88** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.70 | 11.74 | **11.72** |
| lateral_accel_mean_mps2 | 7.99 | 7.99 | **7.99** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 101.0 | 103.4 | **102.2** |
| side_flips_by_class.0_share_pct | 43.63 | 44.37 | **44.00** |
| side_flips_by_class.1_per_player_min | 24.89 | 22.76 | **23.83** |
| side_flips_by_class.1_share_pct | 6.45 | 5.97 | **6.21** |
| side_flips_by_class.2_per_player_min | 18.59 | 18.85 | **18.72** |
| side_flips_by_class.2_share_pct | 41.00 | 39.71 | **40.35** |
| side_flips_by_class.3_per_player_min | 13.40 | 14.80 | **14.10** |
| side_flips_by_class.3_share_pct | 8.92 | 9.95 | **9.43** |
| side_flips_cause.desired_per_player_min | 12.35 | 13.42 | **12.89** |
| side_flips_cause.filter_per_player_min | 12.84 | 12.55 | **12.69** |
| side_flips_cause.limiter_per_player_min | 1.29 | 1.17 | **1.23** |
| side_flips_cause.sampler_per_player_min | 1.61 | 1.69 | **1.65** |
| side_flips_per_player_min | 28.09 | 28.83 | **28.46** |
| side_flips_schmitt_per_player_min | 40.62 | 40.75 | **40.69** |
| side_flips_speed_ge3_per_player_min | 36.83 | 37.27 | **37.05** |
| side_flips_speed_lt3_per_player_min | 10.74 | 12.15 | **11.44** |
| speed_oscillation_pct | 4.86 | 5.03 | **4.95** |
| turn_rate_mean_deg_per_s | 103.8 | 104.1 | **103.9** |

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
| correction_vel_corrected_p50_mps | 0.49 | 0.46 | **0.48** |
| correction_vel_corrected_p99_mps | 12.21 | 12.49 | **12.35** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 14.44 | 12.81 | **13.63** |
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
| cruise_over72_pct | 31.24 | 30.76 | **31.00** |
| dual_chaser_pct_of_loose | 17.15 | 17.89 | **17.52** |
| dual_chaser_ticks_per_min | 314.0 | 327.7 | **320.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.07 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.67 | **0.33** |
| mark_steal_per_defender_min | 0.20 | 0.11 | **0.15** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 6 | **5.83** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 1.67 | 1.67 | **1.67** |
| headers_shot | 3.33 | 2.67 | **3** |
| jumps_gk | 6.67 | 11 | **8.83** |
| jumps_outfield | 13.67 | 11.67 | **12.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.12 | 16.52 | 31-46 |
| width_m | 17.40 | 16.49 | 35-48 |
| stretch_m | 9.81 | 8.52 | 7-16 |
| nearest_mate_mean_m | 11.05 | 10.07 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.59 | 4.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `b208df1ec2013b60` | |
| 5 | `a169a1fcbf793ea3` | |
| 6 | `4f9d0c46aef7f351` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10, open_play_pct_of_ticks = 92.76, shots_total = 40, ticks_simulated = 38813.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 3 | 3.33 | **3.17** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 87.51 | 85.77 | **86.64** |
| possession_pct | 49.70 | 50.30 | **50** |
| shots | 20 | 20 | **20** |
| shots_on_target | 8.67 | 10.33 | **9.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20 | 20 | **20** |
| goals_per_shot | 0.14 | 0.17 | **0.16** |
| mean_distance_m | 10.85 | 10.24 | **10.54** |
| outside_box_pct | 44.63 | 21.60 | **33.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 20 | 20 | **20** |
| sot_pct | 41.82 | 51.49 | **46.65** |
| xg | 4.06 | 4.17 | **4.11** |
| xg_per_10min | 4.06 | 4.17 | **4.11** |
| xg_per_shot | 0.20 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162 | 184.7 | **173.3** |
| clearances_per_10min | 1 | 1.67 | **1.33** |
| completion.ground_pct | 91.57 | 95.06 | **93.32** |
| completion.lofted_pct | 55.56 | 48.74 | **52.15** |
| completion.switch_pct | 63.33 | 16.67 | **40** |
| completion.through_pct | 82.82 | 79.76 | **81.29** |
| completion_pct | 86.60 | 86.15 | **86.37** |
| forward_share_pct | 56.13 | 54.41 | **55.27** |
| ground_share_pct | 60.04 | 53.90 | **56.97** |
| intercepted_pct | 12.17 | 11.89 | **12.03** |
| lofted_share_pct | 5.06 | 5.71 | **5.39** |
| mean_length_m | 12.04 | 12.60 | **12.32** |
| restart_passes_per_10min | 12 | 12.67 | **12.33** |
| switch_share_pct | 2.41 | 1.79 | **2.10** |
| through_share_pct | 34.90 | 40.39 | **37.64** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.33 | 18 | **20.67** |
| interceptions_per_10min | 22 | 19.67 | **20.83** |
| tackle_attempts_per_10min | 25 | 24.67 | **24.83** |
| tackle_success_pct | 42.08 | 51.81 | **46.95** |
| tackles_won_per_10min | 11 | 13 | **12** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.35 | **0.36** |
| closing_down_median_s | 0.11 | 0.07 | **0.09** |
| closing_down_unpressed_pct | 47.18 | 42.46 | **44.82** |
| pressure_share_pct | 35.06 | 33.46 | **34.26** |
| receptions_per_10min | 207.3 | 187.7 | **197.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 11.88 | **7.61** |
| goals_within_10s_per_10min | 0.33 | 1.67 | **1** |
| high_turnovers_won_per_10min | 7 | 14.33 | **10.67** |
| shot_pct_of_high_turnovers | 30.83 | 45.42 | **38.13** |
| shots_within_10s_per_10min | 3.33 | 7 | **5.17** |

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
| carrier_episodes_per_10min | 17.67 | 17 | **17.33** |
| controlled_player_episodes_per_10min | 75.33 | 78.67 | **77** |
| episodes_per_10min | 110 | 110 | **110** |
| initiated_per_10min | 47.33 | 62.67 | **55** |
| off_ball_episodes_per_10min | 75.33 | 75.33 | **75.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.03 | 36.19 | **38.61** |
| catches | 3.67 | 4.33 | **4** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 11 | 11.67 | **11.33** |
| dive.down_max_ticks | 38.67 | 40.67 | **39.67** |
| dive.down_mean_ticks | 15.88 | 16.23 | **16.05** |
| dive.duration_max_ticks | 54.33 | 57 | **55.67** |
| dive.duration_mean_ticks | 26.28 | 29.57 | **27.93** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 16.20 | 7.47 | **11.84** |
| dive.live_ball_down.airborne_ticks_per_10min | 116.7 | 133 | **124.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 148.3 | 168.3 | **158.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 4.33 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 23 | 23.33 | **23.17** |
| dive.live_ball_down_ticks | 171.3 | 196 | **183.7** |
| dive.live_ball_down_ticks_per_10min | 171.3 | 196 | **183.7** |
| dive.per_10min | 11 | 11.67 | **11.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.66 | 55.12 | **53.89** |
| excursion_mean_s | 0.36 | 0.27 | **0.32** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 5 | 5 | **5** |
| goals_conceded | 3.33 | 3 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 2 | 2.33 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.97 | 2.05 | **2.01** |
| hands.hold_mean_s | 1.30 | 1.48 | **1.39** |
| hands.holds | 4.33 | 5 | **4.67** |
| line_dist_at_conceded_shot_mean_m | 3.28 | 2.97 | **3.12** |
| line_dist_max_m | 5.72 | 5.50 | **5.61** |
| line_dist_mean_m | 3.07 | 3.12 | **3.10** |
| parries | 4.33 | 4.67 | **4.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.08 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 9.67 | 11.33 | **10.50** |
| tips_over | 1.67 | 2.33 | **2** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.05 | 9.47 | **9.26** |
| attacking.anchor_dist_m.forward | 12.80 | 12.22 | **12.51** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.46 | 14.99 | **15.23** |
| attacking.anchor_dist_shape_m.defender | 5.15 | 5.13 | **5.14** |
| attacking.anchor_dist_shape_m.forward | 9.20 | 9.18 | **9.19** |
| attacking.anchor_dist_shape_m.midfielder | 9.38 | 8.96 | **9.17** |
| attacking.bbox_area_m2 | 339.6 | 366.4 | **353.0** |
| attacking.bbox_depth_m | 20.09 | 20.45 | **20.27** |
| attacking.bbox_width_m | 16.90 | 17.74 | **17.32** |
| attacking.length_m | 20.09 | 20.45 | **20.27** |
| attacking.nearest_mate_mean_m | 10.82 | 11.26 | **11.04** |
| attacking.nearest_mate_p10_m | 4.28 | 4.47 | **4.38** |
| attacking.pct_of_open_play | 50.06 | 49.94 | **50** |
| attacking.stretch_m | 9.71 | 10.00 | **9.86** |
| attacking.width_m | 16.90 | 17.74 | **17.32** |
| defending.anchor_dist_m.defender | 8.15 | 8.34 | **8.25** |
| defending.anchor_dist_m.forward | 15.57 | 14.51 | **15.04** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.29 | **1.31** |
| defending.anchor_dist_m.midfielder | 14.02 | 13.99 | **14.01** |
| defending.anchor_dist_shape_m.defender | 7.44 | 7.11 | **7.27** |
| defending.anchor_dist_shape_m.forward | 8.80 | 8.64 | **8.72** |
| defending.anchor_dist_shape_m.midfielder | 7.70 | 7.70 | **7.70** |
| defending.bbox_area_m2 | 261.0 | 295.7 | **278.3** |
| defending.bbox_depth_m | 15.86 | 16.95 | **16.41** |
| defending.bbox_width_m | 16.15 | 16.80 | **16.48** |
| defending.length_m | 15.86 | 16.95 | **16.41** |
| defending.line_x_std_m | 4.41 | 5.03 | **4.72** |
| defending.line_x_variance_m2 | 28.82 | 37.10 | **32.96** |
| defending.nearest_mate_mean_m | 9.70 | 10.29 | **10.00** |
| defending.nearest_mate_p10_m | 4.86 | 4.89 | **4.87** |
| defending.pct_of_open_play | 49.94 | 50.06 | **50** |
| defending.pct_outfield_behind_ball | 62.39 | 61.34 | **61.86** |
| defending.stretch_m | 8.28 | 8.72 | **8.50** |
| defending.swarm2_pct | 0.14 | 0.04 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.15 | 16.80 | **16.48** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.67 | 34 | **35.83** |
| counterpress_pct | 45.83 | 52.78 | **49.30** |
| forward_recovery_speed_mps_0_5s | 5.75 | 6.14 | **5.94** |
| forward_sprint_share_0_5s | 47.67 | 54.04 | **50.86** |
| forward_sprint_share_0_5s_7mps | 36.91 | 41.65 | **39.28** |
| forwards_staying_high_mean | 0.88 | 0.79 | **0.84** |
| in_shape_at_turnover_pct | 46.66 | 47.58 | **47.12** |
| mid_recovery_speed_mps_0_5s | 5.92 | 6.36 | **6.14** |
| mid_sprint_share_0_5s | 51.05 | 57.97 | **54.51** |
| mid_sprint_share_0_5s_7mps | 38.57 | 46.49 | **42.53** |
| outfield_stamina_end_permille | 991.2 | 977.2 | **984.2** |
| pct_outfield_behind_ball_at_3s | 61.59 | 55.90 | **58.75** |
| pct_outfield_behind_ball_at_6s | 66.32 | 63.84 | **65.08** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.70 | 17.96 | **17.83** |
| time_to_shape_s | 0.94 | 1.07 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 32.60 | 36.85 | **34.73** |
| time_to_shape_static_s | 1.09 | 0.71 | **0.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.38 | 23.36 | **23.37** |
| cluster_pct | 2.23 | 1.44 | **1.84** |
| depth_m | 20.50 | 20.40 | **20.45** |
| forward_options_mean | 0.20 | 0.18 | **0.19** |
| nearest_option_dist_m | 12.78 | 12.90 | **12.84** |
| open_options_mean | 1.22 | 1.22 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.37 | 61.78 | **62.08** |
| passes_completed_tracked | 136.7 | 154.3 | **145.5** |
| release_pass_completed_pct | 74.90 | 61.61 | **68.25** |
| releases_per_10min | 15 | 31.33 | **23.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 5.67 | 5.33 | **5.50** |
| ticks_with_le1_option_pct | 57.16 | 57.51 | **57.33** |
| width_m | 16.47 | 17.56 | **17.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.02 | 12.07 | **12.05** |
| accel_gt10_pct | 44.84 | 44.84 | **44.84** |
| accel_mean_mps2 | 11.94 | 12.01 | **11.98** |
| class_time_pct.0 | 12.14 | 12.61 | **12.37** |
| class_time_pct.1 | 7.87 | 7.08 | **7.48** |
| class_time_pct.2 | 60.77 | 61.36 | **61.07** |
| class_time_pct.3 | 19.21 | 18.94 | **19.08** |
| dspeed_max_mps_per_tick | 6.85 | 6.76 | **6.81** |
| heading_change_p95_deg_per_tick_gt3mps | 4.47 | 4.55 | **4.51** |
| heading_change_pct.0_10 | 98.09 | 98.10 | **98.09** |
| heading_change_pct.10_45 | 1.90 | 1.89 | **1.90** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 12.36 | 12.25 | **12.31** |
| lateral_accel_mean_mps2 | 7.89 | 8.17 | **8.03** |
| reversals_per_player_min | 0.02 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.58 | 102.4 | **99.48** |
| side_flips_by_class.0_share_pct | 40.81 | 43.91 | **42.36** |
| side_flips_by_class.1_per_player_min | 23.35 | 27.39 | **25.37** |
| side_flips_by_class.1_share_pct | 6.38 | 6.56 | **6.47** |
| side_flips_by_class.2_per_player_min | 19.52 | 19.69 | **19.60** |
| side_flips_by_class.2_share_pct | 41.33 | 41.13 | **41.23** |
| side_flips_by_class.3_per_player_min | 17.14 | 13.01 | **15.08** |
| side_flips_by_class.3_share_pct | 11.47 | 8.40 | **9.93** |
| side_flips_cause.desired_per_player_min | 13.04 | 13.57 | **13.30** |
| side_flips_cause.filter_per_player_min | 12.66 | 12.54 | **12.60** |
| side_flips_cause.limiter_per_player_min | 1.22 | 1.43 | **1.32** |
| side_flips_cause.sampler_per_player_min | 1.80 | 1.82 | **1.81** |
| side_flips_per_player_min | 28.72 | 29.35 | **29.04** |
| side_flips_schmitt_per_player_min | 40.93 | 41.45 | **41.19** |
| side_flips_speed_ge3_per_player_min | 37.41 | 38.66 | **38.03** |
| side_flips_speed_lt3_per_player_min | 12.11 | 11.27 | **11.69** |
| speed_oscillation_pct | 5.09 | 5.05 | **5.07** |
| turn_rate_mean_deg_per_s | 104.6 | 105.8 | **105.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 12.35 | 12.52 | **12.44** |
| correction_vel_corrected_pct | 0.11 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.86 | 13.14 | **13.00** |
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
| opponent.ticks_per_min | 0.20 | 0.20 | **0.20** |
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
| depth.mean_cm | 0.71 | 0.71 | **0.71** |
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
| cruise_over72_pct | 30.65 | 32.40 | **31.53** |
| dual_chaser_pct_of_loose | 18.27 | 16.56 | **17.42** |
| dual_chaser_ticks_per_min | 335.7 | 304.7 | **320.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.40 | **0.20** |
| mark_steal_per_defender_min | 0.10 | 0.03 | **0.07** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8 | 5 | **6.50** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 4.33 | 3 | **3.67** |
| headers_shot | 2.33 | 1.67 | **2** |
| jumps_gk | 7.67 | 12 | **9.83** |
| jumps_outfield | 17.67 | 17.67 | **17.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.27 | 16.41 | 31-46 |
| width_m | 17.32 | 16.48 | 35-48 |
| stretch_m | 9.86 | 8.50 | 7-16 |
| nearest_mate_mean_m | 11.04 | 10.00 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.38 | 4.87 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `81dc692bc5aeb587` | |
| 5 | `179d1cd9c258a7ca` | |
| 6 | `a5c91475584b2ffb` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10, open_play_pct_of_ticks = 92.23, shots_total = 23, ticks_simulated = 39032.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 6.67 | 1 | **3.83** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 84.17 | 87.42 | **85.80** |
| possession_pct | 52.01 | 47.99 | **50** |
| shots | 13.33 | 9.67 | **11.50** |
| shots_on_target | 8.33 | 5 | **6.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.33 | 9.67 | **11.50** |
| goals_per_shot | 0.50 | 0.07 | **0.29** |
| mean_distance_m | 9.60 | 11.48 | **10.54** |
| outside_box_pct | 12.69 | 51.19 | **31.94** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 13.33 | 9.67 | **11.50** |
| sot_pct | 62.95 | 52.38 | **57.66** |
| xg | 3.27 | 1.78 | **2.53** |
| xg_per_10min | 3.27 | 1.78 | **2.53** |
| xg_per_shot | 0.25 | 0.18 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 208.7 | 192.7 | **200.7** |
| clearances_per_10min | 1.67 | 1.33 | **1.50** |
| completion.ground_pct | 91.37 | 89.78 | **90.57** |
| completion.lofted_pct | 59.84 | 30.56 | **45.20** |
| completion.switch_pct | 75 | 33.33 | **54.17** |
| completion.through_pct | 75.34 | 85.76 | **80.55** |
| completion_pct | 84.32 | 86.53 | **85.42** |
| forward_share_pct | 51.98 | 51.02 | **51.50** |
| ground_share_pct | 59.56 | 54.16 | **56.86** |
| intercepted_pct | 11.33 | 11.58 | **11.46** |
| lofted_share_pct | 4.63 | 2.43 | **3.53** |
| mean_length_m | 12.70 | 12.41 | **12.56** |
| restart_passes_per_10min | 5.67 | 15.33 | **10.50** |
| switch_share_pct | 1.76 | 1.21 | **1.49** |
| through_share_pct | 35.81 | 43.41 | **39.61** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 21.67 | **22.17** |
| interceptions_per_10min | 22.33 | 23.67 | **23** |
| tackle_attempts_per_10min | 38 | 24.33 | **31.17** |
| tackle_success_pct | 68.82 | 57.28 | **63.05** |
| tackles_won_per_10min | 25.67 | 13.67 | **19.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.35 | **0.34** |
| closing_down_median_s | 0.11 | 0.05 | **0.08** |
| closing_down_unpressed_pct | 44.39 | 47.02 | **45.70** |
| pressure_share_pct | 29.85 | 33.85 | **31.85** |
| receptions_per_10min | 220.7 | 228.3 | **224.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 24.44 | 2.22 | **13.33** |
| goals_within_10s_per_10min | 2.67 | 0.33 | **1.50** |
| high_turnovers_won_per_10min | 10 | 11.67 | **10.83** |
| shot_pct_of_high_turnovers | 53.89 | 21.11 | **37.50** |
| shots_within_10s_per_10min | 5.33 | 3 | **4.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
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
| carrier_episodes_per_10min | 15.67 | 17.67 | **16.67** |
| controlled_player_episodes_per_10min | 67.33 | 71.33 | **69.33** |
| episodes_per_10min | 101 | 101 | **101** |
| initiated_per_10min | 57 | 44 | **50.50** |
| off_ball_episodes_per_10min | 67.67 | 67.67 | **67.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 34.52 | 44.44 | **39.48** |
| catches | 2 | 1 | **1.50** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 6 | 8 | **7** |
| dive.down_max_ticks | 31 | 53 | **42** |
| dive.down_mean_ticks | 14.38 | 27.01 | **20.69** |
| dive.duration_max_ticks | 39 | 76.33 | **57.67** |
| dive.duration_mean_ticks | 25.04 | 37.64 | **31.34** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1.33 | **0.67** |
| dive.in_goal_scored_pct | 8.33 | 44.81 | **26.57** |
| dive.live_ball_down.airborne_ticks_per_10min | 79.33 | 75.67 | **77.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 90 | 80.67 | **85.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 18 | 3.67 | **10.83** |
| dive.live_ball_down_ticks | 108 | 85 | **96.50** |
| dive.live_ball_down_ticks_per_10min | 108 | 85 | **96.50** |
| dive.per_10min | 6 | 8 | **7** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.79 | 77.89 | **63.84** |
| excursion_mean_s | 0 | 0.10 | **0.05** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 1.33 | **1.83** |
| goals_conceded | 1 | 6.67 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 4.33 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.52 | 1.71 | **1.61** |
| hands.hold_mean_s | 1.37 | 1.45 | **1.41** |
| hands.holds | 2 | 1.33 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 0.88 | 3.19 | **2.03** |
| line_dist_max_m | 5.32 | 5.38 | **5.35** |
| line_dist_mean_m | 3.11 | 3.12 | **3.11** |
| parries | 3.33 | 1.67 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.02 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 5.67 | 2.67 | **4.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.15 | 8.97 | **8.56** |
| attacking.anchor_dist_m.forward | 12.48 | 11.78 | **12.13** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.10 | **1.10** |
| attacking.anchor_dist_m.midfielder | 14.27 | 15.67 | **14.97** |
| attacking.anchor_dist_shape_m.defender | 4.96 | 5.32 | **5.14** |
| attacking.anchor_dist_shape_m.forward | 8.98 | 9.86 | **9.42** |
| attacking.anchor_dist_shape_m.midfielder | 8.41 | 10.36 | **9.38** |
| attacking.bbox_area_m2 | 349.1 | 331.6 | **340.4** |
| attacking.bbox_depth_m | 20.13 | 19.28 | **19.71** |
| attacking.bbox_width_m | 17.04 | 17.00 | **17.02** |
| attacking.length_m | 20.13 | 19.28 | **19.71** |
| attacking.nearest_mate_mean_m | 10.95 | 10.79 | **10.87** |
| attacking.nearest_mate_p10_m | 4.27 | 4.57 | **4.42** |
| attacking.pct_of_open_play | 51.59 | 48.41 | **50** |
| attacking.stretch_m | 9.73 | 9.47 | **9.60** |
| attacking.width_m | 17.04 | 17.00 | **17.02** |
| defending.anchor_dist_m.defender | 7.20 | 8.06 | **7.63** |
| defending.anchor_dist_m.forward | 15.15 | 13.88 | **14.51** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.27 | **1.30** |
| defending.anchor_dist_m.midfielder | 12.62 | 14.54 | **13.58** |
| defending.anchor_dist_shape_m.defender | 7.78 | 7.00 | **7.39** |
| defending.anchor_dist_shape_m.forward | 9.28 | 8.95 | **9.12** |
| defending.anchor_dist_shape_m.midfielder | 6.85 | 8.92 | **7.88** |
| defending.bbox_area_m2 | 266.7 | 258.5 | **262.6** |
| defending.bbox_depth_m | 15.82 | 16.35 | **16.08** |
| defending.bbox_width_m | 16.09 | 15.69 | **15.89** |
| defending.length_m | 15.82 | 16.35 | **16.08** |
| defending.line_x_std_m | 4.51 | 4.75 | **4.63** |
| defending.line_x_variance_m2 | 30.58 | 31.94 | **31.26** |
| defending.nearest_mate_mean_m | 9.65 | 9.77 | **9.71** |
| defending.nearest_mate_p10_m | 3.88 | 5.09 | **4.49** |
| defending.pct_of_open_play | 48.41 | 51.59 | **50** |
| defending.pct_outfield_behind_ball | 62.15 | 64.01 | **63.08** |
| defending.stretch_m | 8.30 | 8.28 | **8.29** |
| defending.swarm2_pct | 1.09 | 0.09 | **0.59** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.09 | 15.69 | **15.89** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.67 | 47 | **41.33** |
| counterpress_pct | 64.62 | 41.99 | **53.30** |
| forward_recovery_speed_mps_0_5s | 6.09 | 5.97 | **6.03** |
| forward_sprint_share_0_5s | 53.63 | 50.46 | **52.05** |
| forward_sprint_share_0_5s_7mps | 41.24 | 39.39 | **40.31** |
| forwards_staying_high_mean | 0.92 | 0.84 | **0.88** |
| in_shape_at_turnover_pct | 48.33 | 45.98 | **47.16** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.20 | **6.13** |
| mid_sprint_share_0_5s | 53.56 | 54.67 | **54.12** |
| mid_sprint_share_0_5s_7mps | 42.40 | 42.52 | **42.46** |
| outfield_stamina_end_permille | 977.2 | 979.2 | **978.2** |
| pct_outfield_behind_ball_at_3s | 61.38 | 64.43 | **62.90** |
| pct_outfield_behind_ball_at_6s | 59.32 | 63.21 | **61.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.82 | 12.87 | **16.34** |
| time_to_shape_s | 0.99 | 0.81 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 38.46 | 27.89 | **33.18** |
| time_to_shape_static_s | 0.83 | 0.82 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.49 | 22.60 | **23.54** |
| cluster_pct | 3.73 | 2.61 | **3.17** |
| depth_m | 20.09 | 19.33 | **19.71** |
| forward_options_mean | 0.24 | 0.17 | **0.21** |
| nearest_option_dist_m | 12.70 | 12.74 | **12.72** |
| open_options_mean | 1.25 | 1.37 | **1.31** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.51 | 60.94 | **62.23** |
| passes_completed_tracked | 173.3 | 165.7 | **169.5** |
| release_pass_completed_pct | 47.90 | 69.14 | **58.52** |
| releases_per_10min | 33.67 | 37.33 | **35.50** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 5.33 | 3.67 | **4.50** |
| ticks_with_le1_option_pct | 55.98 | 51.38 | **53.68** |
| width_m | 17.07 | 17.21 | **17.14** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.94 | 12.51 | **12.72** |
| accel_gt10_pct | 48.89 | 46.43 | **47.66** |
| accel_mean_mps2 | 12.86 | 12.38 | **12.62** |
| class_time_pct.0 | 12.85 | 12.24 | **12.55** |
| class_time_pct.1 | 8.75 | 7.93 | **8.34** |
| class_time_pct.2 | 60.56 | 60.97 | **60.76** |
| class_time_pct.3 | 17.84 | 18.86 | **18.35** |
| dspeed_max_mps_per_tick | 6.69 | 6.63 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 4.66 | 4.53 | **4.59** |
| heading_change_pct.0_10 | 97.89 | 97.96 | **97.93** |
| heading_change_pct.10_45 | 2.10 | 2.03 | **2.06** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.06 | 14.13 | **14.60** |
| lateral_accel_mean_mps2 | 8.64 | 8.41 | **8.53** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 109.2 | 119.5 | **114.4** |
| side_flips_by_class.0_share_pct | 41.24 | 44.98 | **43.11** |
| side_flips_by_class.1_per_player_min | 33.64 | 26.56 | **30.10** |
| side_flips_by_class.1_share_pct | 8.64 | 6.49 | **7.56** |
| side_flips_by_class.2_per_player_min | 23.23 | 20.86 | **22.04** |
| side_flips_by_class.2_share_pct | 41.28 | 39.10 | **40.19** |
| side_flips_by_class.3_per_player_min | 16.91 | 16.25 | **16.58** |
| side_flips_by_class.3_share_pct | 8.84 | 9.43 | **9.14** |
| side_flips_cause.desired_per_player_min | 15.14 | 15.99 | **15.56** |
| side_flips_cause.filter_per_player_min | 15.58 | 13.20 | **14.39** |
| side_flips_cause.limiter_per_player_min | 1.21 | 1.31 | **1.26** |
| side_flips_cause.sampler_per_player_min | 2.13 | 2.01 | **2.07** |
| side_flips_per_player_min | 34.06 | 32.51 | **33.29** |
| side_flips_schmitt_per_player_min | 46.61 | 44.15 | **45.38** |
| side_flips_speed_ge3_per_player_min | 43.52 | 42.52 | **43.02** |
| side_flips_speed_lt3_per_player_min | 14.51 | 12.52 | **13.51** |
| speed_oscillation_pct | 5.16 | 5.10 | **5.13** |
| turn_rate_mean_deg_per_s | 112.3 | 109.1 | **110.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.38 | 12.73 | **12.55** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.09** |
| correction_vel_max_mps | 12.65 | 13.09 | **12.87** |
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
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.05 | 0.04 | **0.04** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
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
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 12.65 | 12.65 | **12.65** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.59 | 29.88 | **31.24** |
| dual_chaser_pct_of_loose | 21.45 | 17.99 | **19.72** |
| dual_chaser_ticks_per_min | 401.2 | 337.8 | **369.5** |
| engagers3_pct_of_carrier_ticks | 0.12 | 0 | **0.06** |
| engagers3_ticks_per_min | 1 | 0 | **0.50** |
| mark_steal_per_defender_min | 0.04 | 0.04 | **0.04** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 6.33 | **4.83** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 1.33 | 4.33 | **2.83** |
| headers_shot | 1.33 | 1 | **1.17** |
| jumps_gk | 6 | 4.33 | **5.17** |
| jumps_outfield | 7 | 9.67 | **8.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.71 | 16.08 | 31-46 |
| width_m | 17.02 | 15.89 | 35-48 |
| stretch_m | 9.60 | 8.29 | 7-16 |
| nearest_mate_mean_m | 10.87 | 9.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.42 | 4.49 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `4957e5b641b556ec` | |
| 5 | `2d2530c3f9b78c4a` | |
| 6 | `4359cf71f027ab42` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10, open_play_pct_of_ticks = 93.89, shots_total = 22.67, ticks_simulated = 38349

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 0.67 | 4.67 | **2.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.46 | 85.12 | **85.29** |
| possession_pct | 47.86 | 52.14 | **50** |
| shots | 8.67 | 14 | **11.33** |
| shots_on_target | 3.67 | 8.33 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 14 | **11.33** |
| goals_per_shot | 0.08 | 0.34 | **0.21** |
| mean_distance_m | 11.76 | 10.09 | **10.93** |
| outside_box_pct | 54.23 | 25.24 | **39.74** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.67 | 14 | **11.33** |
| sot_pct | 43.49 | 59.70 | **51.60** |
| xg | 1.53 | 3.10 | **2.32** |
| xg_per_10min | 1.53 | 3.10 | **2.32** |
| xg_per_shot | 0.18 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 175.7 | 222.3 | **199** |
| clearances_per_10min | 3.33 | 3.33 | **3.33** |
| completion.ground_pct | 91.28 | 90.80 | **91.04** |
| completion.lofted_pct | 48.15 | 43.33 | **45.74** |
| completion.switch_pct | 16.67 | 52.22 | **34.44** |
| completion.through_pct | 81.13 | 78.05 | **79.59** |
| completion_pct | 85.05 | 84.94 | **85.00** |
| forward_share_pct | 54.15 | 49.65 | **51.90** |
| ground_share_pct | 52.11 | 64.33 | **58.22** |
| intercepted_pct | 12.72 | 11.83 | **12.28** |
| lofted_share_pct | 3.00 | 3.63 | **3.32** |
| mean_length_m | 12.55 | 12.08 | **12.32** |
| restart_passes_per_10min | 15.33 | 6 | **10.67** |
| switch_share_pct | 1.74 | 1.54 | **1.64** |
| through_share_pct | 44.89 | 32.04 | **38.47** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.67 | 22 | **21.33** |
| interceptions_per_10min | 26 | 22 | **24** |
| tackle_attempts_per_10min | 25 | 41.67 | **33.33** |
| tackle_success_pct | 59.26 | 72.67 | **65.97** |
| tackles_won_per_10min | 14.67 | 30 | **22.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.34 | **0.33** |
| closing_down_median_s | 0.04 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 49.64 | 40.64 | **45.14** |
| pressure_share_pct | 31.73 | 32.41 | **32.07** |
| receptions_per_10min | 246.3 | 207.7 | **227** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 18.64 | **9.32** |
| goals_within_10s_per_10min | 0 | 2.67 | **1.33** |
| high_turnovers_won_per_10min | 10 | 13.33 | **11.67** |
| shot_pct_of_high_turnovers | 27.98 | 29.19 | **28.58** |
| shots_within_10s_per_10min | 3 | 4 | **3.50** |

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
| carrier_episodes_per_10min | 25.33 | 16.33 | **20.83** |
| controlled_player_episodes_per_10min | 77.33 | 72.67 | **75** |
| episodes_per_10min | 111.3 | 111.3 | **111.3** |
| initiated_per_10min | 46 | 65.33 | **55.67** |
| off_ball_episodes_per_10min | 69.67 | 69.67 | **69.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 60 | **43.89** |
| catches | 1.33 | 2.67 | **2** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 7.67 | 5.33 | **6.50** |
| dive.down_max_ticks | 54 | 41.67 | **47.83** |
| dive.down_mean_ticks | 25.38 | 19.34 | **22.36** |
| dive.duration_max_ticks | 85.67 | 59.67 | **72.67** |
| dive.duration_mean_ticks | 37.38 | 35.57 | **36.48** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0 | **0.50** |
| dive.in_goal_scored_pct | 8.47 | 6.67 | **7.57** |
| dive.live_ball_down.airborne_ticks_per_10min | 86.67 | 54.67 | **70.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 96 | 63 | **79.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 21.67 | 3.67 | **12.67** |
| dive.live_ball_down_ticks | 117.7 | 66.67 | **92.17** |
| dive.live_ball_down_ticks_per_10min | 117.7 | 66.67 | **92.17** |
| dive.per_10min | 7.67 | 5.33 | **6.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 75.08 | 71.41 | **73.25** |
| excursion_mean_s | 0 | 0 | **0** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 2.67 | **2.67** |
| goals_conceded | 4.67 | 0.67 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 0.33 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.64 | 2.06 | **2.35** |
| hands.hold_mean_s | 2.02 | 1.68 | **1.85** |
| hands.holds | 2.33 | 2.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.06 | 2.07 | **2.56** |
| line_dist_max_m | 5.35 | 5.35 | **5.35** |
| line_dist_mean_m | 3.07 | 3.09 | **3.08** |
| parries | 3 | 1.33 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0 | **0** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0 | **0** |
| rush_per_10min | 0 | 0 | **0** |
| saves | 4.33 | 4.33 | **4.33** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.40 | 8.78 | **9.09** |
| attacking.anchor_dist_m.forward | 13.05 | 13.58 | **13.32** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.35 | 14.99 | **15.17** |
| attacking.anchor_dist_shape_m.defender | 5.85 | 5.47 | **5.66** |
| attacking.anchor_dist_shape_m.forward | 10.09 | 10.04 | **10.06** |
| attacking.anchor_dist_shape_m.midfielder | 10.07 | 9.45 | **9.76** |
| attacking.bbox_area_m2 | 315.4 | 333.6 | **324.5** |
| attacking.bbox_depth_m | 18.78 | 19.56 | **19.17** |
| attacking.bbox_width_m | 16.33 | 16.61 | **16.47** |
| attacking.length_m | 18.78 | 19.56 | **19.17** |
| attacking.nearest_mate_mean_m | 10.37 | 10.64 | **10.51** |
| attacking.nearest_mate_p10_m | 4.16 | 3.89 | **4.03** |
| attacking.pct_of_open_play | 47.46 | 52.54 | **50** |
| attacking.stretch_m | 9.15 | 9.48 | **9.31** |
| attacking.width_m | 16.33 | 16.61 | **16.47** |
| defending.anchor_dist_m.defender | 8.50 | 7.78 | **8.14** |
| defending.anchor_dist_m.forward | 14.31 | 15.66 | **14.99** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.34 | **1.33** |
| defending.anchor_dist_m.midfielder | 14.87 | 13.41 | **14.14** |
| defending.anchor_dist_shape_m.defender | 7.30 | 8.10 | **7.70** |
| defending.anchor_dist_shape_m.forward | 9.51 | 9.89 | **9.70** |
| defending.anchor_dist_shape_m.midfielder | 9.43 | 7.89 | **8.66** |
| defending.bbox_area_m2 | 260.6 | 283.1 | **271.8** |
| defending.bbox_depth_m | 16.16 | 16.09 | **16.12** |
| defending.bbox_width_m | 15.81 | 16.83 | **16.32** |
| defending.length_m | 16.16 | 16.09 | **16.12** |
| defending.line_x_std_m | 4.86 | 4.99 | **4.93** |
| defending.line_x_variance_m2 | 34.24 | 38.89 | **36.56** |
| defending.nearest_mate_mean_m | 9.69 | 9.83 | **9.76** |
| defending.nearest_mate_p10_m | 4.89 | 3.91 | **4.40** |
| defending.pct_of_open_play | 52.54 | 47.46 | **50** |
| defending.pct_outfield_behind_ball | 65.72 | 65.01 | **65.36** |
| defending.stretch_m | 8.24 | 8.57 | **8.40** |
| defending.swarm2_pct | 0.24 | 2.07 | **1.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.81 | 16.83 | **16.32** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 49.33 | 39.67 | **44.50** |
| counterpress_pct | 47.28 | 61.24 | **54.26** |
| forward_recovery_speed_mps_0_5s | 5.73 | 6.24 | **5.98** |
| forward_sprint_share_0_5s | 46.51 | 55.84 | **51.17** |
| forward_sprint_share_0_5s_7mps | 35.53 | 44.58 | **40.05** |
| forwards_staying_high_mean | 0.95 | 0.90 | **0.92** |
| in_shape_at_turnover_pct | 42.18 | 45.16 | **43.67** |
| mid_recovery_speed_mps_0_5s | 6.02 | 6.13 | **6.07** |
| mid_sprint_share_0_5s | 52.12 | 53.99 | **53.06** |
| mid_sprint_share_0_5s_7mps | 40.99 | 43.00 | **41.99** |
| outfield_stamina_end_permille | 989.4 | 980.9 | **985.2** |
| pct_outfield_behind_ball_at_3s | 65.98 | 67.97 | **66.97** |
| pct_outfield_behind_ball_at_6s | 59.86 | 57.87 | **58.86** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.93 | 19.43 | **16.18** |
| time_to_shape_s | 0.85 | 0.85 | **0.85** |
| time_to_shape_static_capped_pct | 0.95 | 0 | **0.48** |
| time_to_shape_static_excluded_pct | 26.55 | 31.18 | **28.87** |
| time_to_shape_static_s | 0.76 | 0.89 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.01 | 23.99 | **23.00** |
| cluster_pct | 4.61 | 3.88 | **4.25** |
| depth_m | 18.75 | 19.59 | **19.17** |
| forward_options_mean | 0.22 | 0.22 | **0.22** |
| nearest_option_dist_m | 12.56 | 12.68 | **12.62** |
| open_options_mean | 1.28 | 1.26 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.51 | 65.97 | **63.24** |
| passes_completed_tracked | 147.3 | 186.7 | **167** |
| release_pass_completed_pct | 54.75 | 60.31 | **57.53** |
| releases_per_10min | 31.33 | 35.67 | **33.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4 | 4.67 | **4.33** |
| ticks_with_le1_option_pct | 54.82 | 56.85 | **55.84** |
| width_m | 16.30 | 16.42 | **16.36** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.60 | 12.99 | **12.80** |
| accel_gt10_pct | 47.18 | 48.63 | **47.91** |
| accel_mean_mps2 | 12.47 | 12.91 | **12.69** |
| class_time_pct.0 | 11.92 | 13.26 | **12.59** |
| class_time_pct.1 | 8.33 | 8.07 | **8.20** |
| class_time_pct.2 | 61.50 | 60.62 | **61.06** |
| class_time_pct.3 | 18.25 | 18.04 | **18.15** |
| dspeed_max_mps_per_tick | 6.50 | 6.50 | **6.50** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.66 | **4.62** |
| heading_change_pct.0_10 | 97.87 | 97.86 | **97.86** |
| heading_change_pct.10_45 | 2.12 | 2.13 | **2.13** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.93 | 15.06 | **14.49** |
| lateral_accel_mean_mps2 | 8.34 | 8.68 | **8.51** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 103.8 | 105.1 | **104.5** |
| side_flips_by_class.0_share_pct | 40.11 | 40.77 | **40.44** |
| side_flips_by_class.1_per_player_min | 28.07 | 36.05 | **32.06** |
| side_flips_by_class.1_share_pct | 7.55 | 8.52 | **8.03** |
| side_flips_by_class.2_per_player_min | 21.31 | 22.91 | **22.11** |
| side_flips_by_class.2_share_pct | 42.43 | 40.69 | **41.56** |
| side_flips_by_class.3_per_player_min | 16.79 | 19.04 | **17.92** |
| side_flips_by_class.3_share_pct | 9.91 | 10.02 | **9.97** |
| side_flips_cause.desired_per_player_min | 13.39 | 15.49 | **14.44** |
| side_flips_cause.filter_per_player_min | 14.53 | 14.96 | **14.74** |
| side_flips_cause.limiter_per_player_min | 1.14 | 1.34 | **1.24** |
| side_flips_cause.sampler_per_player_min | 1.84 | 2.37 | **2.11** |
| side_flips_per_player_min | 30.90 | 34.16 | **32.53** |
| side_flips_schmitt_per_player_min | 44.70 | 45.24 | **44.97** |
| side_flips_speed_ge3_per_player_min | 39.00 | 44.31 | **41.65** |
| side_flips_speed_lt3_per_player_min | 14.80 | 13.51 | **14.16** |
| speed_oscillation_pct | 5.14 | 5.23 | **5.19** |
| turn_rate_mean_deg_per_s | 110.7 | 112.2 | **111.5** |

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
| correction_vel_corrected_p50_mps | 0.44 | 0.42 | **0.43** |
| correction_vel_corrected_p99_mps | 13.01 | 12.39 | **12.70** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 14.27 | 12.80 | **13.54** |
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
| depth.max_cm | 0.08 | 0.08 | **0.08** |
| depth.mean_cm | 0.23 | 0.23 | **0.23** |
| depth.onset_closing_speed_mean_mps | 8.73 | 8.73 | **8.73** |
| depth.onset_closing_speed_shallow_mean_mps | 8.73 | 8.73 | **8.73** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.38 | 33.22 | **31.80** |
| dual_chaser_pct_of_loose | 18.41 | 19.69 | **19.05** |
| dual_chaser_ticks_per_min | 348.2 | 371.8 | **360.0** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0.04 | **0.02** |
| engagers3_ticks_per_min | 0.10 | 0.30 | **0.20** |
| mark_steal_per_defender_min | 0.07 | 0.07 | **0.07** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 3 | **3.50** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 2 | 1.67 | **1.83** |
| headers_shot | 1 | 0.67 | **0.83** |
| jumps_gk | 5 | 5 | **5** |
| jumps_outfield | 8.33 | 9.67 | **9** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.17 | 16.12 | 31-46 |
| width_m | 16.47 | 16.32 | 35-48 |
| stretch_m | 9.31 | 8.40 | 7-16 |
| nearest_mate_mean_m | 10.51 | 9.76 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.03 | 4.40 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `f7b5062693793356` | |
| 5 | `dc9a461cefe15d7d` | |
| 6 | `a8acf270fb754a2a` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.03, shots_total = 19.33, ticks_simulated = 38715.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 0.67 | **1.50** |
| goals | 3.33 | 2.33 | **2.83** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 84.97 | 87.63 | **86.30** |
| possession_pct | 47.23 | 52.77 | **50** |
| shots | 7.67 | 11.67 | **9.67** |
| shots_on_target | 5 | 5.33 | **5.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.67 | 11.67 | **9.67** |
| goals_per_shot | 0.43 | 0.18 | **0.31** |
| mean_distance_m | 9.36 | 9.74 | **9.55** |
| outside_box_pct | 4.76 | 14.17 | **9.46** |
| penalties | 0 | 0.67 | **0.33** |
| per_10min | 7.67 | 11.67 | **9.67** |
| sot_pct | 64.88 | 45.28 | **55.08** |
| xg | 1.81 | 2.96 | **2.39** |
| xg_per_10min | 1.81 | 2.96 | **2.39** |
| xg_per_shot | 0.24 | 0.25 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 194.3 | 217.3 | **205.8** |
| clearances_per_10min | 4.33 | 1.67 | **3.00** |
| completion.ground_pct | 87.89 | 90.26 | **89.07** |
| completion.lofted_pct | 34.44 | 45.24 | **39.84** |
| completion.switch_pct | 27.78 | 58.89 | **43.33** |
| completion.through_pct | 83.24 | 87.13 | **85.19** |
| completion_pct | 84.50 | 86.85 | **85.68** |
| forward_share_pct | 50.35 | 50.98 | **50.67** |
| ground_share_pct | 57.23 | 54.40 | **55.81** |
| intercepted_pct | 10.26 | 9.80 | **10.03** |
| lofted_share_pct | 2.64 | 4.40 | **3.52** |
| mean_length_m | 12.32 | 12.00 | **12.16** |
| restart_passes_per_10min | 12.00 | 15.33 | **13.67** |
| switch_share_pct | 1.58 | 1.57 | **1.58** |
| through_share_pct | 40.14 | 41.21 | **40.67** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 17.67 | **17.00** |
| interceptions_per_10min | 21.33 | 19.67 | **20.50** |
| tackle_attempts_per_10min | 38.33 | 37.00 | **37.67** |
| tackle_success_pct | 72.52 | 67.17 | **69.85** |
| tackles_won_per_10min | 27.33 | 25.00 | **26.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.33** |
| closing_down_median_s | 0.06 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 47.44 | 47.78 | **47.61** |
| pressure_share_pct | 34.21 | 33.18 | **33.70** |
| receptions_per_10min | 247.0 | 222.3 | **234.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 23.24 | 11.86 | **17.55** |
| goals_within_10s_per_10min | 2.00 | 1.33 | **1.67** |
| high_turnovers_won_per_10min | 9.00 | 13.33 | **11.17** |
| shot_pct_of_high_turnovers | 38.24 | 31.53 | **34.88** |
| shots_within_10s_per_10min | 3.33 | 4.67 | **4.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1.33 | **0.67** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 2.33 | 0.67 | **1.50** |
| fouls.challenge_per_10min | 2.33 | 0.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 0.67 | **1.50** |
| fouls_per_yellow | 2 | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.67 | **0.33** |
| penalties_conceded | 0.67 | 0 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23.33 | 25.00 | **24.17** |
| controlled_player_episodes_per_10min | 91.66 | 94.33 | **93.00** |
| episodes_per_10min | 136.7 | 136.7 | **136.7** |
| initiated_per_10min | 74.00 | 62.66 | **68.33** |
| off_ball_episodes_per_10min | 88.33 | 88.33 | **88.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 14.81 | 16.67 | **15.74** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 1.67 | 0 | **0.83** |
| dive.count | 6.33 | 5.33 | **5.83** |
| dive.down_max_ticks | 40.33 | 44.67 | **42.50** |
| dive.down_mean_ticks | 18.94 | 20.36 | **19.65** |
| dive.duration_max_ticks | 57 | 64.67 | **60.83** |
| dive.duration_mean_ticks | 28.87 | 29.19 | **29.03** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 14.29 | 25 | **19.64** |
| dive.live_ball_down.airborne_ticks_per_10min | 94.00 | 49.67 | **71.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 100.00 | 51.33 | **75.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 20.67 | 3.00 | **11.83** |
| dive.live_ball_down_ticks | 120.7 | 54.33 | **87.50** |
| dive.live_ball_down_ticks_per_10min | 120.7 | 54.33 | **87.50** |
| dive.per_10min | 6.33 | 5.33 | **5.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.43 | 61.31 | **57.87** |
| excursion_mean_s | 0.17 | 0.15 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 0.67 | **1.50** |
| goals_conceded | 2.33 | 3.33 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 2.67 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.78 | 0.77 | **0.77** |
| hands.hold_mean_s | 0.54 | 1.94 | **1.24** |
| hands.holds | 1.67 | 0.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.32 | 3.89 | **3.60** |
| line_dist_max_m | 5.85 | 5.58 | **5.71** |
| line_dist_mean_m | 3.07 | 3.10 | **3.09** |
| parries | 4.33 | 1.33 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.09 | 0.05 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 1.33 | **1.83** |
| rush_per_10min | 2.33 | 1.33 | **1.83** |
| saves | 5 | 2 | **3.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.31 | 9.77 | **9.04** |
| attacking.anchor_dist_m.forward | 14.05 | 13.60 | **13.82** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.77 | 17.76 | **16.26** |
| attacking.anchor_dist_shape_m.defender | 5.78 | 6.30 | **6.04** |
| attacking.anchor_dist_shape_m.forward | 10.27 | 10.95 | **10.61** |
| attacking.anchor_dist_shape_m.midfielder | 9.85 | 12.70 | **11.28** |
| attacking.bbox_area_m2 | 315.3 | 298.7 | **307.0** |
| attacking.bbox_depth_m | 18.49 | 18.44 | **18.46** |
| attacking.bbox_width_m | 16.23 | 15.71 | **15.97** |
| attacking.length_m | 18.49 | 18.44 | **18.46** |
| attacking.nearest_mate_mean_m | 10.16 | 10.08 | **10.12** |
| attacking.nearest_mate_p10_m | 3.78 | 3.64 | **3.71** |
| attacking.pct_of_open_play | 49.13 | 50.87 | **50** |
| attacking.stretch_m | 9.07 | 9.02 | **9.04** |
| attacking.width_m | 16.23 | 15.71 | **15.97** |
| defending.anchor_dist_m.defender | 8.50 | 8.36 | **8.43** |
| defending.anchor_dist_m.forward | 15.78 | 13.92 | **14.85** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.34 | **1.37** |
| defending.anchor_dist_m.midfielder | 13.37 | 16.20 | **14.79** |
| defending.anchor_dist_shape_m.defender | 8.72 | 7.74 | **8.23** |
| defending.anchor_dist_shape_m.forward | 10.46 | 9.65 | **10.06** |
| defending.anchor_dist_shape_m.midfielder | 8.53 | 11.77 | **10.15** |
| defending.bbox_area_m2 | 245.5 | 262.9 | **254.2** |
| defending.bbox_depth_m | 14.84 | 16.10 | **15.47** |
| defending.bbox_width_m | 15.76 | 15.79 | **15.77** |
| defending.length_m | 14.84 | 16.10 | **15.47** |
| defending.line_x_std_m | 4.24 | 4.96 | **4.60** |
| defending.line_x_variance_m2 | 27.74 | 35.94 | **31.84** |
| defending.nearest_mate_mean_m | 9.01 | 9.65 | **9.33** |
| defending.nearest_mate_p10_m | 2.99 | 3.94 | **3.47** |
| defending.pct_of_open_play | 50.87 | 49.13 | **50** |
| defending.pct_outfield_behind_ball | 62.98 | 64.84 | **63.91** |
| defending.stretch_m | 7.97 | 8.32 | **8.14** |
| defending.swarm2_pct | 3.73 | 2.96 | **3.34** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.76 | 15.79 | **15.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.67 | 41.00 | **39.83** |
| counterpress_pct | 54.25 | 43.78 | **49.01** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.17 | **6.13** |
| forward_sprint_share_0_5s | 53.40 | 54.04 | **53.72** |
| forward_sprint_share_0_5s_7mps | 42.47 | 42.81 | **42.64** |
| forwards_staying_high_mean | 0.84 | 0.76 | **0.80** |
| in_shape_at_turnover_pct | 49.16 | 45.34 | **47.25** |
| mid_recovery_speed_mps_0_5s | 6.15 | 6.27 | **6.21** |
| mid_sprint_share_0_5s | 54.87 | 56.70 | **55.79** |
| mid_sprint_share_0_5s_7mps | 44.62 | 46.13 | **45.38** |
| outfield_stamina_end_permille | 951.5 | 960.7 | **956.1** |
| pct_outfield_behind_ball_at_3s | 57.49 | 62.16 | **59.83** |
| pct_outfield_behind_ball_at_6s | 51.61 | 62.18 | **56.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.28 | 15.69 | **17.99** |
| time_to_shape_s | 0.92 | 0.90 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 38.07 | 24.92 | **31.49** |
| time_to_shape_static_s | 0.82 | 0.86 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.59 | 23.02 | **21.81** |
| cluster_pct | 5.46 | 7.02 | **6.24** |
| depth_m | 18.90 | 18.84 | **18.87** |
| forward_options_mean | 0.23 | 0.17 | **0.20** |
| nearest_option_dist_m | 12.51 | 12.64 | **12.58** |
| open_options_mean | 1.19 | 1.08 | **1.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.36 | 61.61 | **63.48** |
| passes_completed_tracked | 163 | 187 | **175** |
| release_pass_completed_pct | 58.06 | 65.71 | **61.89** |
| releases_per_10min | 30.33 | 34.00 | **32.17** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 5.67 | 4.00 | **4.83** |
| ticks_with_le1_option_pct | 60.44 | 65.02 | **62.73** |
| width_m | 15.56 | 15.13 | **15.35** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.34 | 13.16 | **13.25** |
| accel_gt10_pct | 50.33 | 49.24 | **49.79** |
| accel_mean_mps2 | 13.22 | 13.05 | **13.13** |
| class_time_pct.0 | 12.51 | 13.19 | **12.85** |
| class_time_pct.1 | 10.34 | 8.29 | **9.31** |
| class_time_pct.2 | 60.32 | 60.84 | **60.58** |
| class_time_pct.3 | 16.83 | 17.68 | **17.25** |
| dspeed_max_mps_per_tick | 6.31 | 6.04 | **6.17** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.61 | **4.62** |
| heading_change_pct.0_10 | 97.88 | 97.98 | **97.93** |
| heading_change_pct.10_45 | 2.11 | 2.01 | **2.06** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.75 | 15.61 | **15.68** |
| lateral_accel_mean_mps2 | 8.80 | 8.73 | **8.76** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 110.4 | 118.1 | **114.2** |
| side_flips_by_class.0_share_pct | 38.96 | 43.20 | **41.08** |
| side_flips_by_class.1_per_player_min | 32.62 | 32.04 | **32.33** |
| side_flips_by_class.1_share_pct | 9.54 | 7.37 | **8.45** |
| side_flips_by_class.2_per_player_min | 24.85 | 23.79 | **24.32** |
| side_flips_by_class.2_share_pct | 42.24 | 40.16 | **41.20** |
| side_flips_by_class.3_per_player_min | 19.51 | 18.85 | **19.18** |
| side_flips_by_class.3_share_pct | 9.25 | 9.28 | **9.26** |
| side_flips_cause.desired_per_player_min | 15.56 | 16.59 | **16.08** |
| side_flips_cause.filter_per_player_min | 16.13 | 15.19 | **15.66** |
| side_flips_cause.limiter_per_player_min | 1.39 | 1.63 | **1.51** |
| side_flips_cause.sampler_per_player_min | 2.39 | 2.63 | **2.51** |
| side_flips_per_player_min | 35.47 | 36.04 | **35.76** |
| side_flips_schmitt_per_player_min | 48.21 | 46.64 | **47.42** |
| side_flips_speed_ge3_per_player_min | 44.55 | 46.21 | **45.38** |
| side_flips_speed_lt3_per_player_min | 15.92 | 14.51 | **15.21** |
| speed_oscillation_pct | 5.27 | 5.33 | **5.30** |
| turn_rate_mean_deg_per_s | 113.3 | 110.6 | **111.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.38 | 0.37 | **0.38** |
| correction_vel_corrected_p99_mps | 12.51 | 12.76 | **12.63** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.95 | 13.58 | **13.26** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.06 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.03 | **0.01** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 6.08 | 6.08 | **6.08** |
| depth.onset_closing_speed_mean_mps | 5.56 | 5.56 | **5.56** |
| depth.onset_closing_speed_shallow_mean_mps | 5.56 | 5.56 | **5.56** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.54 | 33.31 | **32.93** |
| dual_chaser_pct_of_loose | 21.24 | 19.75 | **20.49** |
| dual_chaser_ticks_per_min | 428.3 | 397.8 | **413.0** |
| engagers3_pct_of_carrier_ticks | 0.23 | 0.22 | **0.22** |
| engagers3_ticks_per_min | 1.87 | 1.57 | **1.72** |
| mark_steal_per_defender_min | 0.18 | 0.04 | **0.11** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 4 | **4.17** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 2.33 | 2.33 | **2.33** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 5 | 3.33 | **4.17** |
| jumps_outfield | 11 | 9.67 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.46 | 15.47 | 31-46 |
| width_m | 15.97 | 15.77 | 35-48 |
| stretch_m | 9.04 | 8.14 | 7-16 |
| nearest_mate_mean_m | 10.12 | 9.33 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.71 | 3.47 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `cb5b1834afa6d9c8` | |
| 5 | `8e619d30635007b9` | |
| 6 | `7b713e803e6ed57e` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10, open_play_pct_of_ticks = 92.42, shots_total = 18, ticks_simulated = 38955.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 2.33 | **1.50** |
| goals | 1.67 | 4.67 | **3.17** |
| offsides | 0.33 | 1 | **0.67** |
| passes_completed_pct | 87.80 | 85.56 | **86.68** |
| possession_pct | 50.08 | 49.92 | **50** |
| shots | 8.67 | 9.33 | **9** |
| shots_on_target | 4 | 7.67 | **5.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 9.33 | **9** |
| goals_per_shot | 0.21 | 0.50 | **0.36** |
| mean_distance_m | 9.72 | 10.29 | **10.00** |
| outside_box_pct | 12.22 | 17.63 | **14.93** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 8.67 | 9.33 | **9** |
| sot_pct | 46.67 | 81.90 | **64.28** |
| xg | 2.25 | 1.87 | **2.06** |
| xg_per_10min | 2.25 | 1.87 | **2.06** |
| xg_per_shot | 0.28 | 0.20 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 197.7 | 223.3 | **210.5** |
| clearances_per_10min | 3.33 | 4 | **3.67** |
| completion.ground_pct | 91.11 | 91.30 | **91.20** |
| completion.lofted_pct | 45.56 | 47.78 | **46.67** |
| completion.switch_pct | 75 | 32.14 | **53.57** |
| completion.through_pct | 85.65 | 77.63 | **81.64** |
| completion_pct | 87.67 | 84.94 | **86.31** |
| forward_share_pct | 48.85 | 49.62 | **49.24** |
| ground_share_pct | 58.50 | 60.73 | **59.61** |
| intercepted_pct | 9.41 | 11.05 | **10.23** |
| lofted_share_pct | 2.87 | 3.71 | **3.29** |
| mean_length_m | 11.94 | 12.13 | **12.04** |
| restart_passes_per_10min | 18 | 10.67 | **14.33** |
| switch_share_pct | 1.16 | 2.24 | **1.70** |
| through_share_pct | 38.64 | 35.57 | **37.10** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 15 | **19.33** |
| interceptions_per_10min | 24.67 | 18.67 | **21.67** |
| tackle_attempts_per_10min | 33 | 47 | **40** |
| tackle_success_pct | 59.66 | 69.58 | **64.62** |
| tackles_won_per_10min | 20.33 | 32.67 | **26.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.30 | **0.30** |
| closing_down_median_s | 0.03 | 0.09 | **0.06** |
| closing_down_unpressed_pct | 50.59 | 47.62 | **49.10** |
| pressure_share_pct | 32.37 | 34.23 | **33.30** |
| receptions_per_10min | 248.7 | 232 | **240.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 10.75 | **7.04** |
| goals_within_10s_per_10min | 0.33 | 1.67 | **1** |
| high_turnovers_won_per_10min | 10.33 | 15.33 | **12.83** |
| shot_pct_of_high_turnovers | 18.57 | 29.76 | **24.16** |
| shots_within_10s_per_10min | 2 | 4.67 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 0.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 2.33 | **1.50** |
| fouls.challenge_per_10min | 0.67 | 1 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 2.33 | **1.50** |
| fouls_per_yellow | NaN | 3 | **3** |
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
| carrier_episodes_per_10min | 27.67 | 24.33 | **26** |
| controlled_player_episodes_per_10min | 94.67 | 91 | **92.83** |
| episodes_per_10min | 137 | 137 | **137** |
| initiated_per_10min | 64.67 | 72.33 | **68.50** |
| off_ball_episodes_per_10min | 85 | 85 | **85** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 17.78 | 41.67 | **29.72** |
| catches | 0.67 | 1.33 | **1** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 7.67 | 5.67 | **6.67** |
| dive.down_max_ticks | 37.67 | 41.33 | **39.50** |
| dive.down_mean_ticks | 22.15 | 21.83 | **21.99** |
| dive.duration_max_ticks | 51.33 | 62 | **56.67** |
| dive.duration_mean_ticks | 26.09 | 32.79 | **29.44** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 43.98 | 20.63 | **32.31** |
| dive.live_ball_down.airborne_ticks_per_10min | 73 | 70.33 | **71.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 78 | 74.33 | **76.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.67 | 13.67 | **13.67** |
| dive.live_ball_down_ticks | 91.67 | 88 | **89.83** |
| dive.live_ball_down_ticks_per_10min | 91.67 | 88 | **89.83** |
| dive.per_10min | 7.67 | 5.67 | **6.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.78 | 67.78 | **61.78** |
| excursion_mean_s | 0.36 | 0.45 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1 | 2.33 | **1.67** |
| goals_conceded | 4.67 | 1.67 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 3.67 | 1.33 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.20 | 1.49 | **1.35** |
| hands.hold_mean_s | 1.80 | 2.02 | **1.91** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 4.66 | 4.22 | **4.44** |
| line_dist_max_m | 5.71 | 6.05 | **5.88** |
| line_dist_mean_m | 3.09 | 3.08 | **3.09** |
| parries | 2.33 | 2 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.16 | 0.12 | **0.14** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 1 | **1.83** |
| rush_per_10min | 2.67 | 1 | **1.83** |
| saves | 3.33 | 3.33 | **3.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.08 | 8.71 | **8.89** |
| attacking.anchor_dist_m.forward | 13.16 | 13.47 | **13.32** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.15 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.75 | 15.16 | **15.45** |
| attacking.anchor_dist_shape_m.defender | 6.13 | 5.86 | **6.00** |
| attacking.anchor_dist_shape_m.forward | 10.29 | 10.28 | **10.29** |
| attacking.anchor_dist_shape_m.midfielder | 10.85 | 10.23 | **10.54** |
| attacking.bbox_area_m2 | 299.3 | 318.0 | **308.7** |
| attacking.bbox_depth_m | 18.21 | 18.64 | **18.43** |
| attacking.bbox_width_m | 15.83 | 16.61 | **16.22** |
| attacking.length_m | 18.21 | 18.64 | **18.43** |
| attacking.nearest_mate_mean_m | 10.00 | 10.26 | **10.13** |
| attacking.nearest_mate_p10_m | 3.80 | 3.66 | **3.73** |
| attacking.pct_of_open_play | 48.92 | 51.08 | **50** |
| attacking.stretch_m | 8.91 | 9.23 | **9.07** |
| attacking.width_m | 15.83 | 16.61 | **16.22** |
| defending.anchor_dist_m.defender | 8.49 | 8.14 | **8.32** |
| defending.anchor_dist_m.forward | 14.30 | 14.94 | **14.62** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.38 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.47 | 13.54 | **14.00** |
| defending.anchor_dist_shape_m.defender | 8.04 | 8.23 | **8.14** |
| defending.anchor_dist_shape_m.forward | 9.86 | 9.97 | **9.92** |
| defending.anchor_dist_shape_m.midfielder | 9.80 | 8.95 | **9.38** |
| defending.bbox_area_m2 | 253.9 | 255.4 | **254.6** |
| defending.bbox_depth_m | 15.74 | 15.34 | **15.54** |
| defending.bbox_width_m | 15.48 | 16.04 | **15.76** |
| defending.length_m | 15.74 | 15.34 | **15.54** |
| defending.line_x_std_m | 4.48 | 4.56 | **4.52** |
| defending.line_x_variance_m2 | 30.43 | 30.99 | **30.71** |
| defending.nearest_mate_mean_m | 9.29 | 9.31 | **9.30** |
| defending.nearest_mate_p10_m | 3.84 | 3.13 | **3.48** |
| defending.pct_of_open_play | 51.08 | 48.92 | **50** |
| defending.pct_outfield_behind_ball | 65.11 | 65.23 | **65.17** |
| defending.stretch_m | 8.10 | 8.17 | **8.13** |
| defending.swarm2_pct | 2.78 | 4.22 | **3.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.48 | 16.04 | **15.76** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 44 | 39.33 | **41.67** |
| counterpress_pct | 46.71 | 60.04 | **53.38** |
| forward_recovery_speed_mps_0_5s | 5.78 | 6.32 | **6.05** |
| forward_sprint_share_0_5s | 46.41 | 57.23 | **51.82** |
| forward_sprint_share_0_5s_7mps | 35.78 | 45.40 | **40.59** |
| forwards_staying_high_mean | 0.85 | 0.79 | **0.82** |
| in_shape_at_turnover_pct | 45.32 | 46.72 | **46.02** |
| mid_recovery_speed_mps_0_5s | 6.13 | 6.22 | **6.18** |
| mid_sprint_share_0_5s | 54.00 | 56.23 | **55.11** |
| mid_sprint_share_0_5s_7mps | 43.29 | 45.27 | **44.28** |
| outfield_stamina_end_permille | 935.7 | 967 | **951.3** |
| pct_outfield_behind_ball_at_3s | 61.23 | 59.93 | **60.58** |
| pct_outfield_behind_ball_at_6s | 64.48 | 64.47 | **64.48** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.44 | 22.39 | **18.92** |
| time_to_shape_s | 0.83 | 0.75 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.96 | 35.07 | **32.01** |
| time_to_shape_static_s | 0.68 | 0.74 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.25 | 22.01 | **22.13** |
| cluster_pct | 4.94 | 4.48 | **4.71** |
| depth_m | 18.78 | 19.02 | **18.90** |
| forward_options_mean | 0.22 | 0.25 | **0.23** |
| nearest_option_dist_m | 12.18 | 12.50 | **12.34** |
| open_options_mean | 1.16 | 1.25 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.61 | 65.01 | **63.81** |
| passes_completed_tracked | 171.7 | 188 | **179.8** |
| release_pass_completed_pct | 66.09 | 57.06 | **61.57** |
| releases_per_10min | 32.67 | 40 | **36.33** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 4.67 | 4.67 | **4.67** |
| ticks_with_le1_option_pct | 60.37 | 58.99 | **59.68** |
| width_m | 15.59 | 16.45 | **16.02** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.26 | 13.53 | **13.40** |
| accel_gt10_pct | 49.99 | 51.12 | **50.55** |
| accel_mean_mps2 | 13.11 | 13.44 | **13.28** |
| class_time_pct.0 | 12.68 | 12.74 | **12.71** |
| class_time_pct.1 | 8.99 | 9.80 | **9.39** |
| class_time_pct.2 | 60.24 | 59.54 | **59.89** |
| class_time_pct.3 | 18.09 | 17.92 | **18.01** |
| dspeed_max_mps_per_tick | 6.47 | 6.32 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.71 | **4.64** |
| heading_change_pct.0_10 | 97.87 | 97.90 | **97.89** |
| heading_change_pct.10_45 | 2.12 | 2.09 | **2.10** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 15.43 | 15.88 | **15.66** |
| lateral_accel_mean_mps2 | 8.68 | 9.04 | **8.86** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 111.5 | 117.4 | **114.4** |
| side_flips_by_class.0_share_pct | 39.89 | 40.30 | **40.10** |
| side_flips_by_class.1_per_player_min | 36.11 | 37.73 | **36.92** |
| side_flips_by_class.1_share_pct | 9.17 | 9.98 | **9.57** |
| side_flips_by_class.2_per_player_min | 24.05 | 24.29 | **24.17** |
| side_flips_by_class.2_share_pct | 40.90 | 38.99 | **39.95** |
| side_flips_by_class.3_per_player_min | 19.67 | 22.18 | **20.93** |
| side_flips_by_class.3_share_pct | 10.04 | 10.73 | **10.38** |
| side_flips_cause.desired_per_player_min | 15.77 | 16.79 | **16.28** |
| side_flips_cause.filter_per_player_min | 15.66 | 15.97 | **15.81** |
| side_flips_cause.limiter_per_player_min | 1.51 | 1.78 | **1.64** |
| side_flips_cause.sampler_per_player_min | 2.48 | 2.57 | **2.53** |
| side_flips_per_player_min | 35.42 | 37.10 | **36.26** |
| side_flips_schmitt_per_player_min | 47.31 | 48.05 | **47.68** |
| side_flips_speed_ge3_per_player_min | 44.67 | 47.25 | **45.96** |
| side_flips_speed_lt3_per_player_min | 15.68 | 15.08 | **15.38** |
| speed_oscillation_pct | 5.31 | 5.34 | **5.32** |
| turn_rate_mean_deg_per_s | 112.6 | 114.9 | **113.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.22 | 0.22 | **0.22** |
| any.depth_mean_m | 0.22 | 0.22 | **0.22** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.38 | 0.34 | **0.36** |
| correction_vel_corrected_p99_mps | 13.40 | 12.31 | **12.85** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.35 | 12.59 | **13.47** |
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
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.07 | 0.15 | **0.11** |
| teammate.events_per_min | 0.03 | 0.10 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.10 | **0.07** |
| teammate.ticks_per_min | 0.03 | 0.10 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 22.00 | 22.00 | **22.00** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.31 | 31.51 | **31.91** |
| dual_chaser_pct_of_loose | 19.52 | 20.13 | **19.83** |
| dual_chaser_ticks_per_min | 386.9 | 398.3 | **392.6** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0.12 | **0.14** |
| engagers3_ticks_per_min | 1.30 | 1.03 | **1.17** |
| mark_steal_per_defender_min | 0.18 | 0.12 | **0.15** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 4 | **4.50** |
| headers_clear | 1.33 | 0 | **0.67** |
| headers_pass | 1.67 | 2.67 | **2.17** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 2.67 | 4 | **3.33** |
| jumps_outfield | 9.67 | 8 | **8.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.43 | 15.54 | 31-46 |
| width_m | 16.22 | 15.76 | 35-48 |
| stretch_m | 9.07 | 8.13 | 7-16 |
| nearest_mate_mean_m | 10.13 | 9.30 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.73 | 3.48 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `db32719bc9e34224` | |
| 5 | `19373af9f0267b35` | |
| 6 | `9ff34296ebcc23c2` | |

Match meta (mean over seeds): goals_total = 11.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 88.90, shots_total = 33.67, ticks_simulated = 40577.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 10 | 1.33 | **5.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 86.87 | 92.16 | **89.51** |
| possession_pct | 52.08 | 47.92 | **50** |
| shots | 21 | 12.67 | **16.83** |
| shots_on_target | 11.33 | 5 | **8.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 21 | 12.67 | **16.83** |
| goals_per_shot | 0.47 | 0.11 | **0.29** |
| mean_distance_m | 9.40 | 12.57 | **10.99** |
| outside_box_pct | 15.35 | 55.13 | **35.24** |
| penalties | 0 | 0 | **0** |
| per_10min | 20.98 | 12.65 | **16.81** |
| sot_pct | 53.65 | 39.32 | **46.49** |
| xg | 4.89 | 2.06 | **3.48** |
| xg_per_10min | 4.89 | 2.06 | **3.47** |
| xg_per_shot | 0.23 | 0.16 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 198.0 | 140.8 | **169.4** |
| clearances_per_10min | 5.33 | 0.67 | **3.00** |
| completion.ground_pct | 92.26 | 86.93 | **89.59** |
| completion.lofted_pct | 67.13 | 78.33 | **72.73** |
| completion.switch_pct | 80 | 33.33 | **56.67** |
| completion.through_pct | 81.58 | 90.77 | **86.18** |
| completion_pct | 87.33 | 87.76 | **87.55** |
| forward_share_pct | 46.96 | 57.08 | **52.02** |
| ground_share_pct | 60.22 | 70.57 | **65.40** |
| intercepted_pct | 8.76 | 9.91 | **9.33** |
| lofted_share_pct | 4.56 | 2.32 | **3.44** |
| mean_length_m | 12.36 | 11.65 | **12.00** |
| restart_passes_per_10min | 9.32 | 23.30 | **16.31** |
| switch_share_pct | 1.47 | 0.92 | **1.19** |
| through_share_pct | 35.22 | 27.10 | **31.16** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 10.32 | 18.64 | **14.48** |
| interceptions_per_10min | 13.98 | 17.31 | **15.65** |
| tackle_attempts_per_10min | 39.95 | 6.66 | **23.30** |
| tackle_success_pct | 71.61 | 90.48 | **81.04** |
| tackles_won_per_10min | 28.63 | 5.99 | **17.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.35 | **0.37** |
| closing_down_median_s | 0.17 | 0.02 | **0.10** |
| closing_down_unpressed_pct | 43.06 | 51.68 | **47.37** |
| pressure_share_pct | 34.24 | 34.25 | **34.25** |
| receptions_per_10min | 172.1 | 223.7 | **197.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 29.44 | 6.67 | **18.06** |
| goals_within_10s_per_10min | 3.66 | 0.33 | **2.00** |
| high_turnovers_won_per_10min | 12.32 | 5.99 | **9.16** |
| shot_pct_of_high_turnovers | 44.72 | 36.03 | **40.38** |
| shots_within_10s_per_10min | 5.66 | 2.33 | **3.99** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 1.66 | 1 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.66 | 1.33 | **1.50** |
| fouls_per_yellow | 2 | 4 | **3** |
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
| carrier_episodes_per_10min | 14.31 | 20.30 | **17.31** |
| controlled_player_episodes_per_10min | 72.22 | 76.89 | **74.56** |
| episodes_per_10min | 114.5 | 114.5 | **114.5** |
| initiated_per_10min | 63.25 | 51.24 | **57.24** |
| off_ball_episodes_per_10min | 79.87 | 79.87 | **79.87** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 13.10 | 36.67 | **24.88** |
| catches | 1 | 1.33 | **1.17** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 5.33 | 10.33 | **7.83** |
| dive.down_max_ticks | 27.33 | 49.33 | **38.33** |
| dive.down_mean_ticks | 12.11 | 27.60 | **19.85** |
| dive.duration_max_ticks | 41.67 | 74.33 | **58** |
| dive.duration_mean_ticks | 28.19 | 38.50 | **33.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 40.40 | **24.37** |
| dive.live_ball_down.airborne_ticks_per_10min | 74.20 | 64.56 | **69.38** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 95.51 | 76.89 | **86.20** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.99 | 23.97 | **16.48** |
| dive.live_ball_down_ticks | 104.7 | 101 | **102.8** |
| dive.live_ball_down_ticks_per_10min | 104.5 | 100.9 | **102.7** |
| dive.per_10min | 5.33 | 10.32 | **7.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.31 | 76.08 | **66.19** |
| excursion_mean_s | 0.02 | 0.19 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.67 | 2 | **1.83** |
| goals_conceded | 1.33 | 10 | **5.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 6.33 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.07 | 1.14 | **1.10** |
| hands.hold_mean_s | 1.36 | 1.28 | **1.32** |
| hands.holds | 1 | 1.67 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.94 | 3.45 | **2.70** |
| line_dist_max_m | 5.42 | 5.52 | **5.47** |
| line_dist_mean_m | 3.11 | 3.06 | **3.09** |
| parries | 4.67 | 1 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.00 | 0.03 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 6.33 | 2.67 | **4.50** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.39 | 9.05 | **8.72** |
| attacking.anchor_dist_m.forward | 12.18 | 13.67 | **12.93** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.15 | **1.14** |
| attacking.anchor_dist_m.midfielder | 14.58 | 15.67 | **15.13** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 6.16 | **5.60** |
| attacking.anchor_dist_shape_m.forward | 9.34 | 10.35 | **9.84** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 11.04 | **9.88** |
| attacking.bbox_area_m2 | 363.8 | 296.1 | **329.9** |
| attacking.bbox_depth_m | 20.67 | 18.11 | **19.39** |
| attacking.bbox_width_m | 17.25 | 16.12 | **16.69** |
| attacking.length_m | 20.67 | 18.11 | **19.39** |
| attacking.nearest_mate_mean_m | 11.19 | 10.03 | **10.61** |
| attacking.nearest_mate_p10_m | 4.20 | 3.80 | **4.00** |
| attacking.pct_of_open_play | 52.22 | 47.78 | **50** |
| attacking.stretch_m | 9.91 | 8.96 | **9.43** |
| attacking.width_m | 17.25 | 16.12 | **16.69** |
| defending.anchor_dist_m.defender | 7.38 | 8.69 | **8.04** |
| defending.anchor_dist_m.forward | 14.21 | 14.36 | **14.29** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.38 | **1.34** |
| defending.anchor_dist_m.midfielder | 12.74 | 14.83 | **13.78** |
| defending.anchor_dist_shape_m.defender | 7.73 | 7.93 | **7.83** |
| defending.anchor_dist_shape_m.forward | 9.63 | 8.72 | **9.18** |
| defending.anchor_dist_shape_m.midfielder | 7.63 | 9.62 | **8.62** |
| defending.bbox_area_m2 | 312.7 | 248.4 | **280.6** |
| defending.bbox_depth_m | 17.05 | 15.29 | **16.17** |
| defending.bbox_width_m | 17.33 | 16.02 | **16.67** |
| defending.length_m | 17.05 | 15.29 | **16.17** |
| defending.line_x_std_m | 5.56 | 4.06 | **4.81** |
| defending.line_x_variance_m2 | 45.68 | 23.95 | **34.81** |
| defending.nearest_mate_mean_m | 10.29 | 9.60 | **9.94** |
| defending.nearest_mate_p10_m | 3.49 | 4.82 | **4.16** |
| defending.pct_of_open_play | 47.78 | 52.22 | **50** |
| defending.pct_outfield_behind_ball | 65.54 | 64.12 | **64.83** |
| defending.stretch_m | 8.92 | 8.05 | **8.49** |
| defending.swarm2_pct | 3.53 | 0.17 | **1.85** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.33 | 16.02 | **16.67** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.63 | 39.61 | **31.12** |
| counterpress_pct | 60.61 | 34.37 | **47.49** |
| forward_recovery_speed_mps_0_5s | 6.42 | 5.43 | **5.93** |
| forward_sprint_share_0_5s | 57.80 | 42.52 | **50.16** |
| forward_sprint_share_0_5s_7mps | 48.30 | 32.37 | **40.33** |
| forwards_staying_high_mean | 0.79 | 0.86 | **0.83** |
| in_shape_at_turnover_pct | 44.85 | 49.76 | **47.31** |
| mid_recovery_speed_mps_0_5s | 6.27 | 5.93 | **6.10** |
| mid_sprint_share_0_5s | 55.75 | 49.94 | **52.85** |
| mid_sprint_share_0_5s_7mps | 46.77 | 38.59 | **42.68** |
| outfield_stamina_end_permille | 983.4 | 993.1 | **988.2** |
| pct_outfield_behind_ball_at_3s | 59.96 | 59.57 | **59.77** |
| pct_outfield_behind_ball_at_6s | 66.48 | 68.62 | **67.55** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.83 | 16.71 | **12.77** |
| time_to_shape_s | 1.18 | 0.56 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.58 | 30.82 | **27.20** |
| time_to_shape_static_s | 1.05 | 0.59 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.12 | 21.02 | **22.07** |
| cluster_pct | 2.72 | 2.90 | **2.81** |
| depth_m | 20.76 | 18.47 | **19.62** |
| forward_options_mean | 0.24 | 0.19 | **0.21** |
| nearest_option_dist_m | 12.98 | 12.39 | **12.69** |
| open_options_mean | 1.22 | 1.17 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.78 | 68.19 | **67.98** |
| passes_completed_tracked | 169.7 | 121.7 | **145.7** |
| release_pass_completed_pct | 57.86 | 83.33 | **70.60** |
| releases_per_10min | 34.62 | 5.99 | **20.31** |
| run_abandon_per_10min | 0.67 | 0 | **0.33** |
| runs_in_behind_per_10min | 6.66 | 4.33 | **5.49** |
| ticks_with_le1_option_pct | 57.95 | 60.71 | **59.33** |
| width_m | 17.35 | 16.14 | **16.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.50 | **12.52** |
| accel_gt10_pct | 47.41 | 46.43 | **46.92** |
| accel_mean_mps2 | 12.52 | 12.38 | **12.45** |
| class_time_pct.0 | 12.55 | 12.04 | **12.29** |
| class_time_pct.1 | 8.87 | 8.37 | **8.62** |
| class_time_pct.2 | 61.29 | 59.23 | **60.26** |
| class_time_pct.3 | 17.29 | 20.36 | **18.82** |
| dspeed_max_mps_per_tick | 6.56 | 6.10 | **6.33** |
| heading_change_p95_deg_per_tick_gt3mps | 4.62 | 4.51 | **4.56** |
| heading_change_pct.0_10 | 97.95 | 98.01 | **97.98** |
| heading_change_pct.10_45 | 2.03 | 1.98 | **2.01** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.34 | 11.89 | **13.12** |
| lateral_accel_mean_mps2 | 8.53 | 8.00 | **8.27** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 109.9 | 87.29 | **98.58** |
| side_flips_by_class.0_share_pct | 42.40 | 37.14 | **39.77** |
| side_flips_by_class.1_per_player_min | 31.93 | 28.85 | **30.39** |
| side_flips_by_class.1_share_pct | 8.79 | 8.53 | **8.66** |
| side_flips_by_class.2_per_player_min | 20.78 | 20.19 | **20.48** |
| side_flips_by_class.2_share_pct | 39.15 | 42.31 | **40.73** |
| side_flips_by_class.3_per_player_min | 18.18 | 16.75 | **17.47** |
| side_flips_by_class.3_share_pct | 9.66 | 12.01 | **10.84** |
| side_flips_cause.desired_per_player_min | 14.73 | 11.69 | **13.21** |
| side_flips_cause.filter_per_player_min | 13.97 | 13.60 | **13.78** |
| side_flips_cause.limiter_per_player_min | 1.63 | 1.35 | **1.49** |
| side_flips_cause.sampler_per_player_min | 2.20 | 1.61 | **1.91** |
| side_flips_per_player_min | 32.52 | 28.25 | **30.38** |
| side_flips_schmitt_per_player_min | 43.39 | 42.52 | **42.96** |
| side_flips_speed_ge3_per_player_min | 43.01 | 36.09 | **39.55** |
| side_flips_speed_lt3_per_player_min | 11.77 | 12.48 | **12.12** |
| speed_oscillation_pct | 4.96 | 5.19 | **5.07** |
| turn_rate_mean_deg_per_s | 109.8 | 106.2 | **108.0** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 11.16 | 13.04 | **12.10** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.45 | 13.94 | **13.20** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 11.12 | 11.12 | **11.12** |
| depth.onset_closing_speed_mean_mps | 4.73 | 4.73 | **4.73** |
| depth.onset_closing_speed_shallow_mean_mps | 4.73 | 4.73 | **4.73** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.60 | 29.38 | **30.99** |
| dual_chaser_pct_of_loose | 17.64 | 16.82 | **17.23** |
| dual_chaser_ticks_per_min | 350.3 | 334.0 | **342.1** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.57 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.12 | 0.03 | **0.08** |
| max_simultaneous_chasers | 4 | 3 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 3.67 | **4.83** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 2 | 1 | **1.50** |
| headers_shot | 3.67 | 1.67 | **2.67** |
| jumps_gk | 5 | 7 | **6** |
| jumps_outfield | 11 | 10.33 | **10.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.39 | 16.17 | 31-46 |
| width_m | 16.69 | 16.67 | 35-48 |
| stretch_m | 9.43 | 8.49 | 7-16 |
| nearest_mate_mean_m | 10.61 | 9.94 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.00 | 4.16 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `c71947d1cd9e8684` | |
| 5 | `f76614166313d459` | |
| 6 | `c5a9aa706bbecfc6` | |

Match meta (mean over seeds): goals_total = 12.33, open_play_minutes = 10, open_play_pct_of_ticks = 88.27, shots_total = 31, ticks_simulated = 40788.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2 | **1.17** |
| goals | 0 | 12.33 | **6.17** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 89.73 | 86.23 | **87.98** |
| possession_pct | 43.15 | 56.85 | **50** |
| shots | 9 | 22 | **15.50** |
| shots_on_target | 1.67 | 14.67 | **8.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 22 | **15.50** |
| goals_per_shot | 0 | 0.57 | **0.28** |
| mean_distance_m | 12.66 | 9.58 | **11.12** |
| outside_box_pct | 55.65 | 23.81 | **39.73** |
| penalties | 0 | 0 | **0** |
| per_10min | 9 | 22 | **15.50** |
| sot_pct | 17.50 | 67.42 | **42.46** |
| xg | 1.41 | 5.16 | **3.29** |
| xg_per_10min | 1.41 | 5.16 | **3.29** |
| xg_per_shot | 0.16 | 0.23 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 131 | 227 | **179** |
| clearances_per_10min | 1 | 2 | **1.50** |
| completion.ground_pct | 88.43 | 91.88 | **90.15** |
| completion.lofted_pct | 27.78 | 63.89 | **45.83** |
| completion.switch_pct | 44.44 | 29.17 | **36.81** |
| completion.through_pct | 82.55 | 82.65 | **82.60** |
| completion_pct | 85.65 | 87.15 | **86.40** |
| forward_share_pct | 59.71 | 48.30 | **54.01** |
| ground_share_pct | 72.98 | 58.89 | **65.94** |
| intercepted_pct | 13.34 | 8.07 | **10.70** |
| lofted_share_pct | 2.06 | 4.31 | **3.18** |
| mean_length_m | 11.81 | 12.74 | **12.27** |
| restart_passes_per_10min | 23 | 9 | **16** |
| switch_share_pct | 1.81 | 2.34 | **2.07** |
| through_share_pct | 24.96 | 36.80 | **30.88** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 14.67 | **16.50** |
| interceptions_per_10min | 18.33 | 17.67 | **18** |
| tackle_attempts_per_10min | 9 | 39.33 | **24.17** |
| tackle_success_pct | 90.03 | 74.41 | **82.22** |
| tackles_won_per_10min | 8 | 29.33 | **18.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.37 | **0.39** |
| closing_down_median_s | 0.03 | 0.18 | **0.10** |
| closing_down_unpressed_pct | 52.19 | 42.23 | **47.21** |
| pressure_share_pct | 33.35 | 33.44 | **33.40** |
| receptions_per_10min | 250 | 162.7 | **206.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 24.01 | **12.01** |
| goals_within_10s_per_10min | 0 | 4 | **2** |
| high_turnovers_won_per_10min | 5 | 17 | **11** |
| shot_pct_of_high_turnovers | 19.84 | 48.36 | **34.10** |
| shots_within_10s_per_10min | 1.33 | 8.33 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2 | **1.17** |
| fouls.challenge_per_10min | 0.33 | 2 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2 | **1.17** |
| fouls_per_yellow | 1 | 2 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 1 | **0.67** |
| yellow_cards_per_10min | 0.33 | 1 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.67 | 22.33 | **21** |
| controlled_player_episodes_per_10min | 80.67 | 77.67 | **79.17** |
| episodes_per_10min | 121.3 | 121.3 | **121.3** |
| initiated_per_10min | 47 | 74.33 | **60.67** |
| off_ball_episodes_per_10min | 79.33 | 79.33 | **79.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 52.78 | **45.83** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 11.33 | 2.33 | **6.83** |
| dive.down_max_ticks | 42 | 19 | **30.50** |
| dive.down_mean_ticks | 21.74 | 13.28 | **17.51** |
| dive.duration_max_ticks | 66.67 | 41.33 | **54** |
| dive.duration_mean_ticks | 33.43 | 30 | **31.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 26.77 | 0 | **13.38** |
| dive.live_ball_down.airborne_ticks_per_10min | 130.7 | 28.33 | **79.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 141.7 | 29.33 | **85.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 26 | 6 | **16** |
| dive.live_ball_down_ticks | 167.7 | 35.33 | **101.5** |
| dive.live_ball_down_ticks_per_10min | 167.7 | 35.33 | **101.5** |
| dive.per_10min | 11.33 | 2.33 | **6.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.38 | 62.78 | **63.08** |
| excursion_mean_s | 0.16 | 0 | **0.08** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 1 | **1.67** |
| goals_conceded | 12.33 | 0 | **6.17** |
| goals_conceded_gk_gt3m_off_line | 6.67 | 0 | **3.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.32 | 1.58 | **1.45** |
| hands.hold_mean_s | 1.75 | 1.58 | **1.67** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.18 | 0 | **1.59** |
| line_dist_max_m | 5.56 | 5.26 | **5.41** |
| line_dist_mean_m | 3.07 | 3.12 | **3.09** |
| parries | 2 | 1.67 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 0 | **0.83** |
| rush_per_10min | 1.67 | 0 | **0.83** |
| saves | 3.67 | 2.67 | **3.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.50 | 9.15 | **8.83** |
| attacking.anchor_dist_m.forward | 13.32 | 11.81 | **12.56** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.09 | **1.11** |
| attacking.anchor_dist_m.midfielder | 13.27 | 15.15 | **14.21** |
| attacking.anchor_dist_shape_m.defender | 5.59 | 5.11 | **5.35** |
| attacking.anchor_dist_shape_m.forward | 9.50 | 9.40 | **9.45** |
| attacking.anchor_dist_shape_m.midfielder | 8.08 | 9.03 | **8.56** |
| attacking.bbox_area_m2 | 294.5 | 368.8 | **331.6** |
| attacking.bbox_depth_m | 18.63 | 20.39 | **19.51** |
| attacking.bbox_width_m | 15.81 | 17.80 | **16.81** |
| attacking.length_m | 18.63 | 20.39 | **19.51** |
| attacking.nearest_mate_mean_m | 10.04 | 11.28 | **10.66** |
| attacking.nearest_mate_p10_m | 3.98 | 4.17 | **4.08** |
| attacking.pct_of_open_play | 45.15 | 54.85 | **50** |
| attacking.stretch_m | 9.04 | 9.99 | **9.52** |
| attacking.width_m | 15.81 | 17.80 | **16.81** |
| defending.anchor_dist_m.defender | 7.93 | 8.01 | **7.97** |
| defending.anchor_dist_m.forward | 15.99 | 13.89 | **14.94** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.25 | **1.30** |
| defending.anchor_dist_m.midfielder | 12.84 | 12.50 | **12.67** |
| defending.anchor_dist_shape_m.defender | 7.96 | 7.60 | **7.78** |
| defending.anchor_dist_shape_m.forward | 9.25 | 9.31 | **9.28** |
| defending.anchor_dist_shape_m.midfielder | 6.57 | 7.51 | **7.04** |
| defending.bbox_area_m2 | 239.2 | 318.6 | **278.9** |
| defending.bbox_depth_m | 14.70 | 16.79 | **15.75** |
| defending.bbox_width_m | 15.96 | 17.81 | **16.88** |
| defending.length_m | 14.70 | 16.79 | **15.75** |
| defending.line_x_std_m | 3.91 | 5.28 | **4.60** |
| defending.line_x_variance_m2 | 22.94 | 40.88 | **31.91** |
| defending.nearest_mate_mean_m | 9.40 | 10.53 | **9.96** |
| defending.nearest_mate_p10_m | 4.73 | 3.60 | **4.17** |
| defending.pct_of_open_play | 54.85 | 45.15 | **50** |
| defending.pct_outfield_behind_ball | 62.87 | 68.81 | **65.84** |
| defending.stretch_m | 7.88 | 8.94 | **8.41** |
| defending.swarm2_pct | 0.60 | 3.08 | **1.84** |
| defending.swarm3_pct | 0 | 0.01 | **0.01** |
| defending.width_m | 15.96 | 17.81 | **16.88** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.33 | 24.33 | **33.33** |
| counterpress_pct | 23.56 | 64.53 | **44.04** |
| forward_recovery_speed_mps_0_5s | 5.26 | 6.43 | **5.85** |
| forward_sprint_share_0_5s | 37.98 | 59.05 | **48.52** |
| forward_sprint_share_0_5s_7mps | 26.30 | 46.40 | **36.35** |
| forwards_staying_high_mean | 0.90 | 0.69 | **0.80** |
| in_shape_at_turnover_pct | 52.33 | 60.05 | **56.19** |
| mid_recovery_speed_mps_0_5s | 5.67 | 6.37 | **6.02** |
| mid_sprint_share_0_5s | 46.24 | 57.92 | **52.08** |
| mid_sprint_share_0_5s_7mps | 34.90 | 49.76 | **42.33** |
| outfield_stamina_end_permille | 991.5 | 987.8 | **989.7** |
| pct_outfield_behind_ball_at_3s | 64.81 | 69.17 | **66.99** |
| pct_outfield_behind_ball_at_6s | 59.38 | 68.12 | **63.75** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.34 | 27.78 | **21.06** |
| time_to_shape_s | 0.59 | 0.68 | **0.63** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.40 | 32.91 | **29.15** |
| time_to_shape_static_s | 0.67 | 0.65 | **0.66** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.36 | 26.02 | **22.69** |
| cluster_pct | 2.84 | 2.45 | **2.65** |
| depth_m | 19.11 | 20.45 | **19.78** |
| forward_options_mean | 0.21 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.49 | 12.88 | **12.69** |
| open_options_mean | 1.20 | 1.27 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.02 | 67.41 | **68.21** |
| passes_completed_tracked | 109.7 | 196.3 | **153** |
| release_pass_completed_pct | 85.52 | 64.63 | **75.07** |
| releases_per_10min | 7 | 42.67 | **24.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 4.33 | **2.83** |
| ticks_with_le1_option_pct | 59.33 | 54.12 | **56.73** |
| width_m | 15.87 | 17.93 | **16.90** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.70 | **12.63** |
| accel_gt10_pct | 46.97 | 47.45 | **47.21** |
| accel_mean_mps2 | 12.43 | 12.65 | **12.54** |
| class_time_pct.0 | 11.17 | 13.20 | **12.19** |
| class_time_pct.1 | 9.38 | 8.12 | **8.75** |
| class_time_pct.2 | 58.55 | 59.81 | **59.18** |
| class_time_pct.3 | 20.90 | 18.87 | **19.88** |
| dspeed_max_mps_per_tick | 6.82 | 7.34 | **7.08** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.62 | **4.59** |
| heading_change_pct.0_10 | 97.86 | 97.92 | **97.89** |
| heading_change_pct.10_45 | 2.13 | 2.07 | **2.10** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.98 | 14.14 | **13.06** |
| lateral_accel_mean_mps2 | 7.96 | 8.58 | **8.27** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 92.03 | 117.2 | **104.6** |
| side_flips_by_class.0_share_pct | 35.24 | 45.41 | **40.32** |
| side_flips_by_class.1_per_player_min | 29.59 | 31.16 | **30.37** |
| side_flips_by_class.1_share_pct | 9.53 | 7.43 | **8.48** |
| side_flips_by_class.2_per_player_min | 21.24 | 21.50 | **21.37** |
| side_flips_by_class.2_share_pct | 42.66 | 37.81 | **40.23** |
| side_flips_by_class.3_per_player_min | 17.59 | 16.89 | **17.24** |
| side_flips_by_class.3_share_pct | 12.57 | 9.36 | **10.97** |
| side_flips_cause.desired_per_player_min | 11.72 | 16.43 | **14.07** |
| side_flips_cause.filter_per_player_min | 14.31 | 14.21 | **14.26** |
| side_flips_cause.limiter_per_player_min | 1.39 | 1.57 | **1.48** |
| side_flips_cause.sampler_per_player_min | 1.75 | 1.80 | **1.77** |
| side_flips_per_player_min | 29.17 | 34.02 | **31.59** |
| side_flips_schmitt_per_player_min | 42.40 | 43.73 | **43.06** |
| side_flips_speed_ge3_per_player_min | 36.97 | 45.23 | **41.10** |
| side_flips_speed_lt3_per_player_min | 14.13 | 12.31 | **13.22** |
| speed_oscillation_pct | 5.12 | 4.97 | **5.04** |
| turn_rate_mean_deg_per_s | 109.5 | 110.3 | **109.9** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.38 | **0.39** |
| correction_vel_corrected_p99_mps | 12.61 | 12.46 | **12.53** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.61 | 13.17 | **13.39** |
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
| cruise_over72_pct | 27.69 | 30.95 | **29.32** |
| dual_chaser_pct_of_loose | 18.38 | 17.92 | **18.15** |
| dual_chaser_ticks_per_min | 355.7 | 346.8 | **351.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0.08 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.57 | **0.28** |
| mark_steal_per_defender_min | 0.06 | 0.12 | **0.09** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.33 | 5.33 | **3.83** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 1 | 2 | **1.50** |
| headers_shot | 0.33 | 3.33 | **1.83** |
| jumps_gk | 8.67 | 3 | **5.83** |
| jumps_outfield | 6.67 | 9.33 | **8** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.51 | 15.75 | 31-46 |
| width_m | 16.81 | 16.88 | 35-48 |
| stretch_m | 9.52 | 8.41 | 7-16 |
| nearest_mate_mean_m | 10.66 | 9.96 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.08 | 4.17 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6d2de6bb9acbcacf` | |
| 5 | `4bfa4bc5308ca3e6` | |
| 6 | `da83a513216c0f3d` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.70, shots_total = 19, ticks_simulated = 37228.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 1.67 | **0.83** |
| goals | 1 | 1 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.58 | 84.32 | **81.95** |
| possession_pct | 46.05 | 53.95 | **50** |
| shots | 9.67 | 9.33 | **9.50** |
| shots_on_target | 2.33 | 2 | **2.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 9.33 | **9.50** |
| goals_per_shot | 0.11 | 0.11 | **0.11** |
| mean_distance_m | 12.07 | 12.24 | **12.15** |
| outside_box_pct | 7.33 | 4.17 | **5.75** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 9.67 | 9.33 | **9.50** |
| sot_pct | 28.04 | 20.83 | **24.44** |
| xg | 2.04 | 1.55 | **1.79** |
| xg_per_10min | 2.04 | 1.55 | **1.79** |
| xg_per_shot | 0.21 | 0.17 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 131 | 129 | **130** |
| clearances_per_10min | 5.67 | 5.67 | **5.67** |
| completion.ground_pct | 94.30 | 88.38 | **91.34** |
| completion.lofted_pct | 41.26 | 36.43 | **38.84** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 85.89 | 83.79 | **84.84** |
| completion_pct | 77.04 | 79.24 | **78.14** |
| forward_share_pct | 67.66 | 72.05 | **69.85** |
| ground_share_pct | 36.85 | 60.69 | **48.77** |
| intercepted_pct | 18.38 | 17.09 | **17.73** |
| lofted_share_pct | 26.96 | 15.27 | **21.12** |
| mean_length_m | 15.91 | 15.72 | **15.82** |
| restart_passes_per_10min | 7.33 | 6.67 | **7** |
| switch_share_pct | 0.26 | 0 | **0.13** |
| through_share_pct | 36.19 | 24.04 | **30.11** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17 | 24 | **20.50** |
| interceptions_per_10min | 22 | 24 | **23** |
| tackle_attempts_per_10min | 11 | 6.33 | **8.67** |
| tackle_success_pct | 61.85 | 84.13 | **72.99** |
| tackles_won_per_10min | 6.67 | 5.33 | **6** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.40 | **0.41** |
| closing_down_median_s | 0.07 | 0.10 | **0.08** |
| closing_down_unpressed_pct | 52.95 | 53.00 | **52.97** |
| pressure_share_pct | 31.32 | 34.10 | **32.71** |
| receptions_per_10min | 144.3 | 144.7 | **144.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 5.56 | **4.44** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 8.33 | 5.67 | **7** |
| shot_pct_of_high_turnovers | 41.55 | 48.61 | **45.08** |
| shots_within_10s_per_10min | 3.33 | 3.33 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 1.67 | **0.83** |
| fouls.challenge_per_10min | 0 | 1.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 1.67 | **0.83** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 0 | **0.33** |
| penalties_conceded | 0 | 0.67 | **0.33** |
| red_cards | 0 | 0.33 | **0.17** |
| red_cards_per_10min | 0 | 0.33 | **0.17** |
| yellow_cards | 0 | 1.67 | **0.83** |
| yellow_cards_per_10min | 0 | 1.67 | **0.83** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.33 | 8 | **9.67** |
| controlled_player_episodes_per_10min | 83 | 82.33 | **82.67** |
| episodes_per_10min | 110 | 110 | **110** |
| initiated_per_10min | 62.33 | 47.67 | **55** |
| off_ball_episodes_per_10min | 90.67 | 90.67 | **90.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 11.11 | 70 | **40.56** |
| catches | 0.33 | 2 | **1.17** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 3 | 3.67 | **3.33** |
| dive.down_max_ticks | 26 | 28 | **27** |
| dive.down_mean_ticks | 14.11 | 16.78 | **15.44** |
| dive.duration_max_ticks | 34 | 31.67 | **32.83** |
| dive.duration_mean_ticks | 24.56 | 22.36 | **23.46** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 19.44 | **15.28** |
| dive.live_ball_down.airborne_ticks_per_10min | 46 | 30 | **38** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 52.33 | 31 | **41.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.33 | 1.67 | **3** |
| dive.live_ball_down_ticks | 56.67 | 32.67 | **44.67** |
| dive.live_ball_down_ticks_per_10min | 56.67 | 32.67 | **44.67** |
| dive.per_10min | 3 | 3.67 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.33 | 45.69 | **48.01** |
| excursion_mean_s | 0.83 | 1.18 | **1.01** |
| excursions_gt1s_per_10min | 3 | 2 | **2.50** |
| gathers | 1.33 | 3 | **2.17** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.24 | 1.53 | **0.89** |
| hands.hold_mean_s | 0.36 | 0.92 | **0.64** |
| hands.holds | 0.67 | 2.67 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 3.27 | 5.99 | **4.63** |
| line_dist_max_m | 7.46 | 7.82 | **7.64** |
| line_dist_mean_m | 4.54 | 4.49 | **4.52** |
| parries | 3 | 1 | **2** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.20 | 0.90 | **1.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8.33 | 5 | **6.67** |
| rush_per_10min | 8.33 | 5 | **6.67** |
| saves | 3.33 | 3 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.23 | 19.54 | **19.39** |
| attacking.anchor_dist_m.forward | 20.96 | 22.72 | **21.84** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.22 | **2.22** |
| attacking.anchor_dist_m.midfielder | 16.42 | 17.46 | **16.94** |
| attacking.anchor_dist_shape_m.defender | 14.56 | 14.63 | **14.60** |
| attacking.anchor_dist_shape_m.forward | 14.12 | 17.64 | **15.88** |
| attacking.anchor_dist_shape_m.midfielder | 8.76 | 10.88 | **9.82** |
| attacking.bbox_area_m2 | 1886.1 | 1942.9 | **1914.5** |
| attacking.bbox_depth_m | 41.80 | 41.55 | **41.67** |
| attacking.bbox_width_m | 44.02 | 45.22 | **44.62** |
| attacking.length_m | 41.80 | 41.55 | **41.67** |
| attacking.nearest_mate_mean_m | 12.20 | 12.40 | **12.30** |
| attacking.nearest_mate_p10_m | 6.02 | 6.07 | **6.05** |
| attacking.pct_of_open_play | 48.41 | 51.59 | **50** |
| attacking.stretch_m | 19.32 | 19.43 | **19.37** |
| attacking.width_m | 44.02 | 45.22 | **44.62** |
| defending.anchor_dist_m.defender | 17.36 | 18.28 | **17.82** |
| defending.anchor_dist_m.forward | 23.85 | 26.76 | **25.30** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.49 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.33 | 18.15 | **17.24** |
| defending.anchor_dist_shape_m.defender | 15.70 | 15.41 | **15.56** |
| defending.anchor_dist_shape_m.forward | 15.69 | 18.69 | **17.19** |
| defending.anchor_dist_shape_m.midfielder | 8.73 | 9.95 | **9.34** |
| defending.bbox_area_m2 | 1486.7 | 1396.6 | **1441.7** |
| defending.bbox_depth_m | 37.86 | 34.97 | **36.42** |
| defending.bbox_width_m | 37.58 | 37.74 | **37.66** |
| defending.length_m | 37.86 | 34.97 | **36.42** |
| defending.line_x_std_m | 5.19 | 4.95 | **5.07** |
| defending.line_x_variance_m2 | 53.62 | 47.13 | **50.38** |
| defending.nearest_mate_mean_m | 10.89 | 10.60 | **10.75** |
| defending.nearest_mate_p10_m | 6.01 | 5.77 | **5.89** |
| defending.pct_of_open_play | 51.59 | 48.41 | **50** |
| defending.pct_outfield_behind_ball | 73.29 | 71.64 | **72.46** |
| defending.stretch_m | 16.88 | 16.31 | **16.59** |
| defending.swarm2_pct | 0.16 | 0.43 | **0.29** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.58 | 37.74 | **37.66** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.33 | 22 | **19.67** |
| counterpress_pct | 42.29 | 45.21 | **43.75** |
| forward_recovery_speed_mps_0_5s | 6.96 | 7.15 | **7.06** |
| forward_sprint_share_0_5s | 66.64 | 69.67 | **68.15** |
| forward_sprint_share_0_5s_7mps | 57.89 | 61.36 | **59.62** |
| forwards_staying_high_mean | 1.23 | 1.14 | **1.18** |
| in_shape_at_turnover_pct | 56.67 | 47.32 | **51.99** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.12 | **6.15** |
| mid_sprint_share_0_5s | 55.56 | 53.19 | **54.38** |
| mid_sprint_share_0_5s_7mps | 43.70 | 42.00 | **42.85** |
| outfield_stamina_end_permille | 925.0 | 918.3 | **921.6** |
| pct_outfield_behind_ball_at_3s | 72.13 | 72.64 | **72.38** |
| pct_outfield_behind_ball_at_6s | 79.52 | 80.22 | **79.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.86 | 13.28 | **13.57** |
| time_to_shape_s | 1.09 | 1.45 | **1.27** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.04 | 26.75 | **24.89** |
| time_to_shape_static_s | 0.94 | 0.98 | **0.96** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.30 | 19.94 | **18.62** |
| cluster_pct | 2.93 | 2.78 | **2.86** |
| depth_m | 41.50 | 41.59 | **41.54** |
| forward_options_mean | 0.64 | 0.59 | **0.62** |
| nearest_option_dist_m | 13.21 | 13.14 | **13.18** |
| open_options_mean | 3.08 | 2.91 | **2.99** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.91 | 69.32 | **69.61** |
| passes_completed_tracked | 102.7 | 102.7 | **102.7** |
| release_pass_completed_pct | 19.44 | 11.11 | **15.28** |
| releases_per_10min | 3 | 2.67 | **2.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 0 | **0.33** |
| ticks_with_le1_option_pct | 30.85 | 32.23 | **31.54** |
| width_m | 43.87 | 45.73 | **44.80** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.71 | **9.70** |
| accel_gt10_pct | 33.50 | 33.74 | **33.62** |
| accel_mean_mps2 | 9.67 | 9.69 | **9.68** |
| class_time_pct.0 | 5.56 | 6.22 | **5.89** |
| class_time_pct.1 | 3.27 | 2.90 | **3.08** |
| class_time_pct.2 | 68.33 | 69.87 | **69.10** |
| class_time_pct.3 | 22.84 | 21.01 | **21.92** |
| dspeed_max_mps_per_tick | 7.08 | 6.59 | **6.83** |
| heading_change_p95_deg_per_tick_gt3mps | 3.76 | 3.73 | **3.75** |
| heading_change_pct.0_10 | 98.66 | 98.73 | **98.70** |
| heading_change_pct.10_45 | 1.34 | 1.26 | **1.30** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.33 | 4.93 | **5.13** |
| lateral_accel_mean_mps2 | 5.79 | 5.87 | **5.83** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 91.24 | 80.00 | **85.62** |
| side_flips_by_class.0_share_pct | 38.08 | 37.49 | **37.78** |
| side_flips_by_class.1_per_player_min | 20.99 | 24.50 | **22.75** |
| side_flips_by_class.1_share_pct | 5.14 | 5.34 | **5.24** |
| side_flips_by_class.2_per_player_min | 8.82 | 8.87 | **8.84** |
| side_flips_by_class.2_share_pct | 45.15 | 46.65 | **45.90** |
| side_flips_by_class.3_per_player_min | 6.79 | 6.65 | **6.72** |
| side_flips_by_class.3_share_pct | 11.63 | 10.52 | **11.07** |
| side_flips_cause.desired_per_player_min | 5.04 | 5.26 | **5.15** |
| side_flips_cause.filter_per_player_min | 6.89 | 6.74 | **6.82** |
| side_flips_cause.limiter_per_player_min | 0.77 | 0.65 | **0.71** |
| side_flips_cause.sampler_per_player_min | 0.64 | 0.62 | **0.63** |
| side_flips_per_player_min | 13.34 | 13.27 | **13.31** |
| side_flips_schmitt_per_player_min | 31.18 | 31.23 | **31.21** |
| side_flips_speed_ge3_per_player_min | 15.91 | 15.65 | **15.78** |
| side_flips_speed_lt3_per_player_min | 7.03 | 6.87 | **6.95** |
| speed_oscillation_pct | 3.43 | 3.43 | **3.43** |
| turn_rate_mean_deg_per_s | 79.56 | 78.70 | **79.13** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.35 | 0.43 | **0.39** |
| correction_vel_corrected_p99_mps | 11.83 | 12.07 | **11.95** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.29 | 12.95 | **12.62** |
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
| teammate.depth_mean_m | 0 | 0.04 | **0.02** |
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
| depth.mean_cm | 10.50 | 10.50 | **10.50** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.24 | 35.27 | **34.75** |
| dual_chaser_pct_of_loose | 14.52 | 15.59 | **15.05** |
| dual_chaser_ticks_per_min | 325.5 | 349.7 | **337.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.14 | 0.21 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18 | 14.67 | **16.33** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 14.67 | 12.67 | **13.67** |
| headers_shot | 2.33 | 1 | **1.67** |
| jumps_gk | 3.33 | 3.33 | **3.33** |
| jumps_outfield | 38.67 | 32.67 | **35.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.67 | 36.42 | 31-46 |
| width_m | 44.62 | 37.66 | 35-48 |
| stretch_m | 19.37 (outside) | 16.59 (outside) | 7-16 |
| nearest_mate_mean_m | 12.30 | 10.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.05 | 5.89 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `10531935a8fa1391` | |
| 5 | `00cd6ff6a2a886c0` | |
| 6 | `58cdbb48d769878a` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.43, shots_total = 11.67, ticks_simulated = 37336.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 1 | 1.67 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.29 | 79.11 | **81.70** |
| possession_pct | 53.91 | 46.09 | **50** |
| shots | 6.67 | 5 | **5.83** |
| shots_on_target | 2 | 3 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 5 | **5.83** |
| goals_per_shot | 0.12 | 0.36 | **0.24** |
| mean_distance_m | 14.41 | 11.99 | **13.20** |
| outside_box_pct | 12.50 | 0 | **6.25** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 5 | **5.83** |
| sot_pct | 29.17 | 47.22 | **38.19** |
| xg | 0.96 | 1.01 | **0.98** |
| xg_per_10min | 0.96 | 1.01 | **0.98** |
| xg_per_shot | 0.14 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 142.7 | 137.3 | **140** |
| clearances_per_10min | 2.67 | 5.33 | **4** |
| completion.ground_pct | 87.78 | 88.27 | **88.02** |
| completion.lofted_pct | 32.17 | 31.75 | **31.96** |
| completion.through_pct | 86.03 | 86.02 | **86.02** |
| completion_pct | 78.51 | 74.15 | **76.33** |
| forward_share_pct | 71.01 | 68.49 | **69.75** |
| ground_share_pct | 60.24 | 33.66 | **46.95** |
| intercepted_pct | 18.02 | 20.52 | **19.27** |
| lofted_share_pct | 15.96 | 23.35 | **19.65** |
| mean_length_m | 14.98 | 16.60 | **15.79** |
| restart_passes_per_10min | 5.67 | 8 | **6.83** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 23.81 | 42.99 | **33.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24 | 17.67 | **20.83** |
| interceptions_per_10min | 28.33 | 25.33 | **26.83** |
| tackle_attempts_per_10min | 5.67 | 14.33 | **10** |
| tackle_success_pct | 90.28 | 47.50 | **68.89** |
| tackles_won_per_10min | 5 | 6.33 | **5.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.50 | **0.44** |
| closing_down_median_s | 0.06 | 0.23 | **0.14** |
| closing_down_unpressed_pct | 53.07 | 53.23 | **53.15** |
| pressure_share_pct | 29.62 | 28.87 | **29.24** |
| receptions_per_10min | 144 | 154.7 | **149.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 4.17 | **4.86** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 7 | 5.33 | **6.17** |
| shot_pct_of_high_turnovers | 28.54 | 12.50 | **20.52** |
| shots_within_10s_per_10min | 2 | 0.67 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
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
| carrier_episodes_per_10min | 7.67 | 12 | **9.83** |
| controlled_player_episodes_per_10min | 85.33 | 85.33 | **85.33** |
| episodes_per_10min | 115.3 | 115.3 | **115.3** |
| initiated_per_10min | 58.67 | 56.67 | **57.67** |
| off_ball_episodes_per_10min | 95.67 | 95.67 | **95.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 3 | 2 | **2.50** |
| dive.down_max_ticks | 37.33 | 30 | **33.67** |
| dive.down_mean_ticks | 24.58 | 25.33 | **24.96** |
| dive.duration_max_ticks | 57 | 38 | **47.50** |
| dive.duration_mean_ticks | 36.25 | 34.22 | **35.24** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 8.33 | 22.22 | **15.28** |
| dive.live_ball_down.airborne_ticks_per_10min | 43.67 | 20.67 | **32.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 45 | 21.33 | **33.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 7.67 | **6.83** |
| dive.live_ball_down_ticks | 51 | 29 | **40** |
| dive.live_ball_down_ticks_per_10min | 51 | 29 | **40** |
| dive.per_10min | 3 | 2 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.25 | 71.78 | **69.51** |
| excursion_mean_s | 0.99 | 0.97 | **0.98** |
| excursions_gt1s_per_10min | 2.33 | 2.67 | **2.50** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 1.67 | 1 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.77 | 1.12 | **0.94** |
| hands.hold_mean_s | 0.91 | 1.34 | **1.12** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.47 | 1.92 | **2.70** |
| line_dist_max_m | 9.42 | 7.76 | **8.59** |
| line_dist_mean_m | 4.51 | 4.55 | **4.53** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.78 | 0.88 | **0.83** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0.33 | **0.50** |
| rush_count | 4.67 | 5 | **4.83** |
| rush_per_10min | 4.67 | 5 | **4.83** |
| saves | 2.67 | 1.67 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.08 | 20.17 | **20.12** |
| attacking.anchor_dist_m.forward | 22.49 | 23.57 | **23.03** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 18.24 | 17.28 | **17.76** |
| attacking.anchor_dist_shape_m.defender | 16.22 | 16.19 | **16.21** |
| attacking.anchor_dist_shape_m.forward | 16.44 | 17.92 | **17.18** |
| attacking.anchor_dist_shape_m.midfielder | 12.30 | 10.68 | **11.49** |
| attacking.bbox_area_m2 | 1860.1 | 1849.8 | **1854.9** |
| attacking.bbox_depth_m | 41.40 | 39.58 | **40.49** |
| attacking.bbox_width_m | 43.68 | 45.18 | **44.43** |
| attacking.length_m | 41.40 | 39.58 | **40.49** |
| attacking.nearest_mate_mean_m | 11.87 | 11.87 | **11.87** |
| attacking.nearest_mate_p10_m | 5.92 | 5.72 | **5.82** |
| attacking.pct_of_open_play | 53.40 | 46.60 | **50** |
| attacking.stretch_m | 19.06 | 18.94 | **19.00** |
| attacking.width_m | 43.68 | 45.18 | **44.43** |
| defending.anchor_dist_m.defender | 18.25 | 19.30 | **18.78** |
| defending.anchor_dist_m.forward | 25.02 | 26.69 | **25.85** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.52 | **2.52** |
| defending.anchor_dist_m.midfielder | 17.69 | 17.64 | **17.66** |
| defending.anchor_dist_shape_m.defender | 16.61 | 16.79 | **16.70** |
| defending.anchor_dist_shape_m.forward | 17.64 | 19.42 | **18.53** |
| defending.anchor_dist_shape_m.midfielder | 10.79 | 10.23 | **10.51** |
| defending.bbox_area_m2 | 1438.2 | 1410.2 | **1424.2** |
| defending.bbox_depth_m | 37.01 | 35.08 | **36.05** |
| defending.bbox_width_m | 37.37 | 38.13 | **37.75** |
| defending.length_m | 37.01 | 35.08 | **36.05** |
| defending.line_x_std_m | 5.62 | 5.17 | **5.40** |
| defending.line_x_variance_m2 | 57.41 | 49.42 | **53.41** |
| defending.nearest_mate_mean_m | 10.61 | 10.50 | **10.55** |
| defending.nearest_mate_p10_m | 6.07 | 5.79 | **5.93** |
| defending.pct_of_open_play | 46.60 | 53.40 | **50** |
| defending.pct_outfield_behind_ball | 73.30 | 71.68 | **72.49** |
| defending.stretch_m | 16.61 | 16.24 | **16.42** |
| defending.swarm2_pct | 0.24 | 0.25 | **0.24** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.37 | 38.13 | **37.75** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.67 | 17 | **19.33** |
| counterpress_pct | 47.48 | 49.68 | **48.58** |
| forward_recovery_speed_mps_0_5s | 6.85 | 6.64 | **6.75** |
| forward_sprint_share_0_5s | 64.59 | 62.54 | **63.56** |
| forward_sprint_share_0_5s_7mps | 55.00 | 52.58 | **53.79** |
| forwards_staying_high_mean | 1.53 | 1.22 | **1.37** |
| in_shape_at_turnover_pct | 58.83 | 52.19 | **55.51** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.01 | **6.12** |
| mid_sprint_share_0_5s | 56.94 | 51.89 | **54.42** |
| mid_sprint_share_0_5s_7mps | 44.84 | 39.58 | **42.21** |
| outfield_stamina_end_permille | 911.7 | 905.7 | **908.7** |
| pct_outfield_behind_ball_at_3s | 76.42 | 73.18 | **74.80** |
| pct_outfield_behind_ball_at_6s | 76.63 | 79.90 | **78.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.68 | 14.62 | **11.15** |
| time_to_shape_s | 0.81 | 1.07 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 9.34 | 24.15 | **16.75** |
| time_to_shape_static_s | 0.63 | 0.70 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.38 | 17.43 | **18.91** |
| cluster_pct | 3.49 | 7.63 | **5.56** |
| depth_m | 41.56 | 38.65 | **40.10** |
| forward_options_mean | 0.60 | 0.60 | **0.60** |
| nearest_option_dist_m | 12.95 | 13.19 | **13.07** |
| open_options_mean | 3.09 | 3.33 | **3.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.46 | 65.81 | **67.13** |
| passes_completed_tracked | 111.7 | 102 | **106.8** |
| release_pass_completed_pct | 16.67 | 8.33 | **12.50** |
| releases_per_10min | 3 | 3.67 | **3.33** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 27.42 | 26.91 | **27.17** |
| width_m | 44.38 | 44.63 | **44.51** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.68 | 9.78 | **9.73** |
| accel_gt10_pct | 33.50 | 34.03 | **33.76** |
| accel_mean_mps2 | 9.66 | 9.77 | **9.72** |
| class_time_pct.0 | 6.19 | 5.56 | **5.87** |
| class_time_pct.1 | 2.85 | 3.38 | **3.11** |
| class_time_pct.2 | 68.69 | 70.22 | **69.46** |
| class_time_pct.3 | 22.27 | 20.84 | **21.55** |
| dspeed_max_mps_per_tick | 6.47 | 6.58 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.76 | **3.76** |
| heading_change_pct.0_10 | 98.67 | 98.70 | **98.68** |
| heading_change_pct.10_45 | 1.32 | 1.30 | **1.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.19 | 5.50 | **5.35** |
| lateral_accel_mean_mps2 | 5.91 | 5.88 | **5.89** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 87.12 | 102.0 | **94.58** |
| side_flips_by_class.0_share_pct | 38.54 | 40.25 | **39.40** |
| side_flips_by_class.1_per_player_min | 23.23 | 24.88 | **24.05** |
| side_flips_by_class.1_share_pct | 4.73 | 5.90 | **5.31** |
| side_flips_by_class.2_per_player_min | 9.30 | 8.68 | **8.99** |
| side_flips_by_class.2_share_pct | 45.71 | 43.16 | **44.44** |
| side_flips_by_class.3_per_player_min | 6.92 | 7.29 | **7.11** |
| side_flips_by_class.3_share_pct | 11.02 | 10.69 | **10.85** |
| side_flips_cause.desired_per_player_min | 5.34 | 5.57 | **5.45** |
| side_flips_cause.filter_per_player_min | 7.30 | 7.28 | **7.29** |
| side_flips_cause.limiter_per_player_min | 0.64 | 0.66 | **0.65** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.62 | **0.66** |
| side_flips_per_player_min | 13.97 | 14.13 | **14.05** |
| side_flips_schmitt_per_player_min | 32.98 | 32.98 | **32.98** |
| side_flips_speed_ge3_per_player_min | 16.24 | 16.52 | **16.38** |
| side_flips_speed_lt3_per_player_min | 7.78 | 7.52 | **7.65** |
| speed_oscillation_pct | 3.39 | 3.52 | **3.45** |
| turn_rate_mean_deg_per_s | 79.93 | 79.42 | **79.67** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.55 | 11.50 | **11.53** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 12.52 | 12.49 | **12.51** |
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
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 1.00 | 1.00 | **1.00** |
| depth.onset_closing_speed_mean_mps | 12.40 | 12.40 | **12.40** |
| depth.onset_closing_speed_shallow_mean_mps | 12.40 | 12.40 | **12.40** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.21 | 36.28 | **35.75** |
| dual_chaser_pct_of_loose | 15.81 | 15.55 | **15.68** |
| dual_chaser_ticks_per_min | 351 | 345.1 | **348.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.07 | 0.08 | **0.08** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.33 | 21 | **18.67** |
| headers_clear | 0 | 1.33 | **0.67** |
| headers_pass | 14.67 | 17.67 | **16.17** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 3.33 | 2.33 | **2.83** |
| jumps_outfield | 41 | 42.33 | **41.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.49 | 36.05 | 31-46 |
| width_m | 44.43 | 37.75 | 35-48 |
| stretch_m | 19.00 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.55 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.82 | 5.93 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `728a0efd5852f456` | |
| 5 | `afac31fd4077e0c9` | |
| 6 | `b2c860ecb747bc53` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.08, shots_total = 19.33, ticks_simulated = 37483.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 1.67 | 1.33 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.37 | 83.94 | **81.16** |
| possession_pct | 48.08 | 51.92 | **50** |
| shots | 10 | 9.33 | **9.67** |
| shots_on_target | 5.67 | 4.33 | **5** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10 | 9.33 | **9.67** |
| goals_per_shot | 0.13 | 0.14 | **0.14** |
| mean_distance_m | 11.22 | 12.43 | **11.82** |
| outside_box_pct | 0 | 4.17 | **2.08** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 10 | 9.33 | **9.67** |
| sot_pct | 53.33 | 47.31 | **50.32** |
| xg | 2.30 | 1.85 | **2.07** |
| xg_per_10min | 2.30 | 1.85 | **2.07** |
| xg_per_shot | 0.21 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 136.3 | 137.7 | **137** |
| clearances_per_10min | 9 | 5.67 | **7.33** |
| completion.ground_pct | 92.45 | 93.00 | **92.72** |
| completion.lofted_pct | 36.45 | 30.72 | **33.59** |
| completion.switch_pct | NaN | 16.67 | **16.67** |
| completion.through_pct | 86.75 | 86.33 | **86.54** |
| completion_pct | 75.40 | 75.37 | **75.39** |
| forward_share_pct | 62.84 | 65.71 | **64.27** |
| ground_share_pct | 38.47 | 39.67 | **39.07** |
| intercepted_pct | 21.91 | 20.97 | **21.44** |
| lofted_share_pct | 26.94 | 24.80 | **25.87** |
| mean_length_m | 16.10 | 17.03 | **16.56** |
| restart_passes_per_10min | 7.67 | 6.67 | **7.17** |
| switch_share_pct | 0 | 1.24 | **0.62** |
| through_share_pct | 34.60 | 35.53 | **35.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 26.67 | **22.50** |
| interceptions_per_10min | 29 | 30 | **29.50** |
| tackle_attempts_per_10min | 17.33 | 18.33 | **17.83** |
| tackle_success_pct | 48.38 | 49.24 | **48.81** |
| tackles_won_per_10min | 8.33 | 9 | **8.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.32 | **0.34** |
| closing_down_median_s | 0.05 | 0.02 | **0.04** |
| closing_down_unpressed_pct | 53.34 | 50.28 | **51.81** |
| pressure_share_pct | 29.05 | 34.43 | **31.74** |
| receptions_per_10min | 154 | 156.3 | **155.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 3.70 | **4.23** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 9.33 | 10 | **9.67** |
| shot_pct_of_high_turnovers | 38.14 | 34.26 | **36.20** |
| shots_within_10s_per_10min | 3.33 | 3.67 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1 | **1.17** |
| fouls_per_yellow | 1 | NaN | **1** |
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
| carrier_episodes_per_10min | 16 | 12.67 | **14.33** |
| controlled_player_episodes_per_10min | 89.67 | 96.33 | **93** |
| episodes_per_10min | 121.3 | 121.3 | **121.3** |
| initiated_per_10min | 55.33 | 66 | **60.67** |
| off_ball_episodes_per_10min | 92.67 | 92.67 | **92.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45 | 52.22 | **48.61** |
| catches | 2 | 2 | **2** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 3.67 | 4 | **3.83** |
| dive.down_max_ticks | 49 | 49.67 | **49.33** |
| dive.down_mean_ticks | 32.33 | 31.86 | **32.10** |
| dive.duration_max_ticks | 72.33 | 73 | **72.67** |
| dive.duration_mean_ticks | 44.33 | 46.78 | **45.56** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 1 | **1** |
| dive.in_goal_scored_pct | 6.67 | 5.56 | **6.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 49 | 37 | **43** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.67 | 38.67 | **44.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5 | 11.67 | **8.33** |
| dive.live_ball_down_ticks | 54.67 | 50.33 | **52.50** |
| dive.live_ball_down_ticks_per_10min | 54.67 | 50.33 | **52.50** |
| dive.per_10min | 3.67 | 4 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 91.40 | 87.56 | **89.48** |
| excursion_mean_s | 1.12 | 1.24 | **1.18** |
| excursions_gt1s_per_10min | 2.33 | 3.67 | **3** |
| gathers | 2.67 | 2 | **2.33** |
| goals_conceded | 1.33 | 1.67 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.22 | 1.71 | **1.97** |
| hands.hold_mean_s | 1.91 | 1.23 | **1.57** |
| hands.holds | 2.67 | 2 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.36 | 1.77 | **1.56** |
| line_dist_max_m | 7.79 | 8.29 | **8.04** |
| line_dist_mean_m | 4.51 | 4.55 | **4.53** |
| parries | 1.67 | 2.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.92 | 1.25 | **1.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 6.67 | **5.83** |
| rush_per_10min | 5 | 6.67 | **5.83** |
| saves | 3.67 | 4.67 | **4.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.60 | 19.84 | **18.72** |
| attacking.anchor_dist_m.forward | 18.84 | 22.29 | **20.57** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 14.93 | 16.84 | **15.89** |
| attacking.anchor_dist_shape_m.defender | 13.94 | 14.94 | **14.44** |
| attacking.anchor_dist_shape_m.forward | 13.52 | 17.34 | **15.43** |
| attacking.anchor_dist_shape_m.midfielder | 8.62 | 10.10 | **9.36** |
| attacking.bbox_area_m2 | 1929.4 | 1881.5 | **1905.4** |
| attacking.bbox_depth_m | 42.47 | 40.59 | **41.53** |
| attacking.bbox_width_m | 44.40 | 44.95 | **44.68** |
| attacking.length_m | 42.47 | 40.59 | **41.53** |
| attacking.nearest_mate_mean_m | 12.46 | 12.07 | **12.27** |
| attacking.nearest_mate_p10_m | 6.42 | 5.96 | **6.19** |
| attacking.pct_of_open_play | 50.59 | 49.41 | **50** |
| attacking.stretch_m | 19.60 | 19.16 | **19.38** |
| attacking.width_m | 44.40 | 44.95 | **44.68** |
| defending.anchor_dist_m.defender | 15.75 | 17.93 | **16.84** |
| defending.anchor_dist_m.forward | 24.74 | 25.77 | **25.26** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.52 | **2.49** |
| defending.anchor_dist_m.midfielder | 15.65 | 16.63 | **16.14** |
| defending.anchor_dist_shape_m.defender | 14.80 | 16.07 | **15.43** |
| defending.anchor_dist_shape_m.forward | 16.16 | 19.46 | **17.81** |
| defending.anchor_dist_shape_m.midfielder | 8.16 | 9.54 | **8.85** |
| defending.bbox_area_m2 | 1421.2 | 1371.1 | **1396.1** |
| defending.bbox_depth_m | 36.62 | 35.48 | **36.05** |
| defending.bbox_width_m | 37.31 | 36.89 | **37.10** |
| defending.length_m | 36.62 | 35.48 | **36.05** |
| defending.line_x_std_m | 4.99 | 4.32 | **4.66** |
| defending.line_x_variance_m2 | 46.38 | 37.35 | **41.87** |
| defending.nearest_mate_mean_m | 10.70 | 10.35 | **10.52** |
| defending.nearest_mate_p10_m | 6.02 | 5.83 | **5.92** |
| defending.pct_of_open_play | 49.41 | 50.59 | **50** |
| defending.pct_outfield_behind_ball | 72.10 | 73.81 | **72.95** |
| defending.stretch_m | 16.58 | 16.01 | **16.29** |
| defending.swarm2_pct | 0.29 | 0.47 | **0.38** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.31 | 36.89 | **37.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.67 | 25 | **24.33** |
| counterpress_pct | 63.15 | 69.22 | **66.19** |
| forward_recovery_speed_mps_0_5s | 6.72 | 6.74 | **6.73** |
| forward_sprint_share_0_5s | 63.11 | 62.26 | **62.68** |
| forward_sprint_share_0_5s_7mps | 54.23 | 52.83 | **53.53** |
| forwards_staying_high_mean | 1.46 | 1.54 | **1.50** |
| in_shape_at_turnover_pct | 64.62 | 55.46 | **60.04** |
| mid_recovery_speed_mps_0_5s | 5.99 | 6.07 | **6.03** |
| mid_sprint_share_0_5s | 51.95 | 53.05 | **52.50** |
| mid_sprint_share_0_5s_7mps | 40.46 | 40.68 | **40.57** |
| outfield_stamina_end_permille | 920.5 | 909.8 | **915.1** |
| pct_outfield_behind_ball_at_3s | 72.26 | 77.81 | **75.04** |
| pct_outfield_behind_ball_at_6s | 73.24 | 76.52 | **74.88** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.12 | 8.45 | **8.29** |
| time_to_shape_s | 0.82 | 0.80 | **0.81** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.90 | 18.46 | **19.18** |
| time_to_shape_static_s | 0.53 | 0.69 | **0.61** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.29 | 18.06 | **17.17** |
| cluster_pct | 5.00 | 3.69 | **4.35** |
| depth_m | 40.88 | 39.41 | **40.14** |
| forward_options_mean | 0.53 | 0.55 | **0.54** |
| nearest_option_dist_m | 13.24 | 13.12 | **13.18** |
| open_options_mean | 2.98 | 3.17 | **3.08** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.95 | 68.26 | **67.11** |
| passes_completed_tracked | 104.7 | 102 | **103.3** |
| release_pass_completed_pct | 58.89 | 32.78 | **45.83** |
| releases_per_10min | 5 | 4 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0 | **0.33** |
| ticks_with_le1_option_pct | 32.67 | 27.65 | **30.16** |
| width_m | 42.85 | 44.32 | **43.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.71 | 9.70 | **9.70** |
| accel_gt10_pct | 33.96 | 33.99 | **33.98** |
| accel_mean_mps2 | 9.69 | 9.68 | **9.68** |
| class_time_pct.0 | 6.16 | 6.44 | **6.30** |
| class_time_pct.1 | 2.81 | 2.70 | **2.76** |
| class_time_pct.2 | 68.14 | 70.97 | **69.55** |
| class_time_pct.3 | 22.89 | 19.89 | **21.39** |
| dspeed_max_mps_per_tick | 6.41 | 6.70 | **6.56** |
| heading_change_p95_deg_per_tick_gt3mps | 3.76 | 3.92 | **3.84** |
| heading_change_pct.0_10 | 98.63 | 98.69 | **98.66** |
| heading_change_pct.10_45 | 1.36 | 1.30 | **1.33** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.64 | 5.40 | **5.52** |
| lateral_accel_mean_mps2 | 5.98 | 6.11 | **6.05** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 93.10 | 88.90 | **91.00** |
| side_flips_by_class.0_share_pct | 39.41 | 40.39 | **39.90** |
| side_flips_by_class.1_per_player_min | 28.53 | 27.65 | **28.09** |
| side_flips_by_class.1_share_pct | 5.57 | 5.28 | **5.42** |
| side_flips_by_class.2_per_player_min | 9.31 | 8.58 | **8.94** |
| side_flips_by_class.2_share_pct | 44.07 | 43.16 | **43.62** |
| side_flips_by_class.3_per_player_min | 7.11 | 7.93 | **7.52** |
| side_flips_by_class.3_share_pct | 10.94 | 11.17 | **11.06** |
| side_flips_cause.desired_per_player_min | 5.80 | 5.79 | **5.79** |
| side_flips_cause.filter_per_player_min | 7.18 | 7.01 | **7.09** |
| side_flips_cause.limiter_per_player_min | 0.67 | 0.72 | **0.69** |
| side_flips_cause.sampler_per_player_min | 0.77 | 0.60 | **0.69** |
| side_flips_per_player_min | 14.42 | 14.11 | **14.27** |
| side_flips_schmitt_per_player_min | 31.59 | 31.31 | **31.45** |
| side_flips_speed_ge3_per_player_min | 17.07 | 16.44 | **16.76** |
| side_flips_speed_lt3_per_player_min | 7.92 | 8.08 | **8.00** |
| speed_oscillation_pct | 3.61 | 3.46 | **3.54** |
| turn_rate_mean_deg_per_s | 79.76 | 79.48 | **79.62** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.27 | 10.57 | **11.42** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.23 | 12.23 | **12.73** |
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
| cruise_over72_pct | 35.34 | 37.08 | **36.21** |
| dual_chaser_pct_of_loose | 14.53 | 15.70 | **15.11** |
| dual_chaser_ticks_per_min | 334.5 | 361.9 | **348.2** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.37 | 0 | **0.18** |
| mark_steal_per_defender_min | 0.11 | 0.18 | **0.14** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.33 | 24.67 | **23** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 18.67 | 21.67 | **20.17** |
| headers_shot | 1.67 | 3 | **2.33** |
| jumps_gk | 3.67 | 3 | **3.33** |
| jumps_outfield | 48 | 51.33 | **49.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.53 | 36.05 | 31-46 |
| width_m | 44.68 | 37.10 | 35-48 |
| stretch_m | 19.38 (outside) | 16.29 (outside) | 7-16 |
| nearest_mate_mean_m | 12.27 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.19 | 5.92 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `41ee1f0394112191` | |
| 5 | `92c92b2f6774f01f` | |
| 6 | `73f74872181490b3` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.10, shots_total = 11.67, ticks_simulated = 37079

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.67 | **1.33** |
| goals | 1 | 1 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.72 | 78.29 | **80.01** |
| possession_pct | 53.92 | 46.08 | **50** |
| shots | 7.33 | 4.33 | **5.83** |
| shots_on_target | 2.67 | 2.33 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 4.33 | **5.83** |
| goals_per_shot | 0.15 | 0.24 | **0.19** |
| mean_distance_m | 10.49 | 13.12 | **11.80** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 4.33 | **5.83** |
| sot_pct | 37.62 | 64.81 | **51.22** |
| xg | 1.68 | 0.76 | **1.22** |
| xg_per_10min | 1.68 | 0.76 | **1.22** |
| xg_per_shot | 0.24 | 0.17 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 144 | 158.3 | **151.2** |
| clearances_per_10min | 4 | 8.33 | **6.17** |
| completion.ground_pct | 88.67 | 92.99 | **90.83** |
| completion.lofted_pct | 31.18 | 30.42 | **30.80** |
| completion.switch_pct | 0 | 16.67 | **8.33** |
| completion.through_pct | 88.75 | 85.88 | **87.31** |
| completion_pct | 74.91 | 72.99 | **73.95** |
| forward_share_pct | 65.06 | 62.92 | **63.99** |
| ground_share_pct | 38.67 | 36.86 | **37.76** |
| intercepted_pct | 22.60 | 22.93 | **22.76** |
| lofted_share_pct | 23.88 | 28.48 | **26.18** |
| mean_length_m | 15.42 | 16.42 | **15.92** |
| restart_passes_per_10min | 6 | 6 | **6** |
| switch_share_pct | 0.25 | 0.90 | **0.58** |
| through_share_pct | 37.46 | 34.66 | **36.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.33 | 23.33 | **26.33** |
| interceptions_per_10min | 36.33 | 32.33 | **34.33** |
| tackle_attempts_per_10min | 13 | 17.67 | **15.33** |
| tackle_success_pct | 71.86 | 67.59 | **69.73** |
| tackles_won_per_10min | 9.33 | 11.67 | **10.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.33 | **0.30** |
| closing_down_median_s | 0.01 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 53.43 | 47.84 | **50.64** |
| pressure_share_pct | 30.49 | 34.57 | **32.53** |
| receptions_per_10min | 173.7 | 162 | **167.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 5.34 | **5.05** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.67 | 13 | **10.33** |
| shot_pct_of_high_turnovers | 22.25 | 10.29 | **16.27** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.67 | **1.33** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.67 | **1.33** |
| fouls_per_yellow | 1 | 2 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 1 | **0.67** |
| yellow_cards_per_10min | 0.33 | 1 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14 | 15.33 | **14.67** |
| controlled_player_episodes_per_10min | 99.33 | 99.33 | **99.33** |
| episodes_per_10min | 127 | 127 | **127** |
| initiated_per_10min | 64.67 | 62.33 | **63.50** |
| off_ball_episodes_per_10min | 97.67 | 97.67 | **97.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 41.27 | **33.13** |
| catches | 0.67 | 2 | **1.33** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 1.67 | 2.67 | **2.17** |
| dive.down_max_ticks | 18.33 | 48 | **33.17** |
| dive.down_mean_ticks | 16.75 | 21.25 | **19** |
| dive.duration_max_ticks | 29.33 | 71.33 | **50.33** |
| dive.duration_mean_ticks | 23.88 | 42 | **32.94** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 8.33 | 16.67 | **12.50** |
| dive.live_ball_down.airborne_ticks_per_10min | 22.33 | 27.33 | **24.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 23.33 | 29.33 | **26.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 1.33 | **4.67** |
| dive.live_ball_down_ticks | 31.33 | 30.67 | **31** |
| dive.live_ball_down_ticks_per_10min | 31.33 | 30.67 | **31** |
| dive.per_10min | 1.67 | 2.67 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.38 | 82.83 | **67.60** |
| excursion_mean_s | 0.79 | 0.95 | **0.87** |
| excursions_gt1s_per_10min | 0.33 | 2.67 | **1.50** |
| gathers | 1 | 2.33 | **1.67** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.97 | 0.70 | **0.83** |
| hands.hold_mean_s | 0.97 | 0.79 | **0.88** |
| hands.holds | 1 | 2 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 2.56 | 3.38 | **2.97** |
| line_dist_max_m | 7.20 | 7.67 | **7.44** |
| line_dist_mean_m | 4.55 | 4.58 | **4.57** |
| parries | 1 | 2 | **1.50** |
| parry_central_rest_pct | 50 | 0 | **25** |
| pct_outside_6yd | 0.26 | 1.22 | **0.74** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 2 | 7.67 | **4.83** |
| rush_per_10min | 2 | 7.67 | **4.83** |
| saves | 1.67 | 4 | **2.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.93 | 19.02 | **17.97** |
| attacking.anchor_dist_m.forward | 23.05 | 20.41 | **21.73** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 17.16 | 15.90 | **16.53** |
| attacking.anchor_dist_shape_m.defender | 13.58 | 13.91 | **13.75** |
| attacking.anchor_dist_shape_m.forward | 16.95 | 15.74 | **16.35** |
| attacking.anchor_dist_shape_m.midfielder | 10.99 | 9.62 | **10.30** |
| attacking.bbox_area_m2 | 1787.6 | 1914.5 | **1851.1** |
| attacking.bbox_depth_m | 40.03 | 41.02 | **40.52** |
| attacking.bbox_width_m | 43.46 | 45.48 | **44.47** |
| attacking.length_m | 40.03 | 41.02 | **40.52** |
| attacking.nearest_mate_mean_m | 11.73 | 12.24 | **11.98** |
| attacking.nearest_mate_p10_m | 6.20 | 5.95 | **6.07** |
| attacking.pct_of_open_play | 50.31 | 49.69 | **50** |
| attacking.stretch_m | 18.62 | 19.38 | **19.00** |
| attacking.width_m | 43.46 | 45.48 | **44.47** |
| defending.anchor_dist_m.defender | 15.38 | 17.85 | **16.61** |
| defending.anchor_dist_m.forward | 25.77 | 24.10 | **24.93** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.54 | 16.43 | **16.98** |
| defending.anchor_dist_shape_m.defender | 14.41 | 15.04 | **14.73** |
| defending.anchor_dist_shape_m.forward | 18.03 | 17.46 | **17.74** |
| defending.anchor_dist_shape_m.midfielder | 10.57 | 9.39 | **9.98** |
| defending.bbox_area_m2 | 1391.5 | 1474.4 | **1432.9** |
| defending.bbox_depth_m | 36.07 | 36.47 | **36.27** |
| defending.bbox_width_m | 37.23 | 38.46 | **37.84** |
| defending.length_m | 36.07 | 36.47 | **36.27** |
| defending.line_x_std_m | 4.87 | 5.49 | **5.18** |
| defending.line_x_variance_m2 | 45.01 | 53.18 | **49.09** |
| defending.nearest_mate_mean_m | 10.43 | 10.82 | **10.63** |
| defending.nearest_mate_p10_m | 5.95 | 5.95 | **5.95** |
| defending.pct_of_open_play | 49.69 | 50.31 | **50** |
| defending.pct_outfield_behind_ball | 74.08 | 68.43 | **71.26** |
| defending.stretch_m | 16.35 | 16.69 | **16.52** |
| defending.swarm2_pct | 0 | 0.22 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.23 | 38.46 | **37.84** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.33 | 25 | **27.17** |
| counterpress_pct | 60.61 | 57.59 | **59.10** |
| forward_recovery_speed_mps_0_5s | 6.68 | 6.99 | **6.83** |
| forward_sprint_share_0_5s | 61.59 | 66.41 | **64.00** |
| forward_sprint_share_0_5s_7mps | 52.65 | 57.87 | **55.26** |
| forwards_staying_high_mean | 1.46 | 1.52 | **1.49** |
| in_shape_at_turnover_pct | 63.14 | 55.41 | **59.27** |
| mid_recovery_speed_mps_0_5s | 6.19 | 5.98 | **6.09** |
| mid_sprint_share_0_5s | 56.94 | 50.58 | **53.76** |
| mid_sprint_share_0_5s_7mps | 44.17 | 40.02 | **42.10** |
| outfield_stamina_end_permille | 890.6 | 896.2 | **893.4** |
| pct_outfield_behind_ball_at_3s | 75.50 | 76.19 | **75.84** |
| pct_outfield_behind_ball_at_6s | 77.20 | 77.39 | **77.29** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.08 | 21.85 | **14.97** |
| time_to_shape_s | 0.68 | 1.01 | **0.84** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 15.66 | 23.91 | **19.78** |
| time_to_shape_static_s | 0.75 | 0.84 | **0.79** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.68 | 16.68 | **18.18** |
| cluster_pct | 3.37 | 6.07 | **4.72** |
| depth_m | 40.34 | 39.20 | **39.77** |
| forward_options_mean | 0.50 | 0.64 | **0.57** |
| nearest_option_dist_m | 13.65 | 13.09 | **13.37** |
| open_options_mean | 2.93 | 3.26 | **3.10** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.93 | 65.54 | **65.73** |
| passes_completed_tracked | 108.3 | 119.7 | **114** |
| release_pass_completed_pct | 33.33 | 13.33 | **23.33** |
| releases_per_10min | 1.33 | 4.67 | **3** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 35.71 | 26.37 | **31.04** |
| width_m | 43.44 | 44.93 | **44.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.01 | 10.06 | **10.03** |
| accel_gt10_pct | 35.15 | 35.26 | **35.20** |
| accel_mean_mps2 | 9.98 | 10.04 | **10.01** |
| class_time_pct.0 | 6.26 | 6.02 | **6.14** |
| class_time_pct.1 | 2.89 | 2.94 | **2.92** |
| class_time_pct.2 | 70.82 | 71.49 | **71.16** |
| class_time_pct.3 | 20.03 | 19.54 | **19.79** |
| dspeed_max_mps_per_tick | 7.03 | 6.48 | **6.75** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.80 | **3.80** |
| heading_change_pct.0_10 | 98.68 | 98.70 | **98.69** |
| heading_change_pct.10_45 | 1.31 | 1.30 | **1.30** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.97 | 6.22 | **6.10** |
| lateral_accel_mean_mps2 | 6.13 | 6.07 | **6.10** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 92.36 | 102.6 | **97.49** |
| side_flips_by_class.0_share_pct | 38.57 | 39.81 | **39.19** |
| side_flips_by_class.1_per_player_min | 30.03 | 27.39 | **28.71** |
| side_flips_by_class.1_share_pct | 5.78 | 5.21 | **5.50** |
| side_flips_by_class.2_per_player_min | 9.43 | 9.71 | **9.57** |
| side_flips_by_class.2_share_pct | 44.55 | 44.71 | **44.63** |
| side_flips_by_class.3_per_player_min | 8.30 | 8.27 | **8.29** |
| side_flips_by_class.3_share_pct | 11.10 | 10.27 | **10.69** |
| side_flips_cause.desired_per_player_min | 5.73 | 6.45 | **6.09** |
| side_flips_cause.filter_per_player_min | 7.81 | 7.61 | **7.71** |
| side_flips_cause.limiter_per_player_min | 0.80 | 0.65 | **0.73** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.82 | **0.73** |
| side_flips_per_player_min | 14.99 | 15.53 | **15.26** |
| side_flips_schmitt_per_player_min | 34.49 | 33.38 | **33.93** |
| side_flips_speed_ge3_per_player_min | 16.95 | 17.64 | **17.30** |
| side_flips_speed_lt3_per_player_min | 8.84 | 9.04 | **8.94** |
| speed_oscillation_pct | 3.42 | 3.53 | **3.48** |
| turn_rate_mean_deg_per_s | 80.69 | 79.61 | **80.15** |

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
| correction_vel_corrected_p99_mps | 12.27 | 11.53 | **11.90** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.13 | 13.16 | **13.14** |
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
| depth.mean_cm | 10.61 | 10.61 | **10.61** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.72 | 39.22 | **38.47** |
| dual_chaser_pct_of_loose | 15.21 | 15.63 | **15.42** |
| dual_chaser_ticks_per_min | 345.9 | 355.4 | **350.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.06 | **0.03** |
| engagers3_ticks_per_min | 0 | 0.47 | **0.23** |
| mark_steal_per_defender_min | 0.10 | 0.15 | **0.12** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22 | 20.67 | **21.33** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 19.67 | 19.33 | **19.50** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 1 | 3 | **2** |
| jumps_outfield | 47.67 | 54 | **50.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.52 | 36.27 | 31-46 |
| width_m | 44.47 | 37.84 | 35-48 |
| stretch_m | 19.00 (outside) | 16.52 (outside) | 7-16 |
| nearest_mate_mean_m | 11.98 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.07 | 5.95 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6cf815f2ba1bc685` | |
| 5 | `fbdbc4c2e42a70e8` | |
| 6 | `60ca150e913118a3` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.84, shots_total = 10.67, ticks_simulated = 37566

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 2.33 | 1 | **1.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 76.89 | 78.10 | **77.49** |
| possession_pct | 49.30 | 50.70 | **50** |
| shots | 5.33 | 5.33 | **5.33** |
| shots_on_target | 3.33 | 2.33 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 5.33 | **5.33** |
| goals_per_shot | 0.46 | 0.21 | **0.34** |
| mean_distance_m | 9.51 | 14.68 | **12.10** |
| outside_box_pct | 0 | 22.22 | **11.11** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.33 | 5.33 | **5.33** |
| sot_pct | 60.48 | 40.48 | **50.48** |
| xg | 1.29 | 0.81 | **1.05** |
| xg_per_10min | 1.29 | 0.81 | **1.05** |
| xg_per_shot | 0.25 | 0.14 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 179.3 | 152.7 | **166** |
| clearances_per_10min | 4.67 | 3.33 | **4** |
| completion.ground_pct | 89.85 | 89.65 | **89.75** |
| completion.lofted_pct | 32.84 | 34.48 | **33.66** |
| completion.switch_pct | 83.33 | 25 | **54.17** |
| completion.through_pct | 90.03 | 89.98 | **90.00** |
| completion_pct | 74.65 | 74.31 | **74.48** |
| forward_share_pct | 61.53 | 63.46 | **62.50** |
| ground_share_pct | 40.73 | 32.39 | **36.56** |
| intercepted_pct | 20.93 | 22.01 | **21.47** |
| lofted_share_pct | 26.79 | 28.36 | **27.57** |
| mean_length_m | 15.95 | 16.21 | **16.08** |
| restart_passes_per_10min | 6.67 | 8 | **7.33** |
| switch_share_pct | 0.75 | 0.67 | **0.71** |
| through_share_pct | 32.48 | 39.25 | **35.87** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27 | 32.67 | **29.83** |
| interceptions_per_10min | 33.67 | 37 | **35.33** |
| tackle_attempts_per_10min | 22.67 | 19.33 | **21** |
| tackle_success_pct | 62.85 | 67.14 | **65.00** |
| tackles_won_per_10min | 14.67 | 12.67 | **13.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.38 | **0.38** |
| closing_down_median_s | 0.06 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 50.51 | 55.41 | **52.96** |
| pressure_share_pct | 24.41 | 25.41 | **24.91** |
| receptions_per_10min | 170.7 | 195 | **182.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.01 | 5.81 | **6.41** |
| goals_within_10s_per_10min | 1 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 13.67 | 10.33 | **12** |
| shot_pct_of_high_turnovers | 12.14 | 15.78 | **13.96** |
| shots_within_10s_per_10min | 1.67 | 2 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 1 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | 1 | 2 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0.67 | **0.67** |
| yellow_cards_per_10min | 0.67 | 0.67 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13 | 17 | **15** |
| controlled_player_episodes_per_10min | 104 | 108.7 | **106.3** |
| episodes_per_10min | 142.7 | 142.7 | **142.7** |
| initiated_per_10min | 71.33 | 71.33 | **71.33** |
| off_ball_episodes_per_10min | 112.7 | 112.7 | **112.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.67 | 12.50 | **27.08** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 3.33 | 3.67 | **3.50** |
| dive.down_max_ticks | 27.33 | 31 | **29.17** |
| dive.down_mean_ticks | 17.08 | 21.17 | **19.12** |
| dive.duration_max_ticks | 36.33 | 36.33 | **36.33** |
| dive.duration_mean_ticks | 26.58 | 26.17 | **26.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 16.67 | **12.50** |
| dive.live_ball_down.airborne_ticks_per_10min | 30.33 | 31.67 | **31** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 33 | 39 | **36** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 20.33 | **14.17** |
| dive.live_ball_down_ticks | 41 | 59.33 | **50.17** |
| dive.live_ball_down_ticks_per_10min | 41 | 59.33 | **50.17** |
| dive.per_10min | 3.33 | 3.67 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.25 | 55.39 | **53.32** |
| excursion_mean_s | 1.39 | 1.12 | **1.25** |
| excursions_gt1s_per_10min | 0.33 | 1 | **0.67** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 1 | 2.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 1 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 0.57 | **0.98** |
| hands.hold_mean_s | 1.38 | 1.70 | **1.54** |
| hands.holds | 1 | 0.33 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 2.27 | 3.39 | **2.83** |
| line_dist_max_m | 7.40 | 8.49 | **7.95** |
| line_dist_mean_m | 4.59 | 4.60 | **4.59** |
| parries | 1.33 | 1.33 | **1.33** |
| parry_central_rest_pct | 0 | 50 | **25** |
| pct_outside_6yd | 0.47 | 0.44 | **0.46** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 3 | 2.67 | **2.83** |
| rush_per_10min | 3 | 2.67 | **2.83** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.11 | 19.01 | **19.06** |
| attacking.anchor_dist_m.forward | 21.19 | 22.38 | **21.79** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.51 | 14.99 | **15.25** |
| attacking.anchor_dist_shape_m.defender | 16.20 | 15.07 | **15.64** |
| attacking.anchor_dist_shape_m.forward | 15.90 | 17.56 | **16.73** |
| attacking.anchor_dist_shape_m.midfielder | 9.79 | 8.63 | **9.21** |
| attacking.bbox_area_m2 | 1809.1 | 1762.3 | **1785.7** |
| attacking.bbox_depth_m | 40.54 | 38.36 | **39.45** |
| attacking.bbox_width_m | 43.60 | 44.58 | **44.09** |
| attacking.length_m | 40.54 | 38.36 | **39.45** |
| attacking.nearest_mate_mean_m | 11.92 | 11.70 | **11.81** |
| attacking.nearest_mate_p10_m | 5.94 | 5.78 | **5.86** |
| attacking.pct_of_open_play | 51.56 | 48.44 | **50** |
| attacking.stretch_m | 18.93 | 18.42 | **18.67** |
| attacking.width_m | 43.60 | 44.58 | **44.09** |
| defending.anchor_dist_m.defender | 17.46 | 17.65 | **17.56** |
| defending.anchor_dist_m.forward | 24.96 | 24.79 | **24.87** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.48 | **2.47** |
| defending.anchor_dist_m.midfielder | 15.99 | 15.51 | **15.75** |
| defending.anchor_dist_shape_m.defender | 16.64 | 15.88 | **16.26** |
| defending.anchor_dist_shape_m.forward | 17.74 | 18.68 | **18.21** |
| defending.anchor_dist_shape_m.midfielder | 9.39 | 8.90 | **9.15** |
| defending.bbox_area_m2 | 1419.2 | 1352.5 | **1385.8** |
| defending.bbox_depth_m | 36.14 | 34.82 | **35.48** |
| defending.bbox_width_m | 37.74 | 37.20 | **37.47** |
| defending.length_m | 36.14 | 34.82 | **35.48** |
| defending.line_x_std_m | 5.23 | 4.68 | **4.95** |
| defending.line_x_variance_m2 | 47.90 | 41.12 | **44.51** |
| defending.nearest_mate_mean_m | 10.55 | 10.36 | **10.45** |
| defending.nearest_mate_p10_m | 5.71 | 5.87 | **5.79** |
| defending.pct_of_open_play | 48.44 | 51.56 | **50** |
| defending.pct_outfield_behind_ball | 71.46 | 71.40 | **71.43** |
| defending.stretch_m | 16.45 | 15.99 | **16.22** |
| defending.swarm2_pct | 2.60 | 0.03 | **1.31** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.74 | 37.20 | **37.47** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32 | 32.33 | **32.17** |
| counterpress_pct | 64.96 | 59.24 | **62.10** |
| forward_recovery_speed_mps_0_5s | 6.97 | 6.83 | **6.90** |
| forward_sprint_share_0_5s | 66.88 | 63.86 | **65.37** |
| forward_sprint_share_0_5s_7mps | 57.66 | 54.65 | **56.15** |
| forwards_staying_high_mean | 1.61 | 1.46 | **1.53** |
| in_shape_at_turnover_pct | 69.02 | 62.36 | **65.69** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.07 | **6.14** |
| mid_sprint_share_0_5s | 56.42 | 52.78 | **54.60** |
| mid_sprint_share_0_5s_7mps | 45.26 | 40.50 | **42.88** |
| outfield_stamina_end_permille | 884.4 | 880.1 | **882.3** |
| pct_outfield_behind_ball_at_3s | 70.71 | 72.12 | **71.42** |
| pct_outfield_behind_ball_at_6s | 73.71 | 77.35 | **75.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.99 | 14.41 | **15.70** |
| time_to_shape_s | 0.63 | 0.87 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.49 | 24.27 | **20.88** |
| time_to_shape_static_s | 0.36 | 0.63 | **0.49** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.51 | 18.16 | **17.83** |
| cluster_pct | 4.51 | 4.42 | **4.46** |
| depth_m | 39.86 | 36.97 | **38.42** |
| forward_options_mean | 0.56 | 0.56 | **0.56** |
| nearest_option_dist_m | 13.28 | 13.20 | **13.24** |
| open_options_mean | 3.34 | 3.67 | **3.50** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.34 | 67.26 | **67.80** |
| passes_completed_tracked | 136.7 | 112 | **124.3** |
| release_pass_completed_pct | 41.90 | 0 | **20.95** |
| releases_per_10min | 6.33 | 2.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.33 | **0.33** |
| ticks_with_le1_option_pct | 26.39 | 20.43 | **23.41** |
| width_m | 43.09 | 44.27 | **43.68** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.30 | 10.25 | **10.27** |
| accel_gt10_pct | 36.53 | 36.30 | **36.42** |
| accel_mean_mps2 | 10.27 | 10.21 | **10.24** |
| class_time_pct.0 | 6.49 | 6.21 | **6.35** |
| class_time_pct.1 | 3.12 | 3.00 | **3.06** |
| class_time_pct.2 | 70.16 | 72.70 | **71.43** |
| class_time_pct.3 | 20.24 | 18.09 | **19.17** |
| dspeed_max_mps_per_tick | 6.74 | 6.77 | **6.76** |
| heading_change_p95_deg_per_tick_gt3mps | 3.84 | 3.80 | **3.82** |
| heading_change_pct.0_10 | 98.59 | 98.65 | **98.62** |
| heading_change_pct.10_45 | 1.41 | 1.34 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.72 | 6.48 | **6.60** |
| lateral_accel_mean_mps2 | 6.21 | 6.20 | **6.20** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 102.4 | 97.51 | **99.93** |
| side_flips_by_class.0_share_pct | 39.58 | 37.56 | **38.57** |
| side_flips_by_class.1_per_player_min | 30.82 | 33.69 | **32.26** |
| side_flips_by_class.1_share_pct | 5.75 | 6.27 | **6.01** |
| side_flips_by_class.2_per_player_min | 10.35 | 10.22 | **10.29** |
| side_flips_by_class.2_share_pct | 43.41 | 46.08 | **44.75** |
| side_flips_by_class.3_per_player_min | 9.33 | 8.98 | **9.16** |
| side_flips_by_class.3_share_pct | 11.26 | 10.09 | **10.67** |
| side_flips_cause.desired_per_player_min | 6.66 | 6.35 | **6.50** |
| side_flips_cause.filter_per_player_min | 8.53 | 8.09 | **8.31** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.89 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.79 | **0.76** |
| side_flips_per_player_min | 16.75 | 16.12 | **16.44** |
| side_flips_schmitt_per_player_min | 35.42 | 35.06 | **35.24** |
| side_flips_speed_ge3_per_player_min | 18.67 | 17.65 | **18.16** |
| side_flips_speed_lt3_per_player_min | 10.47 | 10.85 | **10.66** |
| speed_oscillation_pct | 3.61 | 3.60 | **3.60** |
| turn_rate_mean_deg_per_s | 81.65 | 80.53 | **81.09** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.64 | 12.79 | **12.72** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.49 | 13.43 | **13.96** |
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
| depth.mean_cm | 10.00 | 10.00 | **10.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.45 | 40.45 | **39.95** |
| dual_chaser_pct_of_loose | 16.08 | 14.82 | **15.45** |
| dual_chaser_ticks_per_min | 369.9 | 341.4 | **355.6** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.43 | 0 | **0.22** |
| mark_steal_per_defender_min | 0.05 | 0.04 | **0.04** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.67 | 31.33 | **27.50** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 22.33 | 27.33 | **24.83** |
| headers_shot | 0.67 | 2.33 | **1.50** |
| jumps_gk | 2.67 | 1 | **1.83** |
| jumps_outfield | 63 | 70 | **66.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.45 | 35.48 | 31-46 |
| width_m | 44.09 | 37.47 | 35-48 |
| stretch_m | 18.67 (outside) | 16.22 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.79 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `493eb80c65c7b285` | |
| 5 | `409b9b26afd12698` | |
| 6 | `997803e738de6417` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.18, shots_total = 11.33, ticks_simulated = 37098

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1 | **1.50** |
| goals | 0.67 | 1 | **0.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 80.08 | 79.95 | **80.02** |
| possession_pct | 47.95 | 52.05 | **50** |
| shots | 3.67 | 7.67 | **5.67** |
| shots_on_target | 1.33 | 2 | **1.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 7.67 | **5.67** |
| goals_per_shot | 0.22 | 0.11 | **0.17** |
| mean_distance_m | 12.25 | 14.20 | **13.23** |
| outside_box_pct | 0 | 12.50 | **6.25** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.66 | 7.65 | **5.66** |
| sot_pct | 38.89 | 26.89 | **32.89** |
| xg | 0.59 | 1.19 | **0.89** |
| xg_per_10min | 0.59 | 1.19 | **0.89** |
| xg_per_shot | 0.16 | 0.15 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 144.1 | 159.8 | **151.9** |
| clearances_per_10min | 6.32 | 4.33 | **5.33** |
| completion.ground_pct | 93.69 | 87.44 | **90.56** |
| completion.lofted_pct | 33.91 | 32.45 | **33.18** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 86.15 | 90.05 | **88.10** |
| completion_pct | 74.58 | 75.59 | **75.08** |
| forward_share_pct | 66.14 | 59.41 | **62.77** |
| ground_share_pct | 40.13 | 46.95 | **43.54** |
| intercepted_pct | 21.49 | 19.26 | **20.37** |
| lofted_share_pct | 28.02 | 23.11 | **25.57** |
| mean_length_m | 16.45 | 15.71 | **16.08** |
| restart_passes_per_10min | 7.32 | 6.33 | **6.82** |
| switch_share_pct | 0 | 0.41 | **0.21** |
| through_share_pct | 31.85 | 29.93 | **30.89** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.31 | 22.63 | **21.97** |
| interceptions_per_10min | 30.29 | 30.96 | **30.63** |
| tackle_attempts_per_10min | 15.31 | 15.64 | **15.48** |
| tackle_success_pct | 53.99 | 62.99 | **58.49** |
| tackles_won_per_10min | 7.99 | 9.98 | **8.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.27 | **0.35** |
| closing_down_median_s | 0.03 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 53.77 | 51.82 | **52.80** |
| pressure_share_pct | 24.70 | 29.22 | **26.96** |
| receptions_per_10min | 172.4 | 157.1 | **164.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 5.56 | **5.56** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.33 | 10.65 | **8.99** |
| shot_pct_of_high_turnovers | 25.56 | 22.22 | **23.89** |
| shots_within_10s_per_10min | 1.66 | 2.99 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 2 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.99 | 1.00 | **1.50** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.66 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.64 | 13.65 | **13.64** |
| controlled_player_episodes_per_10min | 88.86 | 85.20 | **87.03** |
| episodes_per_10min | 118.2 | 118.2 | **118.2** |
| initiated_per_10min | 58.24 | 59.91 | **59.08** |
| off_ball_episodes_per_10min | 90.87 | 90.87 | **90.87** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.33 | 50 | **51.67** |
| catches | 2 | 0.33 | **1.17** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3 | 2 | **2.50** |
| dive.down_max_ticks | 23 | 31.67 | **27.33** |
| dive.down_mean_ticks | 11.37 | 21.17 | **16.27** |
| dive.duration_max_ticks | 36.67 | 37 | **36.83** |
| dive.duration_mean_ticks | 27.40 | 27.44 | **27.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 16.67 | 33.33 | **25** |
| dive.live_ball_down.airborne_ticks_per_10min | 23.29 | 13.30 | **18.30** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 32.27 | 13.96 | **23.11** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 1.33 | **0.66** |
| dive.live_ball_down_ticks | 32.33 | 15.33 | **23.83** |
| dive.live_ball_down_ticks_per_10min | 32.27 | 15.29 | **23.78** |
| dive.per_10min | 2.99 | 2.00 | **2.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.20 | 61.89 | **57.54** |
| excursion_mean_s | 1.32 | 1.07 | **1.20** |
| excursions_gt1s_per_10min | 2.33 | 0.67 | **1.50** |
| gathers | 2.33 | 0.33 | **1.33** |
| goals_conceded | 1 | 0.67 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.24 | 0.48 | **0.86** |
| hands.hold_mean_s | 1.01 | 1.45 | **1.23** |
| hands.holds | 2.33 | 0.33 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.99 | 0.93 | **1.46** |
| line_dist_max_m | 7.98 | 7.40 | **7.69** |
| line_dist_mean_m | 4.47 | 4.63 | **4.55** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.85 | 0.48 | **0.66** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.67 | 2.33 | **3** |
| rush_per_10min | 3.66 | 2.33 | **2.99** |
| saves | 3.33 | 0.67 | **2** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.66 | 21.60 | **19.63** |
| attacking.anchor_dist_m.forward | 22.85 | 20.75 | **21.80** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.22 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.48 | 16.71 | **16.60** |
| attacking.anchor_dist_shape_m.defender | 15.46 | 16.65 | **16.05** |
| attacking.anchor_dist_shape_m.forward | 16.49 | 16.66 | **16.57** |
| attacking.anchor_dist_shape_m.midfielder | 10.25 | 10.95 | **10.60** |
| attacking.bbox_area_m2 | 1764.7 | 1956.2 | **1860.4** |
| attacking.bbox_depth_m | 39.54 | 41.41 | **40.48** |
| attacking.bbox_width_m | 43.51 | 45.82 | **44.66** |
| attacking.length_m | 39.54 | 41.41 | **40.48** |
| attacking.nearest_mate_mean_m | 11.78 | 12.30 | **12.04** |
| attacking.nearest_mate_p10_m | 6.04 | 6.45 | **6.25** |
| attacking.pct_of_open_play | 45.15 | 54.85 | **50** |
| attacking.stretch_m | 18.53 | 19.58 | **19.05** |
| attacking.width_m | 43.51 | 45.82 | **44.66** |
| defending.anchor_dist_m.defender | 16.53 | 20.65 | **18.59** |
| defending.anchor_dist_m.forward | 25.54 | 22.81 | **24.18** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.20 | 16.75 | **16.97** |
| defending.anchor_dist_shape_m.defender | 15.98 | 17.59 | **16.79** |
| defending.anchor_dist_shape_m.forward | 17.88 | 17.52 | **17.70** |
| defending.anchor_dist_shape_m.midfielder | 10.23 | 10.53 | **10.38** |
| defending.bbox_area_m2 | 1376.9 | 1425.7 | **1401.3** |
| defending.bbox_depth_m | 36.06 | 35.89 | **35.97** |
| defending.bbox_width_m | 36.94 | 38.06 | **37.50** |
| defending.length_m | 36.06 | 35.89 | **35.97** |
| defending.line_x_std_m | 4.39 | 5.20 | **4.80** |
| defending.line_x_variance_m2 | 36.46 | 48.32 | **42.39** |
| defending.nearest_mate_mean_m | 10.67 | 10.41 | **10.54** |
| defending.nearest_mate_p10_m | 6.19 | 5.51 | **5.85** |
| defending.pct_of_open_play | 54.85 | 45.15 | **50** |
| defending.pct_outfield_behind_ball | 71.42 | 72.63 | **72.02** |
| defending.stretch_m | 16.13 | 16.47 | **16.30** |
| defending.swarm2_pct | 0.03 | 2.62 | **1.32** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.94 | 38.06 | **37.50** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.96 | 25.96 | **25.96** |
| counterpress_pct | 54.96 | 64.22 | **59.59** |
| forward_recovery_speed_mps_0_5s | 6.81 | 6.94 | **6.87** |
| forward_sprint_share_0_5s | 63.87 | 65.63 | **64.75** |
| forward_sprint_share_0_5s_7mps | 55.70 | 57.18 | **56.44** |
| forwards_staying_high_mean | 1.49 | 1.36 | **1.42** |
| in_shape_at_turnover_pct | 56.17 | 58.42 | **57.30** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.17 | **6.19** |
| mid_sprint_share_0_5s | 56.36 | 54.43 | **55.40** |
| mid_sprint_share_0_5s_7mps | 43.74 | 43.21 | **43.48** |
| outfield_stamina_end_permille | 906.3 | 907.5 | **906.9** |
| pct_outfield_behind_ball_at_3s | 69.86 | 72.39 | **71.13** |
| pct_outfield_behind_ball_at_6s | 75.22 | 78.78 | **77.00** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.60 | 5.88 | **8.74** |
| time_to_shape_s | 0.75 | 1.07 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.55 | 16.37 | **20.46** |
| time_to_shape_static_s | 0.74 | 0.64 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.78 | 17.57 | **16.67** |
| cluster_pct | 4.91 | 4.26 | **4.59** |
| depth_m | 38.61 | 37.84 | **38.22** |
| forward_options_mean | 0.61 | 0.46 | **0.53** |
| nearest_option_dist_m | 12.70 | 13.56 | **13.13** |
| open_options_mean | 3.32 | 3.46 | **3.39** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.47 | 70.38 | **68.93** |
| passes_completed_tracked | 106.3 | 121 | **113.7** |
| release_pass_completed_pct | 28.70 | 35.56 | **32.13** |
| releases_per_10min | 5.65 | 5.00 | **5.33** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0 | 0 | **0** |
| ticks_with_le1_option_pct | 26.52 | 23.30 | **24.91** |
| width_m | 43.38 | 44.30 | **43.84** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.82 | 9.59 | **9.70** |
| accel_gt10_pct | 34.89 | 33.98 | **34.44** |
| accel_mean_mps2 | 9.80 | 9.57 | **9.68** |
| class_time_pct.0 | 6.36 | 6.60 | **6.48** |
| class_time_pct.1 | 2.76 | 2.87 | **2.82** |
| class_time_pct.2 | 71.99 | 67.21 | **69.60** |
| class_time_pct.3 | 18.89 | 23.31 | **21.10** |
| dspeed_max_mps_per_tick | 6.58 | 6.68 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 3.98 | 3.77 | **3.87** |
| heading_change_pct.0_10 | 98.61 | 98.68 | **98.64** |
| heading_change_pct.10_45 | 1.38 | 1.32 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.99 | 5.72 | **5.85** |
| lateral_accel_mean_mps2 | 6.44 | 6.18 | **6.31** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 88.62 | 87.49 | **88.05** |
| side_flips_by_class.0_share_pct | 37.13 | 39.96 | **38.55** |
| side_flips_by_class.1_per_player_min | 30.60 | 32.65 | **31.62** |
| side_flips_by_class.1_share_pct | 5.59 | 6.55 | **6.07** |
| side_flips_by_class.2_per_player_min | 9.87 | 9.26 | **9.56** |
| side_flips_by_class.2_share_pct | 47.09 | 43.45 | **45.27** |
| side_flips_by_class.3_per_player_min | 8.16 | 6.55 | **7.36** |
| side_flips_by_class.3_share_pct | 10.19 | 10.03 | **10.11** |
| side_flips_cause.desired_per_player_min | 6.06 | 5.57 | **5.81** |
| side_flips_cause.filter_per_player_min | 7.64 | 7.43 | **7.54** |
| side_flips_cause.limiter_per_player_min | 0.68 | 0.68 | **0.68** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.70 | **0.70** |
| side_flips_per_player_min | 15.07 | 14.38 | **14.72** |
| side_flips_schmitt_per_player_min | 32.95 | 32.59 | **32.77** |
| side_flips_speed_ge3_per_player_min | 17.92 | 17.27 | **17.60** |
| side_flips_speed_lt3_per_player_min | 8.39 | 7.84 | **8.12** |
| speed_oscillation_pct | 3.64 | 3.96 | **3.80** |
| turn_rate_mean_deg_per_s | 83.27 | 79.91 | **81.59** |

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
| correction_vel_corrected_p50_mps | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p99_mps | 11.86 | 12.38 | **12.12** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.62 | 13.38 | **13.00** |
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
| depth.mean_cm | 14.33 | 14.33 | **14.33** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.94 | 37.16 | **36.55** |
| dual_chaser_pct_of_loose | 14.61 | 13.14 | **13.87** |
| dual_chaser_ticks_per_min | 346.0 | 309.7 | **327.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.30 | **0.15** |
| mark_steal_per_defender_min | 0.17 | 0.21 | **0.19** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23 | 25 | **24** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 21.33 | 22 | **21.67** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 2.67 | 0.67 | **1.67** |
| jumps_outfield | 56.33 | 50.67 | **53.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.48 | 35.97 | 31-46 |
| width_m | 44.66 | 37.50 | 35-48 |
| stretch_m | 19.05 (outside) | 16.30 (outside) | 7-16 |
| nearest_mate_mean_m | 12.04 | 10.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.25 | 5.85 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `d555df223ceccdfb` | |
| 5 | `514050d630f15e0f` | |
| 6 | `ecc21d6bfca6e6f4` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.53, shots_total = 10.33, ticks_simulated = 37295

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 80.52 | 81.06 | **80.79** |
| possession_pct | 50.54 | 49.46 | **50** |
| shots | 5.67 | 4.67 | **5.17** |
| shots_on_target | 2.67 | 2.33 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 4.67 | **5.17** |
| goals_per_shot | 0.23 | 0.22 | **0.23** |
| mean_distance_m | 12.65 | 14.63 | **13.64** |
| outside_box_pct | 5.56 | 20 | **12.78** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.67 | 4.67 | **5.17** |
| sot_pct | 50.40 | 51.67 | **51.03** |
| xg | 1.01 | 0.60 | **0.81** |
| xg_per_10min | 1.01 | 0.60 | **0.81** |
| xg_per_shot | 0.17 | 0.13 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 181.3 | 167 | **174.2** |
| clearances_per_10min | 4.33 | 4 | **4.17** |
| completion.ground_pct | 93.35 | 87.34 | **90.34** |
| completion.lofted_pct | 31.49 | 34.37 | **32.93** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 93.78 | 92.80 | **93.29** |
| completion_pct | 77.07 | 76.67 | **76.87** |
| forward_share_pct | 59.48 | 60.09 | **59.79** |
| ground_share_pct | 38.65 | 39.93 | **39.29** |
| intercepted_pct | 18.03 | 19.72 | **18.88** |
| lofted_share_pct | 26.23 | 23.76 | **24.99** |
| mean_length_m | 15.85 | 15.76 | **15.80** |
| restart_passes_per_10min | 8 | 7.33 | **7.67** |
| switch_share_pct | 0.20 | 0.41 | **0.30** |
| through_share_pct | 35.12 | 36.31 | **35.71** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 25.67 | **24.67** |
| interceptions_per_10min | 32.67 | 32.67 | **32.67** |
| tackle_attempts_per_10min | 29 | 27.33 | **28.17** |
| tackle_success_pct | 71.52 | 64.85 | **68.19** |
| tackles_won_per_10min | 20.33 | 18 | **19.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.33 | **0.32** |
| closing_down_median_s | 0.01 | 0.02 | **0.01** |
| closing_down_unpressed_pct | 51.72 | 55.64 | **53.68** |
| pressure_share_pct | 28.52 | 27.29 | **27.90** |
| receptions_per_10min | 186.3 | 200 | **193.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.22 | 0 | **1.11** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 13.33 | 13.33 | **13.33** |
| shot_pct_of_high_turnovers | 23.33 | 13.12 | **18.23** |
| shots_within_10s_per_10min | 3.33 | 2 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1.33 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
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
| carrier_episodes_per_10min | 17.67 | 19.67 | **18.67** |
| controlled_player_episodes_per_10min | 114.7 | 115.3 | **115** |
| episodes_per_10min | 156.7 | 156.7 | **156.7** |
| initiated_per_10min | 77.33 | 79.33 | **78.33** |
| off_ball_episodes_per_10min | 119.3 | 119.3 | **119.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 100 | **91.67** |
| catches | 1 | 1.67 | **1.33** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 2 | 1.67 | **1.83** |
| dive.down_max_ticks | 41.67 | 33 | **37.33** |
| dive.down_mean_ticks | 32.17 | 23.50 | **27.83** |
| dive.duration_max_ticks | 58.33 | 50 | **54.17** |
| dive.duration_mean_ticks | 40.50 | 37.50 | **39** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 50 | 16.67 | **33.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 23.33 | 17.67 | **20.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 23.67 | 18 | **20.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 0 | **0.50** |
| dive.live_ball_down_ticks | 24.67 | 18 | **21.33** |
| dive.live_ball_down_ticks_per_10min | 24.67 | 18 | **21.33** |
| dive.per_10min | 2 | 1.67 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 85.83 | 77.17 | **81.50** |
| excursion_mean_s | 0.67 | 1.10 | **0.89** |
| excursions_gt1s_per_10min | 0.67 | 2 | **1.33** |
| gathers | 1 | 2 | **1.50** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.72 | 1.62 | **1.67** |
| hands.hold_mean_s | 1.72 | 1.22 | **1.47** |
| hands.holds | 1 | 2 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 4.91 | 3.24 | **4.07** |
| line_dist_max_m | 7.05 | 7.78 | **7.41** |
| line_dist_mean_m | 4.55 | 4.62 | **4.58** |
| parries | 0.33 | 0 | **0.17** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.38 | 0.70 | **0.54** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 3.67 | **3** |
| rush_per_10min | 2.33 | 3.67 | **3** |
| saves | 1.33 | 1.67 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.76 | 19.65 | **18.21** |
| attacking.anchor_dist_m.forward | 24.16 | 22.06 | **23.11** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.22 | 17.32 | **16.77** |
| attacking.anchor_dist_shape_m.defender | 13.92 | 15.35 | **14.63** |
| attacking.anchor_dist_shape_m.forward | 19.25 | 18.13 | **18.69** |
| attacking.anchor_dist_shape_m.midfielder | 10.86 | 11.92 | **11.39** |
| attacking.bbox_area_m2 | 1794.0 | 1775.6 | **1784.8** |
| attacking.bbox_depth_m | 40.05 | 38.84 | **39.44** |
| attacking.bbox_width_m | 43.74 | 44.42 | **44.08** |
| attacking.length_m | 40.05 | 38.84 | **39.44** |
| attacking.nearest_mate_mean_m | 11.82 | 11.64 | **11.73** |
| attacking.nearest_mate_p10_m | 5.62 | 5.67 | **5.65** |
| attacking.pct_of_open_play | 51.67 | 48.33 | **50** |
| attacking.stretch_m | 18.72 | 18.66 | **18.69** |
| attacking.width_m | 43.74 | 44.42 | **44.08** |
| defending.anchor_dist_m.defender | 15.74 | 18.18 | **16.96** |
| defending.anchor_dist_m.forward | 26.96 | 23.72 | **25.34** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.35 | 16.96 | **16.66** |
| defending.anchor_dist_shape_m.defender | 15.08 | 16.01 | **15.55** |
| defending.anchor_dist_shape_m.forward | 20.34 | 18.55 | **19.44** |
| defending.anchor_dist_shape_m.midfielder | 10.73 | 11.30 | **11.02** |
| defending.bbox_area_m2 | 1433.1 | 1384.3 | **1408.7** |
| defending.bbox_depth_m | 36.53 | 35.09 | **35.81** |
| defending.bbox_width_m | 37.89 | 37.76 | **37.82** |
| defending.length_m | 36.53 | 35.09 | **35.81** |
| defending.line_x_std_m | 5.39 | 5.21 | **5.30** |
| defending.line_x_variance_m2 | 49.31 | 49.28 | **49.29** |
| defending.nearest_mate_mean_m | 10.54 | 10.35 | **10.44** |
| defending.nearest_mate_p10_m | 5.59 | 5.47 | **5.53** |
| defending.pct_of_open_play | 48.33 | 51.67 | **50** |
| defending.pct_outfield_behind_ball | 69.47 | 71.96 | **70.72** |
| defending.stretch_m | 16.47 | 16.11 | **16.29** |
| defending.swarm2_pct | 2.19 | 2.06 | **2.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.89 | 37.76 | **37.82** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34 | 34 | **34** |
| counterpress_pct | 57.55 | 61.85 | **59.70** |
| forward_recovery_speed_mps_0_5s | 6.83 | 6.81 | **6.82** |
| forward_sprint_share_0_5s | 63.78 | 63.83 | **63.80** |
| forward_sprint_share_0_5s_7mps | 54.51 | 54.86 | **54.69** |
| forwards_staying_high_mean | 1.64 | 1.38 | **1.51** |
| in_shape_at_turnover_pct | 62.50 | 58.62 | **60.56** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.20 | **6.18** |
| mid_sprint_share_0_5s | 55.02 | 55.71 | **55.36** |
| mid_sprint_share_0_5s_7mps | 42.62 | 43.86 | **43.24** |
| outfield_stamina_end_permille | 877.0 | 877.7 | **877.4** |
| pct_outfield_behind_ball_at_3s | 71.01 | 74.87 | **72.94** |
| pct_outfield_behind_ball_at_6s | 73.90 | 81.14 | **77.52** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.47 | 14.81 | **13.64** |
| time_to_shape_s | 0.96 | 0.71 | **0.84** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.29 | 23.21 | **23.25** |
| time_to_shape_static_s | 0.92 | 0.52 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.96 | 16.50 | **16.73** |
| cluster_pct | 6.62 | 6.80 | **6.71** |
| depth_m | 39.17 | 37.96 | **38.56** |
| forward_options_mean | 0.49 | 0.46 | **0.48** |
| nearest_option_dist_m | 13.35 | 13.38 | **13.36** |
| open_options_mean | 3.20 | 3.16 | **3.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.01 | 63.12 | **66.06** |
| passes_completed_tracked | 140.7 | 127 | **133.8** |
| release_pass_completed_pct | 28.89 | 55.56 | **42.22** |
| releases_per_10min | 6 | 5.67 | **5.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0.67 | **1** |
| ticks_with_le1_option_pct | 26.03 | 27.84 | **26.94** |
| width_m | 43.08 | 44.23 | **43.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.58 | 10.37 | **10.48** |
| accel_gt10_pct | 37.79 | 36.73 | **37.26** |
| accel_mean_mps2 | 10.55 | 10.33 | **10.44** |
| class_time_pct.0 | 6.51 | 6.37 | **6.44** |
| class_time_pct.1 | 3.55 | 3.21 | **3.38** |
| class_time_pct.2 | 70.57 | 72.04 | **71.30** |
| class_time_pct.3 | 19.37 | 18.38 | **18.88** |
| dspeed_max_mps_per_tick | 6.55 | 7.03 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 3.86 | 3.79 | **3.83** |
| heading_change_pct.0_10 | 98.57 | 98.68 | **98.62** |
| heading_change_pct.10_45 | 1.42 | 1.32 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.81 | 6.78 | **6.79** |
| lateral_accel_mean_mps2 | 6.42 | 6.26 | **6.34** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 101.6 | 100.3 | **100.9** |
| side_flips_by_class.0_share_pct | 37.32 | 37.71 | **37.52** |
| side_flips_by_class.1_per_player_min | 37.66 | 35.01 | **36.34** |
| side_flips_by_class.1_share_pct | 7.55 | 6.65 | **7.10** |
| side_flips_by_class.2_per_player_min | 11.16 | 10.58 | **10.87** |
| side_flips_by_class.2_share_pct | 44.46 | 45.04 | **44.75** |
| side_flips_by_class.3_per_player_min | 9.75 | 9.78 | **9.76** |
| side_flips_by_class.3_share_pct | 10.66 | 10.60 | **10.63** |
| side_flips_cause.desired_per_player_min | 6.78 | 6.47 | **6.62** |
| side_flips_cause.filter_per_player_min | 9.25 | 8.72 | **8.98** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.87 | **0.85** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.86 | **0.87** |
| side_flips_per_player_min | 17.72 | 16.93 | **17.32** |
| side_flips_schmitt_per_player_min | 37.15 | 36.42 | **36.78** |
| side_flips_speed_ge3_per_player_min | 19.63 | 18.67 | **19.15** |
| side_flips_speed_lt3_per_player_min | 11.11 | 10.87 | **10.99** |
| speed_oscillation_pct | 3.68 | 3.71 | **3.69** |
| turn_rate_mean_deg_per_s | 83.44 | 80.62 | **82.03** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.64 | 12.62 | **12.63** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.43 | 14.52 | **13.98** |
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
| teammate.depth_max_m | 0.00 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0.00 | 0.03 | **0.02** |
| teammate.events_per_min | 0.03 | 0.07 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0.03 | 0.10 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.38 | 7.38 | **7.38** |
| depth.mean_cm | 5.04 | 5.04 | **5.04** |
| depth.onset_closing_speed_mean_mps | 6.29 | 6.29 | **6.29** |
| depth.onset_closing_speed_shallow_mean_mps | 6.29 | 6.29 | **6.29** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.14 | 41.17 | **40.65** |
| dual_chaser_pct_of_loose | 16.74 | 15.60 | **16.17** |
| dual_chaser_ticks_per_min | 396.8 | 369.7 | **383.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.17 | **0.08** |
| mark_steal_per_defender_min | 0.13 | 0.13 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 24.67 | **23.67** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 20 | 21.67 | **20.83** |
| headers_shot | 2 | 2.33 | **2.17** |
| jumps_gk | 1 | 1.67 | **1.33** |
| jumps_outfield | 56.67 | 56.33 | **56.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.44 | 35.81 | 31-46 |
| width_m | 44.08 | 37.82 | 35-48 |
| stretch_m | 18.69 (outside) | 16.29 (outside) | 7-16 |
| nearest_mate_mean_m | 11.73 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.65 | 5.53 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `2347d2aa82f90015` | |
| 5 | `c325a0f85c07cf53` | |
| 6 | `062ae86eaa98a0dc` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.70, shots_total = 9, ticks_simulated = 37230.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.67 | **1.67** |
| goals | 1 | 1 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.72 | 80.23 | **79.97** |
| possession_pct | 49.45 | 50.55 | **50** |
| shots | 5.33 | 3.67 | **4.50** |
| shots_on_target | 2.33 | 2.33 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 3.67 | **4.50** |
| goals_per_shot | 0.20 | 0.39 | **0.30** |
| mean_distance_m | 13.32 | 12.78 | **13.05** |
| outside_box_pct | 15.74 | 16.67 | **16.20** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.33 | 3.67 | **4.50** |
| sot_pct | 47.22 | 66.67 | **56.94** |
| xg | 0.77 | 0.67 | **0.72** |
| xg_per_10min | 0.77 | 0.67 | **0.72** |
| xg_per_shot | 0.16 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156.3 | 175 | **165.7** |
| clearances_per_10min | 4 | 5 | **4.50** |
| completion.ground_pct | 88.40 | 91.43 | **89.91** |
| completion.lofted_pct | 29.17 | 28.94 | **29.05** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 91.69 | 91.86 | **91.78** |
| completion_pct | 74.80 | 75.63 | **75.21** |
| forward_share_pct | 59.85 | 56.99 | **58.42** |
| ground_share_pct | 44.60 | 44.21 | **44.41** |
| intercepted_pct | 20.27 | 20.17 | **20.22** |
| lofted_share_pct | 25.10 | 25.47 | **25.29** |
| mean_length_m | 15.76 | 16.31 | **16.04** |
| restart_passes_per_10min | 7 | 8.33 | **7.67** |
| switch_share_pct | 0.23 | 0.19 | **0.21** |
| through_share_pct | 30.30 | 30.32 | **30.31** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25 | 22 | **23.50** |
| interceptions_per_10min | 35.33 | 31.67 | **33.50** |
| tackle_attempts_per_10min | 23 | 28 | **25.50** |
| tackle_success_pct | 66.32 | 68.60 | **67.46** |
| tackles_won_per_10min | 15.33 | 19.33 | **17.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.31 | **0.30** |
| closing_down_median_s | 0.02 | 0.04 | **0.03** |
| closing_down_unpressed_pct | 57.54 | 50.37 | **53.96** |
| pressure_share_pct | 24.89 | 30.47 | **27.68** |
| receptions_per_10min | 192 | 175.7 | **183.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.19 | 0 | **5.09** |
| goals_within_10s_per_10min | 1 | 0 | **0.50** |
| high_turnovers_won_per_10min | 10 | 12 | **11** |
| shot_pct_of_high_turnovers | 30.09 | 8.90 | **19.49** |
| shots_within_10s_per_10min | 3 | 1.33 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.67 | **1.67** |
| fouls.challenge_per_10min | 0.67 | 1 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1 | 0.67 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.67 | **1.67** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0.33 | **0.17** |
| red_cards_per_10min | 0 | 0.33 | **0.17** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 21 | 16 | **18.50** |
| controlled_player_episodes_per_10min | 117 | 112.3 | **114.7** |
| episodes_per_10min | 162.3 | 162.3 | **162.3** |
| initiated_per_10min | 76 | 86.33 | **81.17** |
| off_ball_episodes_per_10min | 125.3 | 125.3 | **125.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 62.50 | 94.44 | **78.47** |
| catches | 1 | 2.33 | **1.67** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 2.67 | 3.67 | **3.17** |
| dive.down_max_ticks | 44.67 | 29.33 | **37** |
| dive.down_mean_ticks | 25.63 | 16.83 | **21.23** |
| dive.duration_max_ticks | 64.67 | 50.67 | **57.67** |
| dive.duration_mean_ticks | 39.50 | 39.61 | **39.56** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 1 | **0.67** |
| dive.in_goal_scored_pct | 40 | 22.22 | **31.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 33 | 41.67 | **37.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 33.67 | 48 | **40.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 11 | **9.50** |
| dive.live_ball_down_ticks | 41.67 | 59 | **50.33** |
| dive.live_ball_down_ticks_per_10min | 41.67 | 59 | **50.33** |
| dive.per_10min | 2.67 | 3.67 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 82.97 | 78.39 | **80.68** |
| excursion_mean_s | 1.23 | 1.20 | **1.21** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 1 | 2.33 | **1.67** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.72 | 1.99 | **1.85** |
| hands.hold_mean_s | 2.37 | 1.76 | **2.06** |
| hands.holds | 1 | 2.33 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 3.26 | 1.60 | **2.43** |
| line_dist_max_m | 7.79 | 7.80 | **7.80** |
| line_dist_mean_m | 4.57 | 4.60 | **4.59** |
| parries | 1 | 0.33 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.62 | 0.87 | **0.74** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 4.67 | **3.83** |
| rush_per_10min | 3 | 4.67 | **3.83** |
| saves | 2 | 2.67 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.15 | 19.79 | **19.47** |
| attacking.anchor_dist_m.forward | 24.91 | 23.43 | **24.17** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.26** |
| attacking.anchor_dist_m.midfielder | 14.90 | 18.43 | **16.67** |
| attacking.anchor_dist_shape_m.defender | 16.71 | 16.12 | **16.41** |
| attacking.anchor_dist_shape_m.forward | 19.93 | 18.46 | **19.20** |
| attacking.anchor_dist_shape_m.midfielder | 9.58 | 13.10 | **11.34** |
| attacking.bbox_area_m2 | 1737.4 | 1827.4 | **1782.4** |
| attacking.bbox_depth_m | 39.22 | 39.34 | **39.28** |
| attacking.bbox_width_m | 43.24 | 45.04 | **44.14** |
| attacking.length_m | 39.22 | 39.34 | **39.28** |
| attacking.nearest_mate_mean_m | 11.79 | 12.13 | **11.96** |
| attacking.nearest_mate_p10_m | 6.16 | 6.02 | **6.09** |
| attacking.pct_of_open_play | 47.72 | 52.28 | **50** |
| attacking.stretch_m | 18.42 | 18.97 | **18.70** |
| attacking.width_m | 43.24 | 45.04 | **44.14** |
| defending.anchor_dist_m.defender | 17.97 | 18.94 | **18.46** |
| defending.anchor_dist_m.forward | 27.37 | 25.27 | **26.32** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.48 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.43 | 18.03 | **16.73** |
| defending.anchor_dist_shape_m.defender | 17.16 | 17.13 | **17.15** |
| defending.anchor_dist_shape_m.forward | 21.07 | 19.71 | **20.39** |
| defending.anchor_dist_shape_m.midfielder | 9.76 | 12.81 | **11.28** |
| defending.bbox_area_m2 | 1401.2 | 1408.1 | **1404.7** |
| defending.bbox_depth_m | 36.32 | 34.72 | **35.52** |
| defending.bbox_width_m | 37.23 | 38.81 | **38.02** |
| defending.length_m | 36.32 | 34.72 | **35.52** |
| defending.line_x_std_m | 5.00 | 5.34 | **5.17** |
| defending.line_x_variance_m2 | 46.38 | 48.42 | **47.40** |
| defending.nearest_mate_mean_m | 10.52 | 10.46 | **10.49** |
| defending.nearest_mate_p10_m | 5.81 | 5.40 | **5.60** |
| defending.pct_of_open_play | 52.28 | 47.72 | **50** |
| defending.pct_outfield_behind_ball | 74.58 | 69.26 | **71.92** |
| defending.stretch_m | 16.24 | 16.42 | **16.33** |
| defending.swarm2_pct | 2.24 | 3.42 | **2.83** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.23 | 38.81 | **38.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31 | 26 | **28.50** |
| counterpress_pct | 59.30 | 63.20 | **61.25** |
| forward_recovery_speed_mps_0_5s | 6.84 | 6.93 | **6.89** |
| forward_sprint_share_0_5s | 65.15 | 65.45 | **65.30** |
| forward_sprint_share_0_5s_7mps | 56.10 | 56.82 | **56.46** |
| forwards_staying_high_mean | 1.44 | 1.63 | **1.54** |
| in_shape_at_turnover_pct | 69.80 | 58.34 | **64.07** |
| mid_recovery_speed_mps_0_5s | 5.98 | 6.28 | **6.13** |
| mid_sprint_share_0_5s | 51.78 | 57.59 | **54.69** |
| mid_sprint_share_0_5s_7mps | 40.37 | 45.50 | **42.94** |
| outfield_stamina_end_permille | 880.3 | 876.8 | **878.6** |
| pct_outfield_behind_ball_at_3s | 80.31 | 70.66 | **75.49** |
| pct_outfield_behind_ball_at_6s | 79.06 | 72.51 | **75.78** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.12 | 16.77 | **12.45** |
| time_to_shape_s | 0.49 | 0.87 | **0.68** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.43 | 28.68 | **20.05** |
| time_to_shape_static_s | 0.56 | 0.53 | **0.55** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.67 | 15.64 | **15.65** |
| cluster_pct | 5.22 | 5.89 | **5.55** |
| depth_m | 38.97 | 38.88 | **38.93** |
| forward_options_mean | 0.47 | 0.62 | **0.55** |
| nearest_option_dist_m | 13.04 | 13.58 | **13.31** |
| open_options_mean | 3.12 | 3.26 | **3.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.99 | 71.65 | **68.82** |
| passes_completed_tracked | 117 | 133.3 | **125.2** |
| release_pass_completed_pct | 55.56 | 55.56 | **55.56** |
| releases_per_10min | 3.67 | 2.33 | **3** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 0.33 | **0.33** |
| ticks_with_le1_option_pct | 32.24 | 26.05 | **29.15** |
| width_m | 42.31 | 44.75 | **43.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.38 | 10.56 | **10.47** |
| accel_gt10_pct | 36.82 | 37.48 | **37.15** |
| accel_mean_mps2 | 10.34 | 10.52 | **10.43** |
| class_time_pct.0 | 6.43 | 6.73 | **6.58** |
| class_time_pct.1 | 3.12 | 3.46 | **3.29** |
| class_time_pct.2 | 71.42 | 71.06 | **71.24** |
| class_time_pct.3 | 19.04 | 18.76 | **18.90** |
| dspeed_max_mps_per_tick | 6.56 | 6.32 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.82 | **3.82** |
| heading_change_pct.0_10 | 98.62 | 98.58 | **98.60** |
| heading_change_pct.10_45 | 1.37 | 1.41 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.25 | 6.82 | **6.53** |
| lateral_accel_mean_mps2 | 6.32 | 6.36 | **6.34** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 94.43 | 105.0 | **99.73** |
| side_flips_by_class.0_share_pct | 38.52 | 40.39 | **39.46** |
| side_flips_by_class.1_per_player_min | 37.50 | 35.81 | **36.65** |
| side_flips_by_class.1_share_pct | 7.38 | 7.07 | **7.23** |
| side_flips_by_class.2_per_player_min | 9.58 | 10.54 | **10.06** |
| side_flips_by_class.2_share_pct | 43.33 | 42.68 | **43.00** |
| side_flips_by_class.3_per_player_min | 8.98 | 9.31 | **9.15** |
| side_flips_by_class.3_share_pct | 10.77 | 9.86 | **10.31** |
| side_flips_cause.desired_per_player_min | 5.87 | 6.91 | **6.39** |
| side_flips_cause.filter_per_player_min | 8.25 | 8.56 | **8.41** |
| side_flips_cause.limiter_per_player_min | 0.88 | 1.11 | **1.00** |
| side_flips_cause.sampler_per_player_min | 0.79 | 0.95 | **0.87** |
| side_flips_per_player_min | 15.78 | 17.53 | **16.66** |
| side_flips_schmitt_per_player_min | 36.33 | 35.83 | **36.08** |
| side_flips_speed_ge3_per_player_min | 17.43 | 19.29 | **18.36** |
| side_flips_speed_lt3_per_player_min | 10.16 | 11.43 | **10.79** |
| speed_oscillation_pct | 3.59 | 3.71 | **3.65** |
| turn_rate_mean_deg_per_s | 81.92 | 81.73 | **81.82** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.23 | 0.23 | **0.23** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.37 | 0.37 | **0.37** |
| any.ticks_per_min | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.33** |
| correction_vel_corrected_p99_mps | 12.33 | 12.18 | **12.25** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.59 | 13.32 | **12.96** |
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
| teammate.depth_max_m | 0.07 | 0.08 | **0.08** |
| teammate.depth_mean_m | 0.03 | 0.04 | **0.03** |
| teammate.events_per_min | 0.07 | 0.17 | **0.12** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.30 | **0.18** |
| teammate.ticks_per_min | 0.10 | 0.30 | **0.20** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 15.01 | 15.01 | **15.01** |
| depth.mean_cm | 10.12 | 10.12 | **10.12** |
| depth.restart_onset_episodes_per_10min | 2.33 | 2.33 | **2.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt5cm_per_10min | 3 | 3 | **3** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.12 | 41.64 | **40.38** |
| dual_chaser_pct_of_loose | 14.08 | 15.60 | **14.84** |
| dual_chaser_ticks_per_min | 342.6 | 379.5 | **361.0** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.11 | **0.09** |
| engagers3_ticks_per_min | 0.40 | 0.70 | **0.55** |
| mark_steal_per_defender_min | 0.22 | 0.21 | **0.21** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 24.33 | **24.33** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 22.33 | 22.67 | **22.50** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 1.67 | 3.33 | **2.50** |
| jumps_outfield | 58.67 | 58 | **58.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.28 | 35.52 | 31-46 |
| width_m | 44.14 | 38.02 | 35-48 |
| stretch_m | 18.70 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.96 | 10.49 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.09 | 5.60 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `b9ea375c4b6380db` | |
| 5 | `799a147cf5dd61c1` | |
| 6 | `a31cb4dec13d214f` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.35, shots_total = 13.67, ticks_simulated = 37757.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.33 | **1.83** |
| goals | 3 | 0.33 | **1.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 78.58 | 83.97 | **81.28** |
| possession_pct | 49.18 | 50.82 | **50** |
| shots | 11 | 2.67 | **6.83** |
| shots_on_target | 6 | 1.33 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11 | 2.67 | **6.83** |
| goals_per_shot | 0.27 | 0.07 | **0.17** |
| mean_distance_m | 10.67 | 14.12 | **12.40** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 0.67 | 0.67 | **0.67** |
| per_10min | 11 | 2.67 | **6.83** |
| sot_pct | 55.12 | 63.33 | **59.22** |
| xg | 2.73 | 0.78 | **1.76** |
| xg_per_10min | 2.73 | 0.78 | **1.76** |
| xg_per_shot | 0.25 | 0.40 | **0.32** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 169.7 | 132.7 | **151.2** |
| clearances_per_10min | 4.33 | 2.33 | **3.33** |
| completion.ground_pct | 93.06 | 85.67 | **89.36** |
| completion.lofted_pct | 42.68 | 28.55 | **35.61** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 91.55 | 84.74 | **88.15** |
| completion_pct | 78.39 | 76.36 | **77.37** |
| forward_share_pct | 58.94 | 70.87 | **64.90** |
| ground_share_pct | 44.43 | 55.01 | **49.72** |
| intercepted_pct | 15.13 | 21.32 | **18.23** |
| lofted_share_pct | 28.07 | 15.95 | **22.01** |
| mean_length_m | 15.81 | 15.43 | **15.62** |
| restart_passes_per_10min | 8 | 9.33 | **8.67** |
| switch_share_pct | 0.19 | 0.51 | **0.35** |
| through_share_pct | 27.50 | 29.04 | **28.27** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18 | 28.33 | **23.17** |
| interceptions_per_10min | 28 | 25.67 | **26.83** |
| tackle_attempts_per_10min | 25.67 | 8.67 | **17.17** |
| tackle_success_pct | 73.16 | 96.30 | **84.73** |
| tackles_won_per_10min | 18.33 | 8.33 | **13.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.39 | **0.38** |
| closing_down_median_s | 0.07 | 0 | **0.03** |
| closing_down_unpressed_pct | 52.59 | 53.11 | **52.85** |
| pressure_share_pct | 29.04 | 29.62 | **29.33** |
| receptions_per_10min | 148 | 182.3 | **165.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.29 | 0 | **7.65** |
| goals_within_10s_per_10min | 2 | 0 | **1** |
| high_turnovers_won_per_10min | 12.67 | 7 | **9.83** |
| shot_pct_of_high_turnovers | 28.20 | 10.23 | **19.21** |
| shots_within_10s_per_10min | 4.67 | 1 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 0.67 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.33 | **1.83** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.33 | **1.83** |
| fouls_per_yellow | NaN | 2.33 | **2.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 0.67 | **0.67** |
| penalties_conceded | 0.67 | 0.67 | **0.67** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 1 | **0.50** |
| yellow_cards_per_10min | 0 | 1 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17 | 14.67 | **15.83** |
| controlled_player_episodes_per_10min | 106.3 | 106 | **106.2** |
| episodes_per_10min | 144.3 | 144.3 | **144.3** |
| initiated_per_10min | 77.33 | 67 | **72.17** |
| off_ball_episodes_per_10min | 112.7 | 112.7 | **112.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 25 | **37.50** |
| catches | 0.33 | 1 | **0.67** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 1.33 | 5.67 | **3.50** |
| dive.down_max_ticks | 30 | 51 | **40.50** |
| dive.down_mean_ticks | 27 | 26.24 | **26.62** |
| dive.duration_max_ticks | 40.67 | 77 | **58.83** |
| dive.duration_mean_ticks | 37.17 | 39.33 | **38.25** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 9.52 | **4.76** |
| dive.live_ball_down.airborne_ticks_per_10min | 18 | 60.67 | **39.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 18.33 | 67.33 | **42.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 4 | **2.50** |
| dive.live_ball_down_ticks | 19.33 | 71.33 | **45.33** |
| dive.live_ball_down_ticks_per_10min | 19.33 | 71.33 | **45.33** |
| dive.per_10min | 1.33 | 5.67 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.83 | 73.75 | **70.79** |
| excursion_mean_s | 0.79 | 1.50 | **1.14** |
| excursions_gt1s_per_10min | 0.33 | 1.33 | **0.83** |
| gathers | 0.67 | 2 | **1.33** |
| goals_conceded | 0.33 | 3 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.08 | 1.51 | **1.29** |
| hands.hold_mean_s | 1.62 | 1.86 | **1.74** |
| hands.holds | 0.67 | 1.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 1.24 | 3.19 | **2.21** |
| line_dist_max_m | 7.08 | 7.88 | **7.48** |
| line_dist_mean_m | 4.64 | 4.46 | **4.55** |
| parries | 0.33 | 3 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.31 | 0.75 | **0.53** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 2 | 3.67 | **2.83** |
| rush_per_10min | 2 | 3.67 | **2.83** |
| saves | 0.67 | 4 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.64 | 18.65 | **19.14** |
| attacking.anchor_dist_m.forward | 20.29 | 24.65 | **22.47** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.34 | 16.93 | **16.63** |
| attacking.anchor_dist_shape_m.defender | 14.71 | 16.56 | **15.63** |
| attacking.anchor_dist_shape_m.forward | 15.68 | 18.64 | **17.16** |
| attacking.anchor_dist_shape_m.midfielder | 10.47 | 10.59 | **10.53** |
| attacking.bbox_area_m2 | 1919.4 | 1762.0 | **1840.7** |
| attacking.bbox_depth_m | 42.61 | 38.68 | **40.64** |
| attacking.bbox_width_m | 44.12 | 43.65 | **43.89** |
| attacking.length_m | 42.61 | 38.68 | **40.64** |
| attacking.nearest_mate_mean_m | 12.36 | 11.49 | **11.92** |
| attacking.nearest_mate_p10_m | 6.28 | 5.50 | **5.89** |
| attacking.pct_of_open_play | 49.96 | 50.04 | **50** |
| attacking.stretch_m | 19.53 | 18.33 | **18.93** |
| attacking.width_m | 44.12 | 43.65 | **43.89** |
| defending.anchor_dist_m.defender | 18.84 | 17.57 | **18.21** |
| defending.anchor_dist_m.forward | 23.79 | 26.78 | **25.29** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.50 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.06 | 17.39 | **16.72** |
| defending.anchor_dist_shape_m.defender | 16.25 | 16.82 | **16.53** |
| defending.anchor_dist_shape_m.forward | 17.73 | 19.42 | **18.57** |
| defending.anchor_dist_shape_m.midfielder | 10.02 | 9.98 | **10.00** |
| defending.bbox_area_m2 | 1598.3 | 1311.6 | **1455.0** |
| defending.bbox_depth_m | 39.15 | 34.12 | **36.63** |
| defending.bbox_width_m | 39.10 | 36.92 | **38.01** |
| defending.length_m | 39.15 | 34.12 | **36.63** |
| defending.line_x_std_m | 5.98 | 4.82 | **5.40** |
| defending.line_x_variance_m2 | 62.93 | 42.05 | **52.49** |
| defending.nearest_mate_mean_m | 11.28 | 9.95 | **10.61** |
| defending.nearest_mate_p10_m | 5.90 | 5.29 | **5.59** |
| defending.pct_of_open_play | 50.04 | 49.96 | **50** |
| defending.pct_outfield_behind_ball | 73.78 | 69.71 | **71.75** |
| defending.stretch_m | 17.52 | 15.68 | **16.60** |
| defending.swarm2_pct | 3.28 | 0.06 | **1.67** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.10 | 36.92 | **38.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 16.33 | 31.33 | **23.83** |
| counterpress_pct | 66.01 | 39.90 | **52.96** |
| forward_recovery_speed_mps_0_5s | 6.76 | 6.87 | **6.81** |
| forward_sprint_share_0_5s | 63.09 | 64.77 | **63.93** |
| forward_sprint_share_0_5s_7mps | 55.01 | 54.88 | **54.94** |
| forwards_staying_high_mean | 1.53 | 1.46 | **1.49** |
| in_shape_at_turnover_pct | 55.02 | 50.13 | **52.58** |
| mid_recovery_speed_mps_0_5s | 6.04 | 6.19 | **6.11** |
| mid_sprint_share_0_5s | 53.49 | 55.81 | **54.65** |
| mid_sprint_share_0_5s_7mps | 41.72 | 43.72 | **42.72** |
| outfield_stamina_end_permille | 908.3 | 902.5 | **905.4** |
| pct_outfield_behind_ball_at_3s | 73.56 | 73.03 | **73.29** |
| pct_outfield_behind_ball_at_6s | 75.50 | 74.55 | **75.03** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.88 | 10.46 | **10.67** |
| time_to_shape_s | 0.80 | 1.01 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.44 | 17.71 | **22.08** |
| time_to_shape_static_s | 0.65 | 0.68 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.28 | 17.76 | **17.52** |
| cluster_pct | 3.79 | 5.64 | **4.72** |
| depth_m | 41.22 | 38.54 | **39.88** |
| forward_options_mean | 0.52 | 0.62 | **0.57** |
| nearest_option_dist_m | 13.48 | 12.52 | **13.00** |
| open_options_mean | 3.10 | 3.37 | **3.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.43 | 71.65 | **70.04** |
| passes_completed_tracked | 134 | 101.7 | **117.8** |
| release_pass_completed_pct | 41.67 | 11.11 | **26.39** |
| releases_per_10min | 3.33 | 2 | **2.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1.67 | 0.67 | **1.17** |
| ticks_with_le1_option_pct | 28.58 | 26.81 | **27.69** |
| width_m | 43.43 | 44.56 | **43.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.21 | 10.05 | **10.13** |
| accel_gt10_pct | 36.07 | 35.29 | **35.68** |
| accel_mean_mps2 | 10.19 | 10.03 | **10.11** |
| class_time_pct.0 | 5.95 | 6.08 | **6.02** |
| class_time_pct.1 | 3.58 | 3.14 | **3.36** |
| class_time_pct.2 | 67.75 | 71.33 | **69.54** |
| class_time_pct.3 | 22.72 | 19.44 | **21.08** |
| dspeed_max_mps_per_tick | 6.69 | 6.54 | **6.62** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.72 | **3.79** |
| heading_change_pct.0_10 | 98.53 | 98.70 | **98.61** |
| heading_change_pct.10_45 | 1.46 | 1.30 | **1.38** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.08 | 5.72 | **5.90** |
| lateral_accel_mean_mps2 | 6.12 | 5.98 | **6.05** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.3 | 91.60 | **95.96** |
| side_flips_by_class.0_share_pct | 38.77 | 37.14 | **37.96** |
| side_flips_by_class.1_per_player_min | 27.59 | 32.41 | **30.00** |
| side_flips_by_class.1_share_pct | 6.34 | 6.77 | **6.56** |
| side_flips_by_class.2_per_player_min | 9.73 | 9.47 | **9.60** |
| side_flips_by_class.2_share_pct | 42.83 | 44.75 | **43.79** |
| side_flips_by_class.3_per_player_min | 8.13 | 8.84 | **8.48** |
| side_flips_by_class.3_share_pct | 12.06 | 11.33 | **11.70** |
| side_flips_cause.desired_per_player_min | 6.03 | 5.64 | **5.83** |
| side_flips_cause.filter_per_player_min | 7.70 | 7.91 | **7.81** |
| side_flips_cause.limiter_per_player_min | 0.77 | 0.82 | **0.80** |
| side_flips_cause.sampler_per_player_min | 0.88 | 0.68 | **0.78** |
| side_flips_per_player_min | 15.38 | 15.06 | **15.22** |
| side_flips_schmitt_per_player_min | 33.79 | 33.58 | **33.69** |
| side_flips_speed_ge3_per_player_min | 18.07 | 16.98 | **17.53** |
| side_flips_speed_lt3_per_player_min | 8.31 | 9.35 | **8.83** |
| speed_oscillation_pct | 3.53 | 3.64 | **3.59** |
| turn_rate_mean_deg_per_s | 83.00 | 79.95 | **81.48** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.31 | **0.32** |
| correction_vel_corrected_p99_mps | 11.36 | 12.45 | **11.90** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.73 | 13.46 | **13.09** |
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
| cruise_over72_pct | 36.95 | 37.29 | **37.12** |
| dual_chaser_pct_of_loose | 13.63 | 18.39 | **16.01** |
| dual_chaser_ticks_per_min | 315.5 | 426.5 | **371.0** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.15 | 0.16 | **0.16** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.67 | 20 | **20.33** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 16 | 19.67 | **17.83** |
| headers_shot | 4 | 0.33 | **2.17** |
| jumps_gk | 1.33 | 4 | **2.67** |
| jumps_outfield | 43.67 | 43 | **43.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.64 | 36.63 | 31-46 |
| width_m | 43.89 | 38.01 | 35-48 |
| stretch_m | 18.93 (outside) | 16.60 (outside) | 7-16 |
| nearest_mate_mean_m | 11.92 | 10.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.89 | 5.59 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `48703360e49c1d4f` | |
| 5 | `5dbfc6a92201c8c9` | |
| 6 | `f8cf50ed2adf3b5b` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.15, shots_total = 13.67, ticks_simulated = 37064

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.67 | **1.83** |
| goals | 0.33 | 1.67 | **1** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 83.97 | 78.67 | **81.32** |
| possession_pct | 50.09 | 49.91 | **50** |
| shots | 3 | 10.67 | **6.83** |
| shots_on_target | 2 | 4.67 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3 | 10.67 | **6.83** |
| goals_per_shot | 0.08 | 0.20 | **0.14** |
| mean_distance_m | 11.23 | 12.51 | **11.87** |
| outside_box_pct | 0 | 9.09 | **4.55** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3 | 10.67 | **6.83** |
| sot_pct | 75 | 44.81 | **59.91** |
| xg | 0.72 | 1.92 | **1.32** |
| xg_per_10min | 0.72 | 1.92 | **1.32** |
| xg_per_shot | 0.23 | 0.18 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 141.7 | 167.7 | **154.7** |
| clearances_per_10min | 3.67 | 3 | **3.33** |
| completion.ground_pct | 83.83 | 91.04 | **87.44** |
| completion.lofted_pct | 31.80 | 42.42 | **37.11** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 84.97 | 93.09 | **89.03** |
| completion_pct | 76.89 | 76.89 | **76.89** |
| forward_share_pct | 77.35 | 55.25 | **66.30** |
| ground_share_pct | 66.99 | 46.51 | **56.75** |
| intercepted_pct | 21.17 | 18.09 | **19.63** |
| lofted_share_pct | 13.16 | 30.18 | **21.67** |
| mean_length_m | 15.42 | 15.76 | **15.59** |
| restart_passes_per_10min | 7 | 4 | **5.50** |
| switch_share_pct | 0 | 0.18 | **0.09** |
| through_share_pct | 19.85 | 23.31 | **21.58** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27 | 20 | **23.50** |
| interceptions_per_10min | 30.33 | 29.67 | **30** |
| tackle_attempts_per_10min | 6 | 28.67 | **17.33** |
| tackle_success_pct | 90.74 | 66.83 | **78.78** |
| tackles_won_per_10min | 5.33 | 18.67 | **12** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.35 | **0.33** |
| closing_down_median_s | 0.01 | 0.10 | **0.05** |
| closing_down_unpressed_pct | 55.62 | 55.76 | **55.69** |
| pressure_share_pct | 34.36 | 29.41 | **31.89** |
| receptions_per_10min | 176 | 156 | **166** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 5.56 | **4.44** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 4.67 | 16.67 | **10.67** |
| shot_pct_of_high_turnovers | 13.33 | 35.12 | **24.23** |
| shots_within_10s_per_10min | 1.33 | 7 | **4.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.67 | **1.83** |
| fouls.challenge_per_10min | 0.67 | 1.33 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 1.67 | **1.83** |
| fouls_per_yellow | 2 | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0.33 | **0.50** |
| yellow_cards_per_10min | 0.67 | 0.33 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19 | 13 | **16** |
| controlled_player_episodes_per_10min | 102.7 | 96.67 | **99.67** |
| episodes_per_10min | 135.7 | 135.7 | **135.7** |
| initiated_per_10min | 63.33 | 72.33 | **67.83** |
| off_ball_episodes_per_10min | 103.7 | 103.7 | **103.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 70.83 | 83.33 | **77.08** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 4 | 2 | **3** |
| dive.down_max_ticks | 51 | 40.33 | **45.67** |
| dive.down_mean_ticks | 34.22 | 32.89 | **33.56** |
| dive.duration_max_ticks | 79.33 | 59.67 | **69.50** |
| dive.duration_mean_ticks | 51.11 | 47.11 | **49.11** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 16.67 | 16.67 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 33.67 | 26.67 | **30.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 34.33 | 27.33 | **30.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 2 | **1** |
| dive.live_ball_down_ticks | 34.33 | 29.33 | **31.83** |
| dive.live_ball_down_ticks_per_10min | 34.33 | 29.33 | **31.83** |
| dive.per_10min | 4 | 2 | **3** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 96.61 | 95.56 | **96.08** |
| excursion_mean_s | 1.08 | 0.70 | **0.89** |
| excursions_gt1s_per_10min | 2.67 | 0.33 | **1.50** |
| gathers | 3.33 | 1.67 | **2.50** |
| goals_conceded | 1.67 | 0.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.33 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.79 | 2.13 | **1.96** |
| hands.hold_mean_s | 1.23 | 1.64 | **1.44** |
| hands.holds | 2.67 | 1.67 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.31 | 1.02 | **1.67** |
| line_dist_max_m | 8.54 | 7.68 | **8.11** |
| line_dist_mean_m | 4.34 | 4.67 | **4.51** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.45 | 0.32 | **0.89** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8 | 2.67 | **5.33** |
| rush_per_10min | 8 | 2.67 | **5.33** |
| saves | 4 | 2.33 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.01 | 21.63 | **18.82** |
| attacking.anchor_dist_m.forward | 26.87 | 19.93 | **23.40** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 18.19 | 17.15 | **17.67** |
| attacking.anchor_dist_shape_m.defender | 15.52 | 13.66 | **14.59** |
| attacking.anchor_dist_shape_m.forward | 18.78 | 16.20 | **17.49** |
| attacking.anchor_dist_shape_m.midfielder | 11.57 | 10.95 | **11.26** |
| attacking.bbox_area_m2 | 1736.3 | 1972.5 | **1854.4** |
| attacking.bbox_depth_m | 39.57 | 42.01 | **40.79** |
| attacking.bbox_width_m | 42.47 | 45.85 | **44.16** |
| attacking.length_m | 39.57 | 42.01 | **40.79** |
| attacking.nearest_mate_mean_m | 11.44 | 12.51 | **11.97** |
| attacking.nearest_mate_p10_m | 5.46 | 6.52 | **5.99** |
| attacking.pct_of_open_play | 50.36 | 49.64 | **50** |
| attacking.stretch_m | 18.24 | 19.60 | **18.92** |
| attacking.width_m | 42.47 | 45.85 | **44.16** |
| defending.anchor_dist_m.defender | 14.99 | 20.70 | **17.85** |
| defending.anchor_dist_m.forward | 30.04 | 21.57 | **25.81** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.46 | **2.51** |
| defending.anchor_dist_m.midfielder | 19.05 | 16.39 | **17.72** |
| defending.anchor_dist_shape_m.defender | 15.95 | 14.91 | **15.43** |
| defending.anchor_dist_shape_m.forward | 20.06 | 17.20 | **18.63** |
| defending.anchor_dist_shape_m.midfielder | 11.03 | 10.64 | **10.84** |
| defending.bbox_area_m2 | 1290.0 | 1549.5 | **1419.7** |
| defending.bbox_depth_m | 34.15 | 37.72 | **35.93** |
| defending.bbox_width_m | 36.47 | 39.08 | **37.77** |
| defending.length_m | 34.15 | 37.72 | **35.93** |
| defending.line_x_std_m | 4.50 | 5.68 | **5.09** |
| defending.line_x_variance_m2 | 38.99 | 57.87 | **48.43** |
| defending.nearest_mate_mean_m | 9.85 | 11.05 | **10.45** |
| defending.nearest_mate_p10_m | 5.41 | 5.85 | **5.63** |
| defending.pct_of_open_play | 49.64 | 50.36 | **50** |
| defending.pct_outfield_behind_ball | 69.14 | 76.75 | **72.95** |
| defending.stretch_m | 15.57 | 17.26 | **16.41** |
| defending.swarm2_pct | 0.08 | 3.26 | **1.67** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.47 | 39.08 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 36.33 | 18 | **27.17** |
| counterpress_pct | 38.62 | 62.08 | **50.35** |
| forward_recovery_speed_mps_0_5s | 6.57 | 7.04 | **6.81** |
| forward_sprint_share_0_5s | 59.71 | 67.73 | **63.72** |
| forward_sprint_share_0_5s_7mps | 50.22 | 60.18 | **55.20** |
| forwards_staying_high_mean | 1.74 | 0.53 | **1.14** |
| in_shape_at_turnover_pct | 53.31 | 66.52 | **59.92** |
| mid_recovery_speed_mps_0_5s | 6.05 | 5.86 | **5.96** |
| mid_sprint_share_0_5s | 53.26 | 49.49 | **51.38** |
| mid_sprint_share_0_5s_7mps | 40.05 | 40.07 | **40.06** |
| outfield_stamina_end_permille | 910.9 | 905.2 | **908.0** |
| pct_outfield_behind_ball_at_3s | 75.09 | 80.35 | **77.72** |
| pct_outfield_behind_ball_at_6s | 69.78 | 92.48 | **81.13** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.19 | 14.13 | **10.66** |
| time_to_shape_s | 0.92 | 0.85 | **0.88** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.69 | 23.56 | **22.63** |
| time_to_shape_static_s | 0.89 | 0.55 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.77 | 16.81 | **16.79** |
| cluster_pct | 5.85 | 5.43 | **5.64** |
| depth_m | 40.24 | 40.39 | **40.32** |
| forward_options_mean | 0.84 | 0.46 | **0.65** |
| nearest_option_dist_m | 12.16 | 13.55 | **12.86** |
| open_options_mean | 3.44 | 3.02 | **3.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.39 | 69.07 | **69.73** |
| passes_completed_tracked | 107.7 | 126.7 | **117.2** |
| release_pass_completed_pct | 100 | 38.89 | **69.44** |
| releases_per_10min | 0.67 | 2.33 | **1.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 1.67 | **0.83** |
| ticks_with_le1_option_pct | 26.05 | 31.29 | **28.67** |
| width_m | 43.14 | 44.36 | **43.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.38 | 10.08 | **10.23** |
| accel_gt10_pct | 36.63 | 35.28 | **35.95** |
| accel_mean_mps2 | 10.35 | 10.06 | **10.20** |
| class_time_pct.0 | 6.28 | 5.92 | **6.10** |
| class_time_pct.1 | 3.02 | 3.47 | **3.24** |
| class_time_pct.2 | 70.58 | 67.54 | **69.06** |
| class_time_pct.3 | 20.12 | 23.07 | **21.60** |
| dspeed_max_mps_per_tick | 6.41 | 6.91 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 3.90 | 3.81 | **3.85** |
| heading_change_pct.0_10 | 98.58 | 98.59 | **98.59** |
| heading_change_pct.10_45 | 1.41 | 1.40 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.70 | 5.88 | **5.79** |
| lateral_accel_mean_mps2 | 6.21 | 6.14 | **6.18** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 85.26 | 101.4 | **93.34** |
| side_flips_by_class.0_share_pct | 35.46 | 38.95 | **37.20** |
| side_flips_by_class.1_per_player_min | 34.14 | 29.27 | **31.70** |
| side_flips_by_class.1_share_pct | 6.82 | 6.66 | **6.74** |
| side_flips_by_class.2_per_player_min | 9.72 | 9.89 | **9.81** |
| side_flips_by_class.2_share_pct | 45.41 | 43.36 | **44.38** |
| side_flips_by_class.3_per_player_min | 9.24 | 7.35 | **8.29** |
| side_flips_by_class.3_share_pct | 12.31 | 11.03 | **11.67** |
| side_flips_cause.desired_per_player_min | 5.62 | 5.88 | **5.75** |
| side_flips_cause.filter_per_player_min | 7.97 | 7.82 | **7.90** |
| side_flips_cause.limiter_per_player_min | 0.76 | 0.89 | **0.83** |
| side_flips_cause.sampler_per_player_min | 0.75 | 0.82 | **0.79** |
| side_flips_per_player_min | 15.11 | 15.41 | **15.26** |
| side_flips_schmitt_per_player_min | 34.76 | 34.47 | **34.62** |
| side_flips_speed_ge3_per_player_min | 17.33 | 18.28 | **17.80** |
| side_flips_speed_lt3_per_player_min | 8.85 | 8.02 | **8.44** |
| speed_oscillation_pct | 3.62 | 3.55 | **3.58** |
| turn_rate_mean_deg_per_s | 84.38 | 83.14 | **83.76** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 11.89 | 10.11 | **11.00** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.92 | 12.56 | **12.74** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.22 | 0.22 | **0.22** |
| depth.mean_cm | 0.66 | 0.66 | **0.66** |
| depth.onset_closing_speed_mean_mps | 0.92 | 0.92 | **0.92** |
| depth.onset_closing_speed_shallow_mean_mps | 0.92 | 0.92 | **0.92** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.18 | 36.39 | **35.29** |
| dual_chaser_pct_of_loose | 19.24 | 11.84 | **15.54** |
| dual_chaser_ticks_per_min | 453.9 | 278.1 | **366.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0.27 | **0.14** |
| engagers3_ticks_per_min | 0 | 1.73 | **0.87** |
| mark_steal_per_defender_min | 0.17 | 0.05 | **0.11** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14.67 | 26.33 | **20.50** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 12.67 | 22 | **17.33** |
| headers_shot | 1 | 4.33 | **2.67** |
| jumps_gk | 3 | 2 | **2.50** |
| jumps_outfield | 45.33 | 47.67 | **46.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.79 | 35.93 | 31-46 |
| width_m | 44.16 | 37.77 | 35-48 |
| stretch_m | 18.92 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 11.97 | 10.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.99 | 5.63 | none published (in-possession mean near 9-10 m, estimate) |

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

