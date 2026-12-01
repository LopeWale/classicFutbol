# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 3-2-1 | +0.17 (1.17) | +0.67 / -0.33 | 54.58 | 65.46 |
| 11v11 | professional vs semi_pro | 6 | 3-0-3 | +0.33 (2.34) | -1.67 / +2.33 | 53.14 | 43.13 |
| 11v11 | world_class vs professional | 6 | 5-1-0 | +1.50 (1.05) | +1.67 / +1.33 | 75.53 | 78.84 |
| 11v11 | legendary vs world_class | 6 | 3-2-1 | +0.67 (1.37) | +1.00 / +0.33 | 45.01 | 45.63 |
| 11v11 | legendary vs amateur | 6 | 5-1-0 | +1.50 (1.05) | +1.67 / +1.33 | 64.52 | 73.09 |
| 5v5 | semi_pro vs amateur | 6 | 5-1-0 | +2.17 (1.17) | +1.67 / +2.67 | 52.02 | 66.86 |
| 5v5 | professional vs semi_pro | 6 | 4-1-1 | +1.17 (2.64) | +1.00 / +1.33 | 48.39 | 46.02 |
| 5v5 | world_class vs professional | 6 | 6-0-0 | +2.00 (1.10) | +2.33 / +1.67 | 59.59 | 60.79 |
| 5v5 | legendary vs world_class | 6 | 4-1-1 | +0.83 (1.60) | +0.00 / +1.67 | 52.56 | 48.40 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +3.83 (2.04) | +3.00 / +4.67 | 63.41 | 65.43 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 4 | H | 2-2 | 8-7 | 1.89-0.99 | 53.33 | 65.57 |
| 11v11 | semi_pro vs amateur | 5 | H | 1-0 | 8-3 | 1.86-0.24 | 72.73 | 88.39 |
| 11v11 | semi_pro vs amateur | 6 | H | 3-2 | 5-4 | 2.32-0.87 | 55.56 | 72.68 |
| 11v11 | semi_pro vs amateur | 4 | A | 1-1 | 3-4 | 0.90-0.67 | 42.86 | 57.32 |
| 11v11 | semi_pro vs amateur | 5 | A | 1-3 | 12-6 | 2.90-1.64 | 66.67 | 63.85 |
| 11v11 | semi_pro vs amateur | 6 | A | 1-0 | 4-7 | 0.57-0.70 | 36.36 | 44.96 |
| 11v11 | professional vs semi_pro | 4 | H | 0-3 | 5-4 | 1.38-2.18 | 55.56 | 38.86 |
| 11v11 | professional vs semi_pro | 5 | H | 0-1 | 4-6 | 0.35-1.10 | 40 | 23.99 |
| 11v11 | professional vs semi_pro | 6 | H | 0-1 | 4-7 | 0.28-1.82 | 36.36 | 13.41 |
| 11v11 | professional vs semi_pro | 4 | A | 4-1 | 7-8 | 2.23-2.53 | 46.67 | 46.79 |
| 11v11 | professional vs semi_pro | 5 | A | 2-0 | 7-2 | 0.95-0.25 | 77.78 | 79.10 |
| 11v11 | professional vs semi_pro | 6 | A | 2-0 | 10-6 | 2.25-1.72 | 62.50 | 56.65 |
| 11v11 | world_class vs professional | 4 | H | 3-0 | 9-3 | 2.55-0.20 | 75 | 92.62 |
| 11v11 | world_class vs professional | 5 | H | 2-0 | 6-0 | 1.62-0.00 | 100 | 100 |
| 11v11 | world_class vs professional | 6 | H | 1-1 | 6-6 | 1.24-2.02 | 50 | 38.15 |
| 11v11 | world_class vs professional | 4 | A | 2-0 | 9-0 | 1.91-0.00 | 100 | 100 |
| 11v11 | world_class vs professional | 5 | A | 1-0 | 6-3 | 2.22-0.60 | 66.67 | 78.73 |
| 11v11 | world_class vs professional | 6 | A | 2-1 | 8-5 | 1.54-0.88 | 61.54 | 63.56 |
| 11v11 | legendary vs world_class | 4 | H | 1-1 | 4-4 | 1.29-0.60 | 50 | 68.17 |
| 11v11 | legendary vs world_class | 5 | H | 3-0 | 5-6 | 1.12-1.07 | 45.45 | 51.15 |
| 11v11 | legendary vs world_class | 6 | H | 0-0 | 2-5 | 0.08-0.65 | 28.57 | 10.61 |
| 11v11 | legendary vs world_class | 4 | A | 0-1 | 4-3 | 0.30-0.50 | 57.14 | 37.69 |
| 11v11 | legendary vs world_class | 5 | A | 1-0 | 4-2 | 0.82-0.16 | 66.67 | 83.65 |
| 11v11 | legendary vs world_class | 6 | A | 1-0 | 2-7 | 0.45-1.54 | 22.22 | 22.53 |
| 11v11 | legendary vs amateur | 4 | H | 2-0 | 5-5 | 1.55-0.52 | 50 | 74.91 |
| 11v11 | legendary vs amateur | 5 | H | 2-0 | 4-3 | 1.01-0.93 | 57.14 | 52.24 |
| 11v11 | legendary vs amateur | 6 | H | 2-1 | 3-3 | 1.01-0.29 | 50 | 77.63 |
| 11v11 | legendary vs amateur | 4 | A | 0-0 | 9-1 | 1.46-0.09 | 90 | 94.45 |
| 11v11 | legendary vs amateur | 5 | A | 3-0 | 11-4 | 1.72-1.91 | 73.33 | 47.30 |
| 11v11 | legendary vs amateur | 6 | A | 1-0 | 2-1 | 0.85-0.07 | 66.67 | 91.99 |
| 5v5 | semi_pro vs amateur | 4 | H | 1-1 | 12-14 | 3.27-2.17 | 46.15 | 60.16 |
| 5v5 | semi_pro vs amateur | 5 | H | 5-2 | 10-16 | 4.06-2.60 | 38.46 | 61.00 |
| 5v5 | semi_pro vs amateur | 6 | H | 3-1 | 15-8 | 5.13-1.49 | 65.22 | 77.42 |
| 5v5 | semi_pro vs amateur | 4 | A | 2-0 | 9-8 | 2.82-1.39 | 52.94 | 66.94 |
| 5v5 | semi_pro vs amateur | 5 | A | 3-0 | 15-6 | 4.30-1.17 | 71.43 | 78.64 |
| 5v5 | semi_pro vs amateur | 6 | A | 4-1 | 11-18 | 3.48-2.63 | 37.93 | 56.98 |
| 5v5 | professional vs semi_pro | 4 | H | 3-2 | 14-13 | 3.69-2.89 | 51.85 | 56.11 |
| 5v5 | professional vs semi_pro | 5 | H | 4-3 | 13-8 | 4.19-1.83 | 61.90 | 69.60 |
| 5v5 | professional vs semi_pro | 6 | H | 4-3 | 15-16 | 3.51-3.37 | 48.39 | 51.00 |
| 5v5 | professional vs semi_pro | 4 | A | 8-2 | 22-16 | 5.71-4.82 | 57.89 | 54.19 |
| 5v5 | professional vs semi_pro | 5 | A | 2-2 | 6-11 | 1.20-3.17 | 35.29 | 27.39 |
| 5v5 | professional vs semi_pro | 6 | A | 1-3 | 7-13 | 0.99-4.55 | 35 | 17.82 |
| 5v5 | world_class vs professional | 4 | H | 5-3 | 17-13 | 3.61-2.60 | 56.67 | 58.10 |
| 5v5 | world_class vs professional | 5 | H | 4-0 | 19-6 | 4.93-1.17 | 76 | 80.79 |
| 5v5 | world_class vs professional | 6 | H | 4-3 | 10-12 | 2.01-2.88 | 45.45 | 41.08 |
| 5v5 | world_class vs professional | 4 | A | 5-3 | 13-10 | 3.07-2.31 | 56.52 | 57.07 |
| 5v5 | world_class vs professional | 5 | A | 2-1 | 13-7 | 2.92-1.30 | 65 | 69.25 |
| 5v5 | world_class vs professional | 6 | A | 3-1 | 11-8 | 2.24-1.59 | 57.89 | 58.47 |
| 5v5 | legendary vs world_class | 4 | H | 2-0 | 9-4 | 2.17-0.82 | 69.23 | 72.52 |
| 5v5 | legendary vs world_class | 5 | H | 3-3 | 7-15 | 1.77-3.64 | 31.82 | 32.68 |
| 5v5 | legendary vs world_class | 6 | H | 2-4 | 8-6 | 1.58-2.43 | 57.14 | 39.34 |
| 5v5 | legendary vs world_class | 4 | A | 3-1 | 12-11 | 2.18-1.94 | 52.17 | 52.89 |
| 5v5 | legendary vs world_class | 5 | A | 4-2 | 12-8 | 2.80-1.86 | 60 | 60.07 |
| 5v5 | legendary vs world_class | 6 | A | 3-2 | 9-11 | 1.38-2.82 | 45 | 32.89 |
| 5v5 | legendary vs amateur | 4 | H | 5-2 | 12-9 | 3.61-1.35 | 57.14 | 72.73 |
| 5v5 | legendary vs amateur | 5 | H | 5-2 | 16-9 | 3.31-1.87 | 64 | 63.88 |
| 5v5 | legendary vs amateur | 6 | H | 4-1 | 11-10 | 2.85-2.53 | 52.38 | 53.02 |
| 5v5 | legendary vs amateur | 4 | A | 6-3 | 22-10 | 4.75-2.49 | 68.75 | 65.58 |
| 5v5 | legendary vs amateur | 5 | A | 4-1 | 15-7 | 3.29-1.71 | 68.18 | 65.78 |
| 5v5 | legendary vs amateur | 6 | A | 8-0 | 14-6 | 2.94-1.17 | 70 | 71.59 |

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
| 5v5_semi_pro_vs_amateur_10min_3x4 | 12.33 **high** / 12.67 **high** | 38.89 **low** / 44.94 | 1.33 / 0.33 | 0.33 / 0.33 | 0 / 0 | 83.60 / 84.80 |
| 5v5_amateur_vs_semi_pro_10min_3x4 | 10.67 / 11.67 | 17.13 **low** / 47.68 | 1.67 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 85.54 / 84.30 |
| 5v5_professional_vs_semi_pro_10min_3x4 | 14 **high** / 12.33 **high** | 45.75 / 48.72 | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 85.17 / 88.38 |
| 5v5_semi_pro_vs_professional_10min_3x4 | 13.33 **high** / 11.67 | 48.63 / 50.87 **high** | 1 / 1 | 0.33 / 0.67 **high** | 0 / 0 | 86.45 / 82.47 |
| 5v5_world_class_vs_professional_10min_3x4 | 15.33 **high** / 10.33 | 51.89 **high** / 65.17 **high** | 0.33 / 1 | 0 **low** / 0 **low** | 0 / 0 | 86.64 / 84.72 |
| 5v5_professional_vs_world_class_10min_3x4 | 8.33 / 12.33 **high** | 45.36 / 70.40 **high** | 0.33 / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 87.10 / 87.07 |
| 5v5_legendary_vs_world_class_10min_3x4 | 8 / 8.33 | 57.94 **high** / 46.11 | 3 **high** / 1 | 0.33 / 0 **low** | 0 / 0 | 85.48 / 88.59 |
| 5v5_world_class_vs_legendary_10min_3x4 | 10 / 11 | 42.05 / 55.56 **high** | 1.33 / 3.33 **high** | 0.33 / 0.33 | 0 / 0 | 86.34 / 87.14 |
| 5v5_legendary_vs_amateur_10min_3x4 | 13 **high** / 9.33 | 48.48 / 43.33 | 1.33 / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 84.71 / 83.17 |
| 5v5_amateur_vs_legendary_10min_3x4 | 7.67 **low** / 17 **high** | 36.51 **low** / 56.13 **high** | 0.33 / 2 | 0 **low** / 0.33 | 0 / 0 | 86.24 / 88.05 |
| 11v11_semi_pro_vs_amateur_10min_3x4 | 7 / 4.67 | 53.33 / 50.40 | 1.67 / 0.67 | 1 **high** / 0 **low** | 0 / 0 | 77.78 **low** / 79.35 |
| 11v11_amateur_vs_semi_pro_10min_3x4 | 5.67 / 6.33 | 31.75 **low** / 47.22 | 1 / 1 | 0 **low** / 0 **low** | 0 / 0 | 79.93 / 73.91 **low** |
| 11v11_professional_vs_semi_pro_10min_3x4 | 4.33 / 5.67 | 23.33 **low** / 54.76 | 0.67 / 1 | 0.33 / 0.33 | 0 / 0 | 78.91 / 75.32 **low** |
| 11v11_semi_pro_vs_professional_10min_3x4 | 5.33 / 8 **high** | 40.28 **low** / 52.86 | 1.33 / 1 | 0.33 / 0.33 | 0 / 0 | 74.49 **low** / 75.20 **low** |
| 11v11_world_class_vs_professional_10min_3x4 | 7 / 3 **low** | 31.48 **low** / 33.33 **low** | 2 / 1.33 | 0.33 / 0.33 | 0 / 0 | 73.50 **low** / 74.17 **low** |
| 11v11_professional_vs_world_class_10min_3x4 | 2.67 **low** / 7.67 **high** | 43.33 **low** / 61.11 **high** | 1.67 / 1.67 | 0.67 **high** / 0 **low** | 0 / 0 | 75.19 **low** / 74.88 **low** |
| 11v11_legendary_vs_world_class_10min_3x4 | 3.67 **low** / 5 | 45 / 57.78 **high** | 1.33 / 2.67 **high** | 0.33 / 0.67 **high** | 0 / 0 | 79.05 / 78.93 |
| 11v11_world_class_vs_legendary_10min_3x4 | 4 / 3.33 **low** | 46.83 / 50 | 2 / 0.67 | 0.33 / 0.33 | 0 / 0 | 76.51 **low** / 74.75 **low** |
| 11v11_legendary_vs_amateur_10min_3x4 | 4 / 3.67 **low** | 65.56 **high** / 40 **low** | 2.33 **high** / 2 | 1 **high** / 0.67 **high** | 0 / 0 | 76.72 **low** / 80.04 |
| 11v11_amateur_vs_legendary_10min_3x4 | 2 **low** / 7.33 **high** | 25 **low** / 54.04 | 1 / 1.67 | 0.33 / 0 **low** | 0 / 0 | 81.34 / 77.20 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `a32ab948b7f7a796` | |
| 5 | `b723d7139d03192e` | |
| 6 | `091ee2930c7b1e4d` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.03, open_play_pct_of_ticks = 94.50, shots_total = 25, ticks_simulated = 38210.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.33 | **0.83** |
| goals | 3 | 1.33 | **2.17** |
| offsides | 1 | 1.67 | **1.33** |
| passes_completed_pct | 84.04 | 88.23 | **86.13** |
| possession_pct | 51.83 | 48.17 | **50** |
| shots | 12.33 | 12.67 | **12.50** |
| shots_on_target | 5 | 5.67 | **5.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 12.67 | **12.50** |
| goals_per_shot | 0.26 | 0.11 | **0.18** |
| mean_distance_m | 8.21 | 12.32 | **10.27** |
| outside_box_pct | 30.56 | 62.80 | **46.68** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.30 | 12.63 | **12.46** |
| sot_pct | 38.89 | 44.94 | **41.91** |
| xg | 4.15 | 2.09 | **3.12** |
| xg_per_10min | 4.14 | 2.08 | **3.11** |
| xg_per_shot | 0.34 | 0.17 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163.2 | 163.2 | **163.2** |
| clearances_per_10min | 1.99 | 1.00 | **1.49** |
| completion.ground_pct | 88.55 | 86.39 | **87.47** |
| completion.lofted_pct | 40.74 | 16.67 | **28.70** |
| completion.switch_pct | 25 | 50 | **37.50** |
| completion.through_pct | 77.89 | 85.94 | **81.92** |
| completion_pct | 83.60 | 84.80 | **84.20** |
| forward_share_pct | 46.46 | 44.84 | **45.65** |
| ground_share_pct | 66.40 | 81.78 | **74.09** |
| intercepted_pct | 13.41 | 13.54 | **13.48** |
| lofted_share_pct | 3.60 | 1.83 | **2.71** |
| mean_length_m | 12.84 | 11.65 | **12.25** |
| restart_passes_per_10min | 9.30 | 12.30 | **10.80** |
| switch_share_pct | 0.90 | 0.67 | **0.78** |
| through_share_pct | 30.00 | 16.39 | **23.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.96 | 23.27 | **19.61** |
| interceptions_per_10min | 21.28 | 21.27 | **21.28** |
| tackle_attempts_per_10min | 14.62 | 7.65 | **11.13** |
| tackle_success_pct | 50 | 92.80 | **71.40** |
| tackles_won_per_10min | 6.98 | 6.98 | **6.98** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.39 | **0.39** |
| closing_down_median_s | 0.13 | 0.17 | **0.15** |
| closing_down_unpressed_pct | 51.04 | 47.43 | **49.23** |
| pressure_share_pct | 32.43 | 37.27 | **34.85** |
| receptions_per_10min | 181.1 | 179.5 | **180.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.36 | 2.78 | **7.07** |
| goals_within_10s_per_10min | 1.00 | 0.33 | **0.66** |
| high_turnovers_won_per_10min | 9.64 | 9.31 | **9.47** |
| shot_pct_of_high_turnovers | 31.31 | 38.89 | **35.10** |
| shots_within_10s_per_10min | 3.32 | 3.65 | **3.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.33 | **0.83** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.33 | **0.83** |
| fouls_per_yellow | 1 | 1 | **1** |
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
| carrier_episodes_per_10min | 15.29 | 7.64 | **11.47** |
| controlled_player_episodes_per_10min | 62.83 | 65.49 | **64.16** |
| episodes_per_10min | 90.09 | 90.09 | **90.09** |
| initiated_per_10min | 37.90 | 52.19 | **45.04** |
| off_ball_episodes_per_10min | 67.15 | 67.15 | **67.15** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.44 | 4.76 | **12.10** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 1.33 | 1 | **1.17** |
| dive.count | 5.33 | 3 | **4.17** |
| dive.down_max_ticks | 30 | 23 | **26.50** |
| dive.down_mean_ticks | 13.71 | 12.37 | **13.04** |
| dive.duration_max_ticks | 43.67 | 45.67 | **44.67** |
| dive.duration_mean_ticks | 25.80 | 25.90 | **25.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 0 | **3.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 65.10 | 39.25 | **52.18** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 76.06 | 47.55 | **61.81** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.64 | 15.65 | **12.14** |
| dive.live_ball_down_ticks | 85 | 63.33 | **74.17** |
| dive.live_ball_down_ticks_per_10min | 84.70 | 63.20 | **73.95** |
| dive.per_10min | 5.31 | 2.99 | **4.15** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.32 | 53.10 | **51.21** |
| excursion_mean_s | 0.16 | 0.08 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 1.33 | **2** |
| goals_conceded | 1.33 | 3 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.19 | 0.86 | **1.03** |
| hands.hold_mean_s | 0.98 | 1.29 | **1.13** |
| hands.holds | 2 | 0.67 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 2.93 | 1.96 | **2.45** |
| line_dist_max_m | 5.59 | 5.37 | **5.48** |
| line_dist_mean_m | 3.09 | 3.08 | **3.09** |
| parries | 3 | 3 | **3** |
| parry_central_rest_pct | 8.33 | 0 | **4.17** |
| pct_outside_6yd | 0.03 | 0.01 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.66 | 0.33 | **0.50** |
| saves | 5.33 | 3.67 | **4.50** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.37 | 10.17 | **9.77** |
| attacking.anchor_dist_m.forward | 12.19 | 12.89 | **12.54** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.14 | **1.13** |
| attacking.anchor_dist_m.midfielder | 16.21 | 16.99 | **16.60** |
| attacking.anchor_dist_shape_m.defender | 4.94 | 5.40 | **5.17** |
| attacking.anchor_dist_shape_m.forward | 8.74 | 9.43 | **9.08** |
| attacking.anchor_dist_shape_m.midfielder | 9.22 | 10.27 | **9.74** |
| attacking.bbox_area_m2 | 371.0 | 324.3 | **347.7** |
| attacking.bbox_depth_m | 20.81 | 19.76 | **20.28** |
| attacking.bbox_width_m | 18.00 | 16.70 | **17.35** |
| attacking.length_m | 20.81 | 19.76 | **20.28** |
| attacking.nearest_mate_mean_m | 11.46 | 10.64 | **11.05** |
| attacking.nearest_mate_p10_m | 4.77 | 4.11 | **4.44** |
| attacking.pct_of_open_play | 48.88 | 51.12 | **50** |
| attacking.stretch_m | 10.16 | 9.57 | **9.87** |
| attacking.width_m | 18.00 | 16.70 | **17.35** |
| defending.anchor_dist_m.defender | 8.05 | 8.42 | **8.23** |
| defending.anchor_dist_m.forward | 15.46 | 16.40 | **15.93** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.32 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.95 | 15.20 | **14.57** |
| defending.anchor_dist_shape_m.defender | 7.47 | 7.72 | **7.60** |
| defending.anchor_dist_shape_m.forward | 8.54 | 8.97 | **8.75** |
| defending.anchor_dist_shape_m.midfielder | 6.85 | 8.71 | **7.78** |
| defending.bbox_area_m2 | 296.9 | 264.0 | **280.4** |
| defending.bbox_depth_m | 16.50 | 15.40 | **15.95** |
| defending.bbox_width_m | 17.30 | 16.69 | **17.00** |
| defending.length_m | 16.50 | 15.40 | **15.95** |
| defending.line_x_std_m | 4.79 | 4.45 | **4.62** |
| defending.line_x_variance_m2 | 34.64 | 29.41 | **32.03** |
| defending.nearest_mate_mean_m | 10.40 | 9.84 | **10.12** |
| defending.nearest_mate_p10_m | 5.47 | 5.00 | **5.23** |
| defending.pct_of_open_play | 51.12 | 48.88 | **50** |
| defending.pct_outfield_behind_ball | 63.19 | 63.82 | **63.51** |
| defending.stretch_m | 8.70 | 8.25 | **8.47** |
| defending.swarm2_pct | 0.23 | 0.18 | **0.20** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.30 | 16.69 | **17.00** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.26 | 27.59 | **27.92** |
| counterpress_pct | 43.51 | 33.59 | **38.55** |
| forward_recovery_speed_mps_0_5s | 5.93 | 5.83 | **5.88** |
| forward_sprint_share_0_5s | 48.40 | 47.76 | **48.08** |
| forward_sprint_share_0_5s_7mps | 38.09 | 36.26 | **37.18** |
| forwards_staying_high_mean | 0.88 | 0.80 | **0.84** |
| in_shape_at_turnover_pct | 37.03 | 36.34 | **36.69** |
| mid_recovery_speed_mps_0_5s | 6.36 | 5.84 | **6.10** |
| mid_sprint_share_0_5s | 57.19 | 48.47 | **52.83** |
| mid_sprint_share_0_5s_7mps | 47.51 | 38.25 | **42.88** |
| outfield_stamina_end_permille | 991.2 | 986.7 | **989.0** |
| pct_outfield_behind_ball_at_3s | 60.13 | 65.23 | **62.68** |
| pct_outfield_behind_ball_at_6s | 58.63 | 63.58 | **61.10** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.23 | 13.23 | **13.23** |
| time_to_shape_s | 1.39 | 1.17 | **1.28** |
| time_to_shape_static_capped_pct | 0 | 3.10 | **1.55** |
| time_to_shape_static_excluded_pct | 32.43 | 30.11 | **31.27** |
| time_to_shape_static_s | 1.28 | 1.47 | **1.37** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.11 | 22.60 | **23.35** |
| cluster_pct | 0.93 | 1.88 | **1.41** |
| depth_m | 21.20 | 19.98 | **20.59** |
| forward_options_mean | 0.21 | 0.16 | **0.18** |
| nearest_option_dist_m | 12.82 | 12.50 | **12.66** |
| open_options_mean | 1.27 | 1.30 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.78 | 64.99 | **64.88** |
| passes_completed_tracked | 135.3 | 138.7 | **137** |
| release_pass_completed_pct | 70.12 | 73.49 | **71.81** |
| releases_per_10min | 20.61 | 9.64 | **15.12** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 2.99 | 1.00 | **1.99** |
| ticks_with_le1_option_pct | 54.86 | 54.66 | **54.76** |
| width_m | 18.11 | 16.75 | **17.43** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.91 | 11.94 | **11.93** |
| accel_gt10_pct | 44.59 | 44.31 | **44.45** |
| accel_mean_mps2 | 11.87 | 11.90 | **11.88** |
| class_time_pct.0 | 12.12 | 11.91 | **12.02** |
| class_time_pct.1 | 7.56 | 7.91 | **7.73** |
| class_time_pct.2 | 60.40 | 60.29 | **60.34** |
| class_time_pct.3 | 19.92 | 19.89 | **19.91** |
| dspeed_max_mps_per_tick | 6.30 | 6.24 | **6.27** |
| heading_change_p95_deg_per_tick_gt3mps | 4.53 | 4.56 | **4.54** |
| heading_change_pct.0_10 | 97.98 | 97.92 | **97.95** |
| heading_change_pct.10_45 | 2.01 | 2.07 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.74 | 10.88 | **11.31** |
| lateral_accel_mean_mps2 | 8.03 | 7.95 | **7.99** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.03 | 88.21 | **93.12** |
| side_flips_by_class.0_share_pct | 42.82 | 39.97 | **41.39** |
| side_flips_by_class.1_per_player_min | 26.06 | 22.98 | **24.52** |
| side_flips_by_class.1_share_pct | 7.00 | 6.87 | **6.93** |
| side_flips_by_class.2_per_player_min | 18.12 | 18.40 | **18.26** |
| side_flips_by_class.2_share_pct | 39.56 | 42.20 | **40.88** |
| side_flips_by_class.3_per_player_min | 14.78 | 14.46 | **14.62** |
| side_flips_by_class.3_share_pct | 10.62 | 10.96 | **10.79** |
| side_flips_cause.desired_per_player_min | 12.39 | 11.32 | **11.85** |
| side_flips_cause.filter_per_player_min | 13.02 | 12.51 | **12.77** |
| side_flips_cause.limiter_per_player_min | 0.94 | 1.24 | **1.09** |
| side_flips_cause.sampler_per_player_min | 1.40 | 1.18 | **1.29** |
| side_flips_per_player_min | 27.75 | 26.26 | **27.00** |
| side_flips_schmitt_per_player_min | 40.76 | 40.35 | **40.55** |
| side_flips_speed_ge3_per_player_min | 37.22 | 34.50 | **35.86** |
| side_flips_speed_lt3_per_player_min | 10.64 | 11.11 | **10.88** |
| speed_oscillation_pct | 4.93 | 5.11 | **5.02** |
| turn_rate_mean_deg_per_s | 107.4 | 107.2 | **107.3** |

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
| correction_vel_corrected_p50_mps | 0.43 | 0.39 | **0.41** |
| correction_vel_corrected_p99_mps | 12.21 | 11.94 | **12.07** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.12 | 13.60 | **13.36** |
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
| cruise_over72_pct | 28.46 | 28.16 | **28.31** |
| dual_chaser_pct_of_loose | 15.33 | 15.98 | **15.66** |
| dual_chaser_ticks_per_min | 290.1 | 302.8 | **296.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.23 | 0.12 | **0.18** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.33 | **4.17** |
| headers_clear | 1.33 | 1.33 | **1.33** |
| headers_pass | 1.33 | 1.67 | **1.50** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 5.33 | 5.33 | **5.33** |
| jumps_outfield | 7 | 8.67 | **7.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.28 | 15.95 | 31-46 |
| width_m | 17.35 | 17.00 | 35-48 |
| stretch_m | 9.87 | 8.47 | 7-16 |
| nearest_mate_mean_m | 11.05 | 10.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.44 | 5.23 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `8dee8fdac5e35e40` | |
| 5 | `3b363747b39193ab` | |
| 6 | `cca3319d7da5272a` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.49, shots_total = 22.33, ticks_simulated = 37722.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0 | **0.83** |
| goals | 0.33 | 3 | **1.67** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 89.22 | 85.74 | **87.48** |
| possession_pct | 48.43 | 51.57 | **50** |
| shots | 10.67 | 11.67 | **11.17** |
| shots_on_target | 2 | 5.33 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 11.67 | **11.17** |
| goals_per_shot | 0.02 | 0.26 | **0.14** |
| mean_distance_m | 12.63 | 9.10 | **10.86** |
| outside_box_pct | 69.44 | 27.54 | **48.49** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.66 | 11.66 | **11.16** |
| sot_pct | 17.13 | 47.68 | **32.40** |
| xg | 1.73 | 3.53 | **2.63** |
| xg_per_10min | 1.73 | 3.53 | **2.63** |
| xg_per_shot | 0.17 | 0.31 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.0 | 167.3 | **158.6** |
| clearances_per_10min | 3.00 | 1.33 | **2.17** |
| completion.ground_pct | 86.53 | 91.53 | **89.03** |
| completion.lofted_pct | 63.33 | 41.55 | **52.44** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 83.31 | 79.48 | **81.40** |
| completion_pct | 85.54 | 84.30 | **84.92** |
| forward_share_pct | 49.95 | 48.27 | **49.11** |
| ground_share_pct | 80.64 | 60.34 | **70.49** |
| intercepted_pct | 13.12 | 11.84 | **12.48** |
| lofted_share_pct | 1.77 | 5.89 | **3.83** |
| mean_length_m | 12.28 | 12.58 | **12.43** |
| restart_passes_per_10min | 10.66 | 8.33 | **9.50** |
| switch_share_pct | 0.67 | 1.67 | **1.17** |
| through_share_pct | 17.59 | 33.77 | **25.68** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.33 | 15.33 | **17.83** |
| interceptions_per_10min | 19.66 | 19.66 | **19.66** |
| tackle_attempts_per_10min | 5.33 | 18.33 | **11.83** |
| tackle_success_pct | 100 | 46.76 | **73.38** |
| tackles_won_per_10min | 5.33 | 8.66 | **7.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.47 | **0.41** |
| closing_down_median_s | 0.09 | 0.15 | **0.12** |
| closing_down_unpressed_pct | 47.45 | 48.51 | **47.98** |
| pressure_share_pct | 38.79 | 31.42 | **35.11** |
| receptions_per_10min | 178.6 | 165.3 | **171.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.33 | **1.67** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 3.00 | 7.33 | **5.16** |
| shot_pct_of_high_turnovers | 55.56 | 31.11 | **43.33** |
| shots_within_10s_per_10min | 1.67 | 2.67 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0 | **0.83** |
| fouls.challenge_per_10min | 1.67 | 0 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0 | **0.83** |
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
| carrier_episodes_per_10min | 11.00 | 14.00 | **12.50** |
| controlled_player_episodes_per_10min | 73.31 | 77.65 | **75.48** |
| episodes_per_10min | 99.64 | 99.64 | **99.64** |
| initiated_per_10min | 50.65 | 48.99 | **49.82** |
| off_ball_episodes_per_10min | 74.65 | 74.65 | **74.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.44 | 30.16 | **34.80** |
| catches | 2 | 1.67 | **1.83** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 6.67 | 5 | **5.83** |
| dive.down_max_ticks | 52.33 | 23.67 | **38** |
| dive.down_mean_ticks | 23.90 | 11.73 | **17.82** |
| dive.duration_max_ticks | 80.67 | 33.67 | **57.17** |
| dive.duration_mean_ticks | 40.67 | 25.89 | **33.28** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 3.33 | 0 | **1.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 88.97 | 46.33 | **67.65** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 106.3 | 55.99 | **81.14** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.99 | 6.33 | **11.16** |
| dive.live_ball_down_ticks | 122.3 | 62.33 | **92.33** |
| dive.live_ball_down_ticks_per_10min | 122.3 | 62.32 | **92.31** |
| dive.per_10min | 6.66 | 5.00 | **5.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 76.77 | 44.60 | **60.68** |
| excursion_mean_s | 0 | 0.11 | **0.05** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 2.33 | **2.83** |
| goals_conceded | 3 | 0.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0 | **0.33** |
| goals_conceded_no_shot_found | 0.67 | 0 | **0.33** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.67 | 1.07 | **1.37** |
| hands.hold_mean_s | 1.24 | 1.34 | **1.29** |
| hands.holds | 2.33 | 2.33 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.91 | 0.97 | **1.44** |
| line_dist_max_m | 5.45 | 5.16 | **5.30** |
| line_dist_mean_m | 3.04 | 3.10 | **3.07** |
| parries | 2.33 | 2 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.02 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0 | 0.67 | **0.33** |
| rush_per_10min | 0 | 0.67 | **0.33** |
| saves | 5 | 4.33 | **4.67** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.67 | 9.99 | **9.83** |
| attacking.anchor_dist_m.forward | 12.60 | 12.45 | **12.52** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.82 | 16.39 | **16.60** |
| attacking.anchor_dist_shape_m.defender | 5.20 | 5.48 | **5.34** |
| attacking.anchor_dist_shape_m.forward | 8.84 | 9.39 | **9.11** |
| attacking.anchor_dist_shape_m.midfielder | 10.96 | 9.76 | **10.36** |
| attacking.bbox_area_m2 | 345.4 | 370.2 | **357.8** |
| attacking.bbox_depth_m | 20.05 | 20.23 | **20.14** |
| attacking.bbox_width_m | 17.36 | 18.23 | **17.80** |
| attacking.length_m | 20.05 | 20.23 | **20.14** |
| attacking.nearest_mate_mean_m | 10.93 | 11.34 | **11.14** |
| attacking.nearest_mate_p10_m | 4.33 | 4.50 | **4.42** |
| attacking.pct_of_open_play | 50.96 | 49.04 | **50** |
| attacking.stretch_m | 9.77 | 10.09 | **9.93** |
| attacking.width_m | 17.36 | 18.23 | **17.80** |
| defending.anchor_dist_m.defender | 8.60 | 8.72 | **8.66** |
| defending.anchor_dist_m.forward | 16.11 | 14.25 | **15.18** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.29 | **1.33** |
| defending.anchor_dist_m.midfielder | 15.86 | 14.68 | **15.27** |
| defending.anchor_dist_shape_m.defender | 7.87 | 7.55 | **7.71** |
| defending.anchor_dist_shape_m.forward | 9.29 | 8.17 | **8.73** |
| defending.anchor_dist_shape_m.midfielder | 9.32 | 8.77 | **9.05** |
| defending.bbox_area_m2 | 254.6 | 296.5 | **275.6** |
| defending.bbox_depth_m | 15.34 | 16.74 | **16.04** |
| defending.bbox_width_m | 16.27 | 17.11 | **16.69** |
| defending.length_m | 15.34 | 16.74 | **16.04** |
| defending.line_x_std_m | 4.42 | 4.54 | **4.48** |
| defending.line_x_variance_m2 | 29.47 | 30.83 | **30.15** |
| defending.nearest_mate_mean_m | 9.61 | 10.43 | **10.02** |
| defending.nearest_mate_p10_m | 4.64 | 5.44 | **5.04** |
| defending.pct_of_open_play | 49.04 | 50.96 | **50** |
| defending.pct_outfield_behind_ball | 58.62 | 65.85 | **62.23** |
| defending.stretch_m | 8.18 | 8.72 | **8.45** |
| defending.swarm2_pct | 0.12 | 0.04 | **0.08** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.27 | 17.11 | **16.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.99 | 22.99 | **24.49** |
| counterpress_pct | 34.55 | 34.20 | **34.38** |
| forward_recovery_speed_mps_0_5s | 5.91 | 6.04 | **5.97** |
| forward_sprint_share_0_5s | 50.03 | 51.97 | **51.00** |
| forward_sprint_share_0_5s_7mps | 39.32 | 39.47 | **39.40** |
| forwards_staying_high_mean | 0.73 | 0.85 | **0.79** |
| in_shape_at_turnover_pct | 24.17 | 31.98 | **28.08** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.29 | **6.23** |
| mid_sprint_share_0_5s | 55.06 | 55.41 | **55.24** |
| mid_sprint_share_0_5s_7mps | 42.60 | 46.33 | **44.47** |
| outfield_stamina_end_permille | 975.9 | 983.7 | **979.8** |
| pct_outfield_behind_ball_at_3s | 57.81 | 62.19 | **60.00** |
| pct_outfield_behind_ball_at_6s | 70.01 | 70.10 | **70.06** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.81 | 8.24 | **8.53** |
| time_to_shape_s | 1.63 | 1.08 | **1.35** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.35 | 16.49 | **20.92** |
| time_to_shape_static_s | 1.71 | 1.34 | **1.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.04 | 23.56 | **22.80** |
| cluster_pct | 1.84 | 1.61 | **1.72** |
| depth_m | 20.30 | 20.20 | **20.25** |
| forward_options_mean | 0.22 | 0.13 | **0.18** |
| nearest_option_dist_m | 12.71 | 12.91 | **12.81** |
| open_options_mean | 1.26 | 1.17 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.23 | 64.58 | **67.40** |
| passes_completed_tracked | 125.7 | 139 | **132.3** |
| release_pass_completed_pct | 63.32 | 57.72 | **60.52** |
| releases_per_10min | 10.00 | 16.66 | **13.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.66 | 9.00 | **7.33** |
| ticks_with_le1_option_pct | 57.20 | 59.81 | **58.50** |
| width_m | 17.38 | 18.40 | **17.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.78 | 11.90 | **11.84** |
| accel_gt10_pct | 43.83 | 44.02 | **43.93** |
| accel_mean_mps2 | 11.73 | 11.87 | **11.80** |
| class_time_pct.0 | 12.26 | 12.09 | **12.17** |
| class_time_pct.1 | 7.66 | 7.58 | **7.62** |
| class_time_pct.2 | 60.83 | 60.49 | **60.66** |
| class_time_pct.3 | 19.25 | 19.84 | **19.55** |
| dspeed_max_mps_per_tick | 6.26 | 6.84 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 4.48 | 4.50 | **4.49** |
| heading_change_pct.0_10 | 98.06 | 98.06 | **98.06** |
| heading_change_pct.10_45 | 1.93 | 1.93 | **1.93** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.42 | 11.47 | **10.94** |
| lateral_accel_mean_mps2 | 7.72 | 8.05 | **7.89** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 85.34 | 101.1 | **93.23** |
| side_flips_by_class.0_share_pct | 40.55 | 44.79 | **42.67** |
| side_flips_by_class.1_per_player_min | 23.65 | 24.00 | **23.82** |
| side_flips_by_class.1_share_pct | 7.02 | 6.65 | **6.83** |
| side_flips_by_class.2_per_player_min | 18.09 | 17.58 | **17.83** |
| side_flips_by_class.2_share_pct | 42.54 | 38.97 | **40.75** |
| side_flips_by_class.3_per_player_min | 13.27 | 13.05 | **13.16** |
| side_flips_by_class.3_share_pct | 9.89 | 9.59 | **9.74** |
| side_flips_cause.desired_per_player_min | 11.46 | 12.26 | **11.86** |
| side_flips_cause.filter_per_player_min | 11.87 | 12.29 | **12.08** |
| side_flips_cause.limiter_per_player_min | 1.19 | 1.36 | **1.27** |
| side_flips_cause.sampler_per_player_min | 1.31 | 1.37 | **1.34** |
| side_flips_per_player_min | 25.83 | 27.28 | **26.56** |
| side_flips_schmitt_per_player_min | 39.62 | 40.80 | **40.21** |
| side_flips_speed_ge3_per_player_min | 33.84 | 36.55 | **35.19** |
| side_flips_speed_lt3_per_player_min | 11.13 | 10.05 | **10.59** |
| speed_oscillation_pct | 4.97 | 4.90 | **4.94** |
| turn_rate_mean_deg_per_s | 103.7 | 105.1 | **104.4** |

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
| correction_vel_corrected_p99_mps | 11.48 | 11.01 | **11.24** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 11.97 | 12.26 | **12.12** |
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
| cruise_over72_pct | 30.13 | 29.32 | **29.73** |
| dual_chaser_pct_of_loose | 16.69 | 14.97 | **15.83** |
| dual_chaser_ticks_per_min | 321.0 | 287.8 | **304.4** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.73 | 0 | **0.37** |
| mark_steal_per_defender_min | 0.18 | 0.11 | **0.14** |
| max_simultaneous_chasers | 4 | 3.33 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 6.33 | **5.17** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 1 | 3.33 | **2.17** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 6.67 | 4 | **5.33** |
| jumps_outfield | 10.33 | 10.33 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.14 | 16.04 | 31-46 |
| width_m | 17.80 | 16.69 | 35-48 |
| stretch_m | 9.93 | 8.45 | 7-16 |
| nearest_mate_mean_m | 11.14 | 10.02 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.42 | 5.04 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `2f511f1e2057a08e` | |
| 5 | `0831d698331d987c` | |
| 6 | `9ce4ad117d6b98b1` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.24, shots_total = 26.33, ticks_simulated = 38660

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 3.67 | 2.67 | **3.17** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 84.94 | 89.40 | **87.17** |
| possession_pct | 47.09 | 52.91 | **50** |
| shots | 14 | 12.33 | **13.17** |
| shots_on_target | 6.33 | 5.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14 | 12.33 | **13.17** |
| goals_per_shot | 0.26 | 0.24 | **0.25** |
| mean_distance_m | 8.92 | 10.32 | **9.62** |
| outside_box_pct | 28.64 | 35.26 | **31.95** |
| penalties | 0 | 0 | **0** |
| per_10min | 13.98 | 12.32 | **13.15** |
| sot_pct | 45.75 | 48.72 | **47.23** |
| xg | 3.80 | 2.70 | **3.25** |
| xg_per_10min | 3.79 | 2.69 | **3.24** |
| xg_per_shot | 0.27 | 0.22 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 179.1 | 189.1 | **184.1** |
| clearances_per_10min | 3.99 | 1.66 | **2.83** |
| completion.ground_pct | 91.84 | 90.74 | **91.29** |
| completion.lofted_pct | 39.44 | 44.44 | **41.94** |
| completion.switch_pct | 24.44 | 22.22 | **23.33** |
| completion.through_pct | 79.32 | 87.95 | **83.63** |
| completion_pct | 85.17 | 88.38 | **86.78** |
| forward_share_pct | 52.02 | 49.49 | **50.76** |
| ground_share_pct | 56.26 | 64.91 | **60.59** |
| intercepted_pct | 12.53 | 10.04 | **11.29** |
| lofted_share_pct | 3.92 | 2.97 | **3.44** |
| mean_length_m | 12.46 | 12.04 | **12.25** |
| restart_passes_per_10min | 8.99 | 11.32 | **10.16** |
| switch_share_pct | 1.89 | 0.88 | **1.38** |
| through_share_pct | 39.82 | 32.12 | **35.97** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.31 | 25.63 | **21.47** |
| interceptions_per_10min | 18.98 | 22.64 | **20.81** |
| tackle_attempts_per_10min | 31.63 | 22.96 | **27.30** |
| tackle_success_pct | 66.45 | 57.94 | **62.20** |
| tackles_won_per_10min | 20.97 | 13.31 | **17.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.39 | **0.34** |
| closing_down_median_s | 0.07 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 44.41 | 45.63 | **45.02** |
| pressure_share_pct | 35.70 | 31.08 | **33.39** |
| receptions_per_10min | 218.7 | 201.4 | **210.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.51 | **3.76** |
| goals_within_10s_per_10min | 0 | 1.00 | **0.50** |
| high_turnovers_won_per_10min | 9.66 | 14.97 | **12.32** |
| shot_pct_of_high_turnovers | 20.92 | 27.83 | **24.38** |
| shots_within_10s_per_10min | 2.00 | 4.00 | **3.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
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
| carrier_episodes_per_10min | 17.64 | 17.32 | **17.48** |
| controlled_player_episodes_per_10min | 71.24 | 66.58 | **68.91** |
| episodes_per_10min | 99.54 | 99.54 | **99.54** |
| initiated_per_10min | 55.26 | 44.28 | **49.77** |
| off_ball_episodes_per_10min | 64.58 | 64.58 | **64.58** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 24.44 | 32.38 | **28.41** |
| catches | 2 | 2 | **2** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 4.67 | 6 | **5.33** |
| dive.down_max_ticks | 35 | 32.33 | **33.67** |
| dive.down_mean_ticks | 18.08 | 16.46 | **17.27** |
| dive.duration_max_ticks | 47.67 | 38.67 | **43.17** |
| dive.duration_mean_ticks | 31.17 | 23.98 | **27.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 16.98 | **14.05** |
| dive.live_ball_down.airborne_ticks_per_10min | 65.62 | 62.92 | **64.27** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 83.28 | 71.24 | **77.26** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.66 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.99 | 14.97 | **11.98** |
| dive.live_ball_down_ticks | 92.33 | 87 | **89.67** |
| dive.live_ball_down_ticks_per_10min | 92.28 | 86.87 | **89.57** |
| dive.per_10min | 4.66 | 5.99 | **5.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.03 | 50.87 | **54.45** |
| excursion_mean_s | 0.20 | 0.09 | **0.14** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 2.67 | **2.67** |
| goals_conceded | 2.67 | 3.67 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 2 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.32 | 1.09 | **1.21** |
| hands.hold_mean_s | 1.66 | 1.32 | **1.49** |
| hands.holds | 2 | 2.33 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.47 | 2.65 | **2.56** |
| line_dist_max_m | 5.71 | 5.38 | **5.54** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 3.67 | 3 | **3.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.01 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 6.67 | 5.33 | **6** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.33 | 9.57 | **8.95** |
| attacking.anchor_dist_m.forward | 12.95 | 12.60 | **12.77** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.05 | 15.47 | **15.76** |
| attacking.anchor_dist_shape_m.defender | 4.68 | 5.16 | **4.92** |
| attacking.anchor_dist_shape_m.forward | 9.38 | 9.39 | **9.39** |
| attacking.anchor_dist_shape_m.midfielder | 10.65 | 9.04 | **9.85** |
| attacking.bbox_area_m2 | 350.2 | 341.7 | **345.9** |
| attacking.bbox_depth_m | 19.94 | 20.01 | **19.98** |
| attacking.bbox_width_m | 17.33 | 16.91 | **17.12** |
| attacking.length_m | 19.94 | 20.01 | **19.98** |
| attacking.nearest_mate_mean_m | 11.02 | 10.83 | **10.92** |
| attacking.nearest_mate_p10_m | 4.38 | 4.30 | **4.34** |
| attacking.pct_of_open_play | 46.94 | 53.06 | **50** |
| attacking.stretch_m | 9.74 | 9.70 | **9.72** |
| attacking.width_m | 17.33 | 16.91 | **17.12** |
| defending.anchor_dist_m.defender | 7.76 | 8.74 | **8.25** |
| defending.anchor_dist_m.forward | 16.19 | 14.69 | **15.44** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.28 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.99 | 14.17 | **14.58** |
| defending.anchor_dist_shape_m.defender | 7.52 | 7.79 | **7.65** |
| defending.anchor_dist_shape_m.forward | 9.16 | 8.98 | **9.07** |
| defending.anchor_dist_shape_m.midfielder | 8.73 | 8.40 | **8.57** |
| defending.bbox_area_m2 | 273.1 | 255.6 | **264.3** |
| defending.bbox_depth_m | 15.85 | 15.62 | **15.73** |
| defending.bbox_width_m | 16.65 | 16.20 | **16.42** |
| defending.length_m | 15.85 | 15.62 | **15.73** |
| defending.line_x_std_m | 4.71 | 4.40 | **4.56** |
| defending.line_x_variance_m2 | 33.16 | 29.00 | **31.08** |
| defending.nearest_mate_mean_m | 9.93 | 9.70 | **9.81** |
| defending.nearest_mate_p10_m | 5.10 | 4.88 | **4.99** |
| defending.pct_of_open_play | 53.06 | 46.94 | **50** |
| defending.pct_outfield_behind_ball | 62.46 | 64.61 | **63.53** |
| defending.stretch_m | 8.38 | 8.24 | **8.31** |
| defending.swarm2_pct | 0.13 | 0.11 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.65 | 16.20 | **16.42** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.62 | 42.28 | **39.95** |
| counterpress_pct | 53.02 | 49.34 | **51.18** |
| forward_recovery_speed_mps_0_5s | 6.09 | 5.94 | **6.02** |
| forward_sprint_share_0_5s | 53.05 | 50.79 | **51.92** |
| forward_sprint_share_0_5s_7mps | 42.40 | 38.44 | **40.42** |
| forwards_staying_high_mean | 0.70 | 0.91 | **0.81** |
| in_shape_at_turnover_pct | 38.87 | 42.65 | **40.76** |
| mid_recovery_speed_mps_0_5s | 6.02 | 5.97 | **5.99** |
| mid_sprint_share_0_5s | 51.83 | 51.10 | **51.46** |
| mid_sprint_share_0_5s_7mps | 40.77 | 40.46 | **40.62** |
| outfield_stamina_end_permille | 960.1 | 976.9 | **968.5** |
| pct_outfield_behind_ball_at_3s | 55.97 | 64.75 | **60.36** |
| pct_outfield_behind_ball_at_6s | 70.85 | 55.81 | **63.33** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.30 | 16.58 | **15.94** |
| time_to_shape_s | 1.35 | 0.90 | **1.12** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.46 | 29.81 | **33.13** |
| time_to_shape_static_s | 0.93 | 0.82 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.25 | 26.25 | **24.75** |
| cluster_pct | 2.25 | 3.33 | **2.79** |
| depth_m | 20.14 | 20.27 | **20.21** |
| forward_options_mean | 0.20 | 0.17 | **0.19** |
| nearest_option_dist_m | 12.90 | 12.72 | **12.81** |
| open_options_mean | 1.36 | 1.22 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.96 | 64.53 | **63.25** |
| passes_completed_tracked | 149.7 | 164.7 | **157.2** |
| release_pass_completed_pct | 58.43 | 75.76 | **67.09** |
| releases_per_10min | 29.96 | 16.65 | **23.31** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.66 | 5.00 | **4.33** |
| ticks_with_le1_option_pct | 50.59 | 58.55 | **54.57** |
| width_m | 17.35 | 17.07 | **17.21** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.35 | 12.26 | **12.30** |
| accel_gt10_pct | 46.36 | 45.22 | **45.79** |
| accel_mean_mps2 | 12.26 | 12.13 | **12.19** |
| class_time_pct.0 | 11.71 | 12.55 | **12.13** |
| class_time_pct.1 | 8.03 | 7.61 | **7.82** |
| class_time_pct.2 | 61.29 | 60.20 | **60.74** |
| class_time_pct.3 | 18.97 | 19.64 | **19.30** |
| dspeed_max_mps_per_tick | 7.16 | 6.53 | **6.84** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.55 | **4.55** |
| heading_change_pct.0_10 | 97.94 | 98.07 | **98.00** |
| heading_change_pct.10_45 | 2.05 | 1.92 | **1.98** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 13.24 | 12.82 | **13.03** |
| lateral_accel_mean_mps2 | 8.27 | 8.25 | **8.26** |
| reversals_per_player_min | 0.03 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 105.3 | 105.1 | **105.2** |
| side_flips_by_class.0_share_pct | 40.91 | 43.22 | **42.07** |
| side_flips_by_class.1_per_player_min | 23.38 | 28.21 | **25.79** |
| side_flips_by_class.1_share_pct | 6.24 | 7.04 | **6.64** |
| side_flips_by_class.2_per_player_min | 20.98 | 20.50 | **20.74** |
| side_flips_by_class.2_share_pct | 42.69 | 40.42 | **41.55** |
| side_flips_by_class.3_per_player_min | 16.13 | 14.49 | **15.31** |
| side_flips_by_class.3_share_pct | 10.16 | 9.32 | **9.74** |
| side_flips_cause.desired_per_player_min | 13.96 | 14.38 | **14.17** |
| side_flips_cause.filter_per_player_min | 13.11 | 13.34 | **13.23** |
| side_flips_cause.limiter_per_player_min | 1.31 | 1.15 | **1.23** |
| side_flips_cause.sampler_per_player_min | 1.73 | 1.65 | **1.69** |
| side_flips_per_player_min | 30.11 | 30.52 | **30.32** |
| side_flips_schmitt_per_player_min | 43.38 | 43.39 | **43.38** |
| side_flips_speed_ge3_per_player_min | 38.72 | 40.09 | **39.40** |
| side_flips_speed_lt3_per_player_min | 13.33 | 12.34 | **12.84** |
| speed_oscillation_pct | 4.99 | 5.09 | **5.04** |
| turn_rate_mean_deg_per_s | 109.5 | 106.7 | **108.1** |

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
| correction_vel_corrected_p50_mps | 0.41 | 0.44 | **0.42** |
| correction_vel_corrected_p99_mps | 12.78 | 12.66 | **12.72** |
| correction_vel_corrected_pct | 0.08 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.21 | 13.28 | **13.25** |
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
| depth.mean_cm | 14.19 | 14.19 | **14.19** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.66 | 0.66 | **0.66** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.45 | 29.77 | **30.11** |
| dual_chaser_pct_of_loose | 18.10 | 17.88 | **17.99** |
| dual_chaser_ticks_per_min | 322.3 | 318.3 | **320.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.09 | 0.07 | **0.08** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 3.67 | **3.83** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 1.67 | 1.67 | **1.67** |
| headers_shot | 2 | 0.67 | **1.33** |
| jumps_gk | 5 | 5.33 | **5.17** |
| jumps_outfield | 8.33 | 8.33 | **8.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.98 | 15.73 | 31-46 |
| width_m | 17.12 | 16.42 | 35-48 |
| stretch_m | 9.72 | 8.31 | 7-16 |
| nearest_mate_mean_m | 10.92 | 9.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.34 | 4.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `1fbd70aeae7e7031` | |
| 5 | `92d6c06f036d86b7` | |
| 6 | `6c70167f09dafc4a` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.02, open_play_pct_of_ticks = 93.53, shots_total = 25, ticks_simulated = 38604.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 2.33 | 3.67 | **3** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 87.74 | 82.62 | **85.18** |
| possession_pct | 51.96 | 48.04 | **50** |
| shots | 13.33 | 11.67 | **12.50** |
| shots_on_target | 6.33 | 5.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.33 | 11.67 | **12.50** |
| goals_per_shot | 0.18 | 0.28 | **0.23** |
| mean_distance_m | 9.02 | 11.01 | **10.02** |
| outside_box_pct | 28.80 | 39.97 | **34.39** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 13.31 | 11.65 | **12.48** |
| sot_pct | 48.63 | 50.87 | **49.75** |
| xg | 4.18 | 2.63 | **3.41** |
| xg_per_10min | 4.17 | 2.63 | **3.40** |
| xg_per_shot | 0.31 | 0.20 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 176.2 | 181.6 | **178.9** |
| clearances_per_10min | 0.66 | 2.00 | **1.33** |
| completion.ground_pct | 89.24 | 89.24 | **89.24** |
| completion.lofted_pct | 28.97 | 40.17 | **34.57** |
| completion.switch_pct | 25 | 53.89 | **39.44** |
| completion.through_pct | 86.02 | 77.21 | **81.62** |
| completion_pct | 86.45 | 82.47 | **84.46** |
| forward_share_pct | 51.23 | 50.64 | **50.93** |
| ground_share_pct | 60.32 | 56.16 | **58.24** |
| intercepted_pct | 11.89 | 15.33 | **13.61** |
| lofted_share_pct | 2.58 | 4.49 | **3.54** |
| mean_length_m | 12.23 | 12.94 | **12.59** |
| restart_passes_per_10min | 9.98 | 9.98 | **9.98** |
| switch_share_pct | 1.07 | 2.21 | **1.64** |
| through_share_pct | 37.09 | 39.35 | **38.22** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.59 | 18.96 | **24.27** |
| interceptions_per_10min | 27.93 | 20.95 | **24.44** |
| tackle_attempts_per_10min | 16.63 | 26.61 | **21.62** |
| tackle_success_pct | 58.18 | 55.49 | **56.84** |
| tackles_won_per_10min | 9.31 | 14.97 | **12.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.33 | **0.37** |
| closing_down_median_s | 0.11 | 0.13 | **0.12** |
| closing_down_unpressed_pct | 48.56 | 46.07 | **47.31** |
| pressure_share_pct | 37.69 | 33.45 | **35.57** |
| receptions_per_10min | 197.2 | 198.9 | **198.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.70 | 15.37 | **12.53** |
| goals_within_10s_per_10min | 0.67 | 2.67 | **1.67** |
| high_turnovers_won_per_10min | 8.97 | 11.98 | **10.48** |
| shot_pct_of_high_turnovers | 41.21 | 27.41 | **34.31** |
| shots_within_10s_per_10min | 3.33 | 5.00 | **4.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 1.00 | 1.00 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.00 | **1.00** |
| fouls_per_yellow | 1 | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.30 | 14.64 | **15.97** |
| controlled_player_episodes_per_10min | 61.52 | 59.86 | **60.69** |
| episodes_per_10min | 89.46 | 89.46 | **89.46** |
| initiated_per_10min | 44.55 | 44.91 | **44.73** |
| off_ball_episodes_per_10min | 57.53 | 57.53 | **57.53** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 31.11 | 31.39 | **31.25** |
| catches | 1.33 | 2 | **1.67** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 5.67 | 4 | **4.83** |
| dive.down_max_ticks | 36.67 | 32 | **34.33** |
| dive.down_mean_ticks | 16.90 | 17.99 | **17.45** |
| dive.duration_max_ticks | 50.33 | 46 | **48.17** |
| dive.duration_mean_ticks | 28.28 | 29.51 | **28.89** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 10.83 | 0 | **5.42** |
| dive.live_ball_down.airborne_ticks_per_10min | 72.84 | 52.54 | **62.69** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.83 | 64.17 | **74.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 24.28 | 7.31 | **15.79** |
| dive.live_ball_down_ticks | 109.3 | 71.67 | **90.50** |
| dive.live_ball_down_ticks_per_10min | 109.1 | 71.48 | **90.29** |
| dive.per_10min | 5.66 | 3.99 | **4.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.01 | 55.33 | **55.17** |
| excursion_mean_s | 0 | 0.20 | **0.10** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 2 | 2.33 | **2.17** |
| goals_conceded | 3.67 | 2.33 | **3** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 0.67 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.03 | 1.56 | **1.29** |
| hands.hold_mean_s | 1.30 | 1.34 | **1.32** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.35 | 1.54 | **2.44** |
| line_dist_max_m | 5.44 | 6.58 | **6.01** |
| line_dist_mean_m | 3.10 | 3.09 | **3.10** |
| parries | 2 | 3.67 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.10 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 3.33 | 6.33 | **4.83** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.27 | 8.95 | **9.11** |
| attacking.anchor_dist_m.forward | 12.64 | 12.31 | **12.48** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 17.34 | 15.47 | **16.40** |
| attacking.anchor_dist_shape_m.defender | 5.35 | 5.12 | **5.23** |
| attacking.anchor_dist_shape_m.forward | 9.25 | 9.43 | **9.34** |
| attacking.anchor_dist_shape_m.midfielder | 11.57 | 9.37 | **10.47** |
| attacking.bbox_area_m2 | 347.8 | 368.2 | **358.0** |
| attacking.bbox_depth_m | 20.38 | 20.38 | **20.38** |
| attacking.bbox_width_m | 16.89 | 17.91 | **17.40** |
| attacking.length_m | 20.38 | 20.38 | **20.38** |
| attacking.nearest_mate_mean_m | 10.95 | 11.34 | **11.15** |
| attacking.nearest_mate_p10_m | 4.28 | 4.67 | **4.47** |
| attacking.pct_of_open_play | 50.89 | 49.11 | **50** |
| attacking.stretch_m | 9.78 | 10.02 | **9.90** |
| attacking.width_m | 16.89 | 17.91 | **17.40** |
| defending.anchor_dist_m.defender | 8.40 | 8.02 | **8.21** |
| defending.anchor_dist_m.forward | 15.29 | 15.80 | **15.55** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.34 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.51 | 14.65 | **15.08** |
| defending.anchor_dist_shape_m.defender | 7.74 | 7.55 | **7.65** |
| defending.anchor_dist_shape_m.forward | 8.90 | 9.35 | **9.12** |
| defending.anchor_dist_shape_m.midfielder | 9.52 | 8.11 | **8.81** |
| defending.bbox_area_m2 | 259.7 | 283.8 | **271.8** |
| defending.bbox_depth_m | 15.70 | 16.28 | **15.99** |
| defending.bbox_width_m | 16.08 | 16.73 | **16.41** |
| defending.length_m | 15.70 | 16.28 | **15.99** |
| defending.line_x_std_m | 4.46 | 5.10 | **4.78** |
| defending.line_x_variance_m2 | 30.01 | 39.52 | **34.77** |
| defending.nearest_mate_mean_m | 9.68 | 10.01 | **9.84** |
| defending.nearest_mate_p10_m | 4.90 | 4.77 | **4.84** |
| defending.pct_of_open_play | 49.11 | 50.89 | **50** |
| defending.pct_outfield_behind_ball | 61.33 | 59.84 | **60.59** |
| defending.stretch_m | 8.22 | 8.52 | **8.37** |
| defending.swarm2_pct | 0.17 | 0.07 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.08 | 16.73 | **16.41** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.92 | 34.92 | **34.92** |
| counterpress_pct | 45.04 | 48.33 | **46.69** |
| forward_recovery_speed_mps_0_5s | 5.88 | 6.08 | **5.98** |
| forward_sprint_share_0_5s | 49.29 | 52.52 | **50.90** |
| forward_sprint_share_0_5s_7mps | 38.48 | 42.19 | **40.34** |
| forwards_staying_high_mean | 0.83 | 0.81 | **0.82** |
| in_shape_at_turnover_pct | 36.78 | 40.53 | **38.65** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.46 | **6.27** |
| mid_sprint_share_0_5s | 52.97 | 60.37 | **56.67** |
| mid_sprint_share_0_5s_7mps | 41.96 | 49.49 | **45.73** |
| outfield_stamina_end_permille | 989.2 | 985.7 | **987.5** |
| pct_outfield_behind_ball_at_3s | 57.84 | 58.23 | **58.04** |
| pct_outfield_behind_ball_at_6s | 59.59 | 58.70 | **59.14** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.13 | 11.61 | **12.87** |
| time_to_shape_s | 1.05 | 1.30 | **1.17** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.52 | 32.38 | **29.95** |
| time_to_shape_static_s | 1.25 | 1.21 | **1.23** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.38 | 23.56 | **24.47** |
| cluster_pct | 2.03 | 1.18 | **1.60** |
| depth_m | 20.80 | 19.96 | **20.38** |
| forward_options_mean | 0.18 | 0.19 | **0.18** |
| nearest_option_dist_m | 12.72 | 12.91 | **12.82** |
| open_options_mean | 1.22 | 1.17 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.58 | 59.37 | **63.97** |
| passes_completed_tracked | 150.7 | 148.7 | **149.7** |
| release_pass_completed_pct | 77.51 | 59.02 | **68.27** |
| releases_per_10min | 20.95 | 34.26 | **27.60** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 8.31 | 7.64 | **7.98** |
| ticks_with_le1_option_pct | 58.14 | 58.81 | **58.47** |
| width_m | 17.29 | 18.02 | **17.66** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.90 | 12.20 | **12.05** |
| accel_gt10_pct | 44.38 | 45.54 | **44.96** |
| accel_mean_mps2 | 11.81 | 12.16 | **11.98** |
| class_time_pct.0 | 12.55 | 12.29 | **12.42** |
| class_time_pct.1 | 7.78 | 7.43 | **7.61** |
| class_time_pct.2 | 60.22 | 61.75 | **60.99** |
| class_time_pct.3 | 19.45 | 18.53 | **18.99** |
| dspeed_max_mps_per_tick | 6.47 | 6.53 | **6.50** |
| heading_change_p95_deg_per_tick_gt3mps | 4.45 | 4.49 | **4.47** |
| heading_change_pct.0_10 | 98.13 | 97.99 | **98.06** |
| heading_change_pct.10_45 | 1.86 | 2.00 | **1.93** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 12.30 | 12.23 | **12.27** |
| lateral_accel_mean_mps2 | 7.98 | 8.19 | **8.08** |
| reversals_per_player_min | 0.01 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.95 | 103.1 | **98.54** |
| side_flips_by_class.0_share_pct | 41.18 | 43.64 | **42.41** |
| side_flips_by_class.1_per_player_min | 27.29 | 24.14 | **25.72** |
| side_flips_by_class.1_share_pct | 7.38 | 6.19 | **6.78** |
| side_flips_by_class.2_per_player_min | 19.21 | 19.38 | **19.30** |
| side_flips_by_class.2_share_pct | 40.53 | 41.25 | **40.89** |
| side_flips_by_class.3_per_player_min | 16.03 | 14.01 | **15.02** |
| side_flips_by_class.3_share_pct | 10.91 | 8.92 | **9.91** |
| side_flips_cause.desired_per_player_min | 12.98 | 13.65 | **13.32** |
| side_flips_cause.filter_per_player_min | 13.02 | 12.73 | **12.87** |
| side_flips_cause.limiter_per_player_min | 1.00 | 0.93 | **0.96** |
| side_flips_cause.sampler_per_player_min | 1.62 | 1.73 | **1.68** |
| side_flips_per_player_min | 28.62 | 29.04 | **28.83** |
| side_flips_schmitt_per_player_min | 42.62 | 41.20 | **41.91** |
| side_flips_speed_ge3_per_player_min | 37.22 | 38.28 | **37.75** |
| side_flips_speed_lt3_per_player_min | 12.28 | 10.89 | **11.59** |
| speed_oscillation_pct | 5.13 | 5.01 | **5.07** |
| turn_rate_mean_deg_per_s | 104.1 | 106.5 | **105.3** |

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
| correction_vel_corrected_p99_mps | 12.45 | 12.52 | **12.48** |
| correction_vel_corrected_pct | 0.07 | 0.08 | **0.07** |
| correction_vel_max_mps | 13.14 | 12.95 | **13.04** |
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
| cruise_over72_pct | 29.65 | 30.45 | **30.05** |
| dual_chaser_pct_of_loose | 18.04 | 18.49 | **18.26** |
| dual_chaser_ticks_per_min | 326.1 | 334.0 | **330.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.10 | 0.06 | **0.08** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 3 | **3.67** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 1.67 | 2 | **1.83** |
| headers_shot | 1.33 | 0.67 | **1** |
| jumps_gk | 5 | 6.33 | **5.67** |
| jumps_outfield | 9 | 9 | **9** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.38 | 15.99 | 31-46 |
| width_m | 17.40 | 16.41 | 35-48 |
| stretch_m | 9.90 | 8.37 | 7-16 |
| nearest_mate_mean_m | 11.15 | 9.84 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.47 | 4.84 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `1026dbd53d5e9008` | |
| 5 | `de394bad5756fcd7` | |
| 6 | `2ea69fd4d3100011` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.03, open_play_pct_of_ticks = 92.84, shots_total = 25.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1 | **0.67** |
| goals | 4.33 | 2 | **3.17** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 87.11 | 85.35 | **86.23** |
| possession_pct | 53.10 | 46.90 | **50** |
| shots | 15.33 | 10.33 | **12.83** |
| shots_on_target | 7.67 | 6.67 | **7.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15.33 | 10.33 | **12.83** |
| goals_per_shot | 0.30 | 0.16 | **0.23** |
| mean_distance_m | 10.18 | 10.44 | **10.31** |
| outside_box_pct | 37.38 | 29.70 | **33.54** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.28 | 10.30 | **12.79** |
| sot_pct | 51.89 | 65.17 | **58.53** |
| xg | 3.51 | 2.22 | **2.87** |
| xg_per_10min | 3.50 | 2.21 | **2.86** |
| xg_per_shot | 0.22 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 218.9 | 174.8 | **196.8** |
| clearances_per_10min | 3.32 | 1.66 | **2.49** |
| completion.ground_pct | 90.69 | 91.02 | **90.86** |
| completion.lofted_pct | 41.56 | 44.44 | **43.00** |
| completion.switch_pct | 62.22 | 52.78 | **57.50** |
| completion.through_pct | 85.16 | 82.02 | **83.59** |
| completion_pct | 86.64 | 84.72 | **85.68** |
| forward_share_pct | 49.12 | 50.40 | **49.76** |
| ground_share_pct | 61.96 | 48.13 | **55.04** |
| intercepted_pct | 9.28 | 14.33 | **11.80** |
| lofted_share_pct | 4.44 | 4.36 | **4.40** |
| mean_length_m | 12.32 | 12.65 | **12.49** |
| restart_passes_per_10min | 8.97 | 15.95 | **12.46** |
| switch_share_pct | 1.55 | 1.91 | **1.73** |
| through_share_pct | 33.60 | 47.51 | **40.55** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.92 | 16.61 | **20.77** |
| interceptions_per_10min | 24.92 | 20.27 | **22.59** |
| tackle_attempts_per_10min | 32.56 | 24.92 | **28.74** |
| tackle_success_pct | 68.20 | 52.51 | **60.35** |
| tackles_won_per_10min | 22.26 | 12.96 | **17.61** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.33 | **0.36** |
| closing_down_median_s | 0.11 | 0.04 | **0.08** |
| closing_down_unpressed_pct | 45.49 | 48.08 | **46.78** |
| pressure_share_pct | 29.33 | 33.66 | **31.49** |
| receptions_per_10min | 199.3 | 242.9 | **221.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.03 | 9.44 | **11.24** |
| goals_within_10s_per_10min | 1.33 | 1.00 | **1.16** |
| high_turnovers_won_per_10min | 10.97 | 10.96 | **10.97** |
| shot_pct_of_high_turnovers | 32.58 | 31.06 | **31.82** |
| shots_within_10s_per_10min | 3.32 | 3.66 | **3.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1 | **0.67** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.66 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.00 | **0.66** |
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
| carrier_episodes_per_10min | 17.94 | 20.26 | **19.10** |
| controlled_player_episodes_per_10min | 73.42 | 74.75 | **74.08** |
| episodes_per_10min | 111.3 | 111.3 | **111.3** |
| initiated_per_10min | 62.45 | 48.84 | **55.65** |
| off_ball_episodes_per_10min | 73.09 | 73.09 | **73.09** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 23.41 | 41.67 | **32.54** |
| catches | 1.33 | 2 | **1.67** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 6 | 9.67 | **7.83** |
| dive.down_max_ticks | 35.67 | 51 | **43.33** |
| dive.down_mean_ticks | 17.97 | 22.56 | **20.27** |
| dive.duration_max_ticks | 48 | 76.33 | **62.17** |
| dive.duration_mean_ticks | 26.57 | 35.77 | **31.17** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 4.17 | 16.20 | **10.19** |
| dive.live_ball_down.airborne_ticks_per_10min | 69.44 | 103.4 | **86.40** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77.42 | 124.3 | **100.9** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.28 | 7.97 | **11.63** |
| dive.live_ball_down_ticks | 93 | 132.7 | **112.8** |
| dive.live_ball_down_ticks_per_10min | 92.70 | 132.3 | **112.5** |
| dive.per_10min | 5.98 | 9.64 | **7.81** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.68 | 68.89 | **61.79** |
| excursion_mean_s | 0.37 | 0.32 | **0.35** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.67 | 3 | **2.33** |
| goals_conceded | 2 | 4.33 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 2.33 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.58 | 1.63 | **1.61** |
| hands.hold_mean_s | 1.58 | 1.35 | **1.46** |
| hands.holds | 1.33 | 3 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.13 | 2.63 | **2.38** |
| line_dist_max_m | 5.63 | 5.46 | **5.54** |
| line_dist_mean_m | 3.10 | 3.09 | **3.09** |
| parries | 4.33 | 2 | **3.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.05 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.67 | **0.83** |
| rush_per_10min | 1.00 | 0.66 | **0.83** |
| saves | 5.67 | 4.67 | **5.17** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.58 | 9.87 | **9.23** |
| attacking.anchor_dist_m.forward | 13.20 | 12.32 | **12.76** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.10 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.70 | 15.58 | **16.14** |
| attacking.anchor_dist_shape_m.defender | 5.32 | 5.87 | **5.59** |
| attacking.anchor_dist_shape_m.forward | 9.64 | 10.18 | **9.91** |
| attacking.anchor_dist_shape_m.midfielder | 11.32 | 10.39 | **10.85** |
| attacking.bbox_area_m2 | 330.5 | 323.9 | **327.2** |
| attacking.bbox_depth_m | 19.70 | 19.03 | **19.36** |
| attacking.bbox_width_m | 16.48 | 16.52 | **16.50** |
| attacking.length_m | 19.70 | 19.03 | **19.36** |
| attacking.nearest_mate_mean_m | 10.58 | 10.54 | **10.56** |
| attacking.nearest_mate_p10_m | 4.06 | 4.30 | **4.18** |
| attacking.pct_of_open_play | 54.83 | 45.17 | **50** |
| attacking.stretch_m | 9.47 | 9.34 | **9.40** |
| attacking.width_m | 16.48 | 16.52 | **16.50** |
| defending.anchor_dist_m.defender | 7.59 | 8.57 | **8.08** |
| defending.anchor_dist_m.forward | 15.40 | 14.98 | **15.19** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.28 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.91 | 14.83 | **14.87** |
| defending.anchor_dist_shape_m.defender | 7.85 | 7.59 | **7.72** |
| defending.anchor_dist_shape_m.forward | 9.62 | 9.45 | **9.53** |
| defending.anchor_dist_shape_m.midfielder | 10.12 | 9.27 | **9.70** |
| defending.bbox_area_m2 | 261.3 | 256.0 | **258.6** |
| defending.bbox_depth_m | 16.08 | 15.55 | **15.81** |
| defending.bbox_width_m | 15.54 | 16.12 | **15.83** |
| defending.length_m | 16.08 | 15.55 | **15.81** |
| defending.line_x_std_m | 4.84 | 4.56 | **4.70** |
| defending.line_x_variance_m2 | 34.86 | 29.70 | **32.28** |
| defending.nearest_mate_mean_m | 9.50 | 9.67 | **9.58** |
| defending.nearest_mate_p10_m | 3.88 | 4.97 | **4.43** |
| defending.pct_of_open_play | 45.17 | 54.83 | **50** |
| defending.pct_outfield_behind_ball | 61.31 | 65.81 | **63.56** |
| defending.stretch_m | 8.18 | 8.16 | **8.17** |
| defending.swarm2_pct | 1.66 | 0.12 | **0.89** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.54 | 16.12 | **15.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.55 | 44.85 | **39.70** |
| counterpress_pct | 58.42 | 42.70 | **50.56** |
| forward_recovery_speed_mps_0_5s | 6.12 | 5.97 | **6.05** |
| forward_sprint_share_0_5s | 53.03 | 50.81 | **51.92** |
| forward_sprint_share_0_5s_7mps | 40.97 | 38.79 | **39.88** |
| forwards_staying_high_mean | 0.91 | 0.79 | **0.85** |
| in_shape_at_turnover_pct | 39.60 | 48.00 | **43.80** |
| mid_recovery_speed_mps_0_5s | 6.30 | 6.03 | **6.17** |
| mid_sprint_share_0_5s | 57.44 | 52.22 | **54.83** |
| mid_sprint_share_0_5s_7mps | 47.23 | 40.51 | **43.87** |
| outfield_stamina_end_permille | 961.2 | 972.7 | **967.0** |
| pct_outfield_behind_ball_at_3s | 58.00 | 71.89 | **64.94** |
| pct_outfield_behind_ball_at_6s | 58.54 | 60.84 | **59.69** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.28 | 14.22 | **14.75** |
| time_to_shape_s | 1.28 | 0.70 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.56 | 24.08 | **30.32** |
| time_to_shape_static_s | 1.10 | 0.67 | **0.88** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.62 | 21.36 | **22.99** |
| cluster_pct | 2.69 | 3.49 | **3.09** |
| depth_m | 19.97 | 18.70 | **19.33** |
| forward_options_mean | 0.21 | 0.16 | **0.19** |
| nearest_option_dist_m | 12.78 | 12.65 | **12.72** |
| open_options_mean | 1.22 | 1.29 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.94 | 60.42 | **61.68** |
| passes_completed_tracked | 187.3 | 145.3 | **166.3** |
| release_pass_completed_pct | 59.25 | 59.09 | **59.17** |
| releases_per_10min | 28.91 | 33.89 | **31.40** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.98 | 3.32 | **4.65** |
| ticks_with_le1_option_pct | 58.37 | 54.65 | **56.51** |
| width_m | 16.14 | 16.24 | **16.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.81 | 12.58 | **12.69** |
| accel_gt10_pct | 48.32 | 46.86 | **47.59** |
| accel_mean_mps2 | 12.73 | 12.48 | **12.60** |
| class_time_pct.0 | 13.33 | 11.91 | **12.62** |
| class_time_pct.1 | 8.14 | 8.38 | **8.26** |
| class_time_pct.2 | 60.71 | 60.85 | **60.78** |
| class_time_pct.3 | 17.82 | 18.86 | **18.34** |
| dspeed_max_mps_per_tick | 6.80 | 6.81 | **6.81** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.53 | **4.57** |
| heading_change_pct.0_10 | 97.99 | 98.02 | **98.00** |
| heading_change_pct.10_45 | 2.01 | 1.98 | **1.99** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 15.01 | 13.78 | **14.40** |
| lateral_accel_mean_mps2 | 8.63 | 8.32 | **8.47** |
| reversals_per_player_min | 0.02 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 109.9 | 112.8 | **111.4** |
| side_flips_by_class.0_share_pct | 42.13 | 41.89 | **42.01** |
| side_flips_by_class.1_per_player_min | 32.53 | 30.48 | **31.51** |
| side_flips_by_class.1_share_pct | 7.60 | 7.96 | **7.78** |
| side_flips_by_class.2_per_player_min | 23.38 | 21.12 | **22.25** |
| side_flips_by_class.2_share_pct | 40.85 | 40.08 | **40.47** |
| side_flips_by_class.3_per_player_min | 18.35 | 17.11 | **17.73** |
| side_flips_by_class.3_share_pct | 9.41 | 10.07 | **9.74** |
| side_flips_cause.desired_per_player_min | 16.24 | 14.74 | **15.49** |
| side_flips_cause.filter_per_player_min | 15.12 | 13.94 | **14.53** |
| side_flips_cause.limiter_per_player_min | 1.34 | 1.41 | **1.37** |
| side_flips_cause.sampler_per_player_min | 2.03 | 1.98 | **2.01** |
| side_flips_per_player_min | 34.74 | 32.08 | **33.41** |
| side_flips_schmitt_per_player_min | 46.18 | 44.65 | **45.41** |
| side_flips_speed_ge3_per_player_min | 44.78 | 41.09 | **42.94** |
| side_flips_speed_lt3_per_player_min | 13.92 | 13.45 | **13.68** |
| speed_oscillation_pct | 5.21 | 5.15 | **5.18** |
| turn_rate_mean_deg_per_s | 110.5 | 107.9 | **109.2** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.39 | **0.37** |
| correction_vel_corrected_p99_mps | 12.73 | 12.28 | **12.50** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.09** |
| correction_vel_max_mps | 13.16 | 12.71 | **12.93** |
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
| depth.mean_cm | 16.77 | 16.77 | **16.77** |
| depth.restart_onset_episodes_per_10min | 0.66 | 0.66 | **0.66** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.66 | 0.66 | **0.66** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.58 | 31.22 | **32.40** |
| dual_chaser_pct_of_loose | 20.37 | 17.80 | **19.08** |
| dual_chaser_ticks_per_min | 388.3 | 339.9 | **364.1** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.56 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.26 | 0.06 | **0.16** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 3 | **4.50** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 1.67 | 1 | **1.33** |
| headers_shot | 3.33 | 1.67 | **2.50** |
| jumps_gk | 4.33 | 8.33 | **6.33** |
| jumps_outfield | 11.67 | 10 | **10.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.36 | 15.81 | 31-46 |
| width_m | 16.50 | 15.83 | 35-48 |
| stretch_m | 9.40 | 8.17 | 7-16 |
| nearest_mate_mean_m | 10.56 | 9.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.18 | 4.43 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `dc69b3e4979ff9d9` | |
| 5 | `13a01b2ca2a89162` | |
| 6 | `f3d0151b830d3699` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 94.36, shots_total = 20.67, ticks_simulated = 38162.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.67 | **1** |
| goals | 1.67 | 3.33 | **2.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 87.51 | 86.99 | **87.25** |
| possession_pct | 49.74 | 50.26 | **50** |
| shots | 8.33 | 12.33 | **10.33** |
| shots_on_target | 4 | 8.67 | **6.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 12.33 | **10.33** |
| goals_per_shot | 0.19 | 0.27 | **0.23** |
| mean_distance_m | 10.78 | 10.05 | **10.41** |
| outside_box_pct | 48.45 | 35.20 | **41.83** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.33 | 12.33 | **10.33** |
| sot_pct | 45.36 | 70.40 | **57.88** |
| xg | 1.73 | 2.75 | **2.24** |
| xg_per_10min | 1.73 | 2.75 | **2.24** |
| xg_per_shot | 0.21 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.7 | 206 | **196.3** |
| clearances_per_10min | 2.33 | 3.33 | **2.83** |
| completion.ground_pct | 92.19 | 92.95 | **92.57** |
| completion.lofted_pct | 74.44 | 43.18 | **58.81** |
| completion.switch_pct | 37.50 | 61.11 | **49.31** |
| completion.through_pct | 81.70 | 82.39 | **82.05** |
| completion_pct | 87.10 | 87.07 | **87.08** |
| forward_share_pct | 51.62 | 51.88 | **51.75** |
| ground_share_pct | 55.58 | 59.75 | **57.67** |
| intercepted_pct | 12.19 | 10.00 | **11.10** |
| lofted_share_pct | 2.13 | 4.21 | **3.17** |
| mean_length_m | 12.14 | 12.80 | **12.47** |
| restart_passes_per_10min | 13.33 | 5.33 | **9.33** |
| switch_share_pct | 1.05 | 2.46 | **1.75** |
| through_share_pct | 42.29 | 36.03 | **39.16** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18 | 23.33 | **20.67** |
| interceptions_per_10min | 20.33 | 22.67 | **21.50** |
| tackle_attempts_per_10min | 25.33 | 41.33 | **33.33** |
| tackle_success_pct | 66.07 | 68.41 | **67.24** |
| tackles_won_per_10min | 16.67 | 28.33 | **22.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.32 | **0.31** |
| closing_down_median_s | 0.04 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 48.49 | 42.09 | **45.29** |
| pressure_share_pct | 33.30 | 36.83 | **35.07** |
| receptions_per_10min | 231.3 | 214 | **222.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 8.12 | **4.06** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 9.67 | 12.67 | **11.17** |
| shot_pct_of_high_turnovers | 13.47 | 32.05 | **22.76** |
| shots_within_10s_per_10min | 1.67 | 4.33 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 1.67 | **1** |
| fouls.challenge_per_10min | 0 | 1.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.67 | **1** |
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
| carrier_episodes_per_10min | 27 | 15.33 | **21.17** |
| controlled_player_episodes_per_10min | 83 | 84 | **83.50** |
| episodes_per_10min | 123.3 | 123.3 | **123.3** |
| initiated_per_10min | 45.33 | 78 | **61.67** |
| off_ball_episodes_per_10min | 81 | 81 | **81** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 44.44 | 50 | **47.22** |
| catches | 3 | 2.33 | **2.67** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 8 | 4 | **6** |
| dive.down_max_ticks | 53.67 | 47 | **50.33** |
| dive.down_mean_ticks | 24.05 | 24.50 | **24.27** |
| dive.duration_max_ticks | 82 | 69.67 | **75.83** |
| dive.duration_mean_ticks | 33.45 | 45.46 | **39.46** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 17.39 | 0 | **8.70** |
| dive.live_ball_down.airborne_ticks_per_10min | 98 | 46 | **72** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 100.7 | 51.33 | **76** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 17 | 1 | **9** |
| dive.live_ball_down_ticks | 117.7 | 52.33 | **85** |
| dive.live_ball_down_ticks_per_10min | 117.7 | 52.33 | **85** |
| dive.per_10min | 8 | 4 | **6** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.75 | 91.42 | **79.58** |
| excursion_mean_s | 0.03 | 0.40 | **0.22** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 3.33 | **3.33** |
| goals_conceded | 3.33 | 1.67 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.58 | 1.98 | **2.28** |
| hands.hold_mean_s | 1.60 | 1.65 | **1.63** |
| hands.holds | 3.33 | 2.67 | **3** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 2.84 | **2.85** |
| line_dist_max_m | 5.35 | 6.00 | **5.68** |
| line_dist_mean_m | 3.09 | 3.13 | **3.11** |
| parries | 3.67 | 2 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.15 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 2.33 | **1.50** |
| rush_per_10min | 0.67 | 2.33 | **1.50** |
| saves | 6.67 | 4.67 | **5.67** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.64 | 8.49 | **8.57** |
| attacking.anchor_dist_m.forward | 12.79 | 12.05 | **12.42** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.12 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.09 | 16.43 | **15.76** |
| attacking.anchor_dist_shape_m.defender | 5.31 | 5.16 | **5.24** |
| attacking.anchor_dist_shape_m.forward | 9.83 | 9.14 | **9.48** |
| attacking.anchor_dist_shape_m.midfielder | 10.06 | 11.31 | **10.69** |
| attacking.bbox_area_m2 | 322.7 | 345.7 | **334.2** |
| attacking.bbox_depth_m | 19.44 | 19.89 | **19.67** |
| attacking.bbox_width_m | 16.32 | 17.04 | **16.68** |
| attacking.length_m | 19.44 | 19.89 | **19.67** |
| attacking.nearest_mate_mean_m | 10.56 | 10.99 | **10.77** |
| attacking.nearest_mate_p10_m | 4.21 | 4.43 | **4.32** |
| attacking.pct_of_open_play | 48.15 | 51.85 | **50** |
| attacking.stretch_m | 9.38 | 9.72 | **9.55** |
| attacking.width_m | 16.32 | 17.04 | **16.68** |
| defending.anchor_dist_m.defender | 8.16 | 7.82 | **7.99** |
| defending.anchor_dist_m.forward | 14.35 | 14.73 | **14.54** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.32 | **1.31** |
| defending.anchor_dist_m.midfielder | 14.87 | 14.87 | **14.87** |
| defending.anchor_dist_shape_m.defender | 7.48 | 7.93 | **7.70** |
| defending.anchor_dist_shape_m.forward | 9.05 | 9.54 | **9.29** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 10.16 | **9.86** |
| defending.bbox_area_m2 | 246.8 | 265.9 | **256.4** |
| defending.bbox_depth_m | 15.87 | 15.76 | **15.82** |
| defending.bbox_width_m | 15.42 | 16.03 | **15.73** |
| defending.length_m | 15.87 | 15.76 | **15.82** |
| defending.line_x_std_m | 4.54 | 4.68 | **4.61** |
| defending.line_x_variance_m2 | 30.15 | 33.79 | **31.97** |
| defending.nearest_mate_mean_m | 9.47 | 9.67 | **9.57** |
| defending.nearest_mate_p10_m | 4.66 | 3.63 | **4.15** |
| defending.pct_of_open_play | 51.85 | 48.15 | **50** |
| defending.pct_outfield_behind_ball | 62.96 | 64.54 | **63.75** |
| defending.stretch_m | 8.11 | 8.28 | **8.20** |
| defending.swarm2_pct | 0.19 | 2.37 | **1.28** |
| defending.swarm3_pct | 0 | 0.02 | **0.01** |
| defending.width_m | 15.42 | 16.03 | **15.73** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46 | 36.33 | **41.17** |
| counterpress_pct | 46.48 | 53.08 | **49.78** |
| forward_recovery_speed_mps_0_5s | 5.97 | 6.06 | **6.02** |
| forward_sprint_share_0_5s | 50.52 | 52.94 | **51.73** |
| forward_sprint_share_0_5s_7mps | 38.88 | 40.88 | **39.88** |
| forwards_staying_high_mean | 0.80 | 0.81 | **0.81** |
| in_shape_at_turnover_pct | 38.30 | 47.92 | **43.11** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.16 | **6.11** |
| mid_sprint_share_0_5s | 53.60 | 54.43 | **54.01** |
| mid_sprint_share_0_5s_7mps | 40.76 | 43.50 | **42.13** |
| outfield_stamina_end_permille | 987.5 | 972.7 | **980.1** |
| pct_outfield_behind_ball_at_3s | 61.76 | 64.83 | **63.29** |
| pct_outfield_behind_ball_at_6s | 59.82 | 57.12 | **58.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.70 | 13.63 | **14.16** |
| time_to_shape_s | 0.90 | 0.84 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.85 | 21.04 | **24.95** |
| time_to_shape_static_s | 0.87 | 0.87 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.66 | 24.04 | **23.85** |
| cluster_pct | 3.74 | 2.82 | **3.28** |
| depth_m | 19.52 | 19.68 | **19.60** |
| forward_options_mean | 0.21 | 0.23 | **0.22** |
| nearest_option_dist_m | 12.42 | 12.50 | **12.46** |
| open_options_mean | 1.21 | 1.20 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.25 | 65.95 | **62.60** |
| passes_completed_tracked | 159.3 | 176.7 | **168** |
| release_pass_completed_pct | 62.74 | 65.20 | **63.97** |
| releases_per_10min | 35 | 36.67 | **35.83** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 6 | 6 | **6** |
| ticks_with_le1_option_pct | 57.31 | 59.50 | **58.41** |
| width_m | 16.20 | 16.48 | **16.34** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.88 | **12.71** |
| accel_gt10_pct | 47.14 | 48.21 | **47.67** |
| accel_mean_mps2 | 12.44 | 12.77 | **12.61** |
| class_time_pct.0 | 12.21 | 12.86 | **12.54** |
| class_time_pct.1 | 8.16 | 8.82 | **8.49** |
| class_time_pct.2 | 60.58 | 60.43 | **60.50** |
| class_time_pct.3 | 19.05 | 17.89 | **18.47** |
| dspeed_max_mps_per_tick | 6.44 | 6.46 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.63 | **4.61** |
| heading_change_pct.0_10 | 98.04 | 97.91 | **97.97** |
| heading_change_pct.10_45 | 1.95 | 2.08 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.76 | 15.01 | **14.39** |
| lateral_accel_mean_mps2 | 8.39 | 8.77 | **8.58** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.0 | 115.0 | **110.5** |
| side_flips_by_class.0_share_pct | 41.92 | 42.35 | **42.13** |
| side_flips_by_class.1_per_player_min | 28.38 | 34.44 | **31.41** |
| side_flips_by_class.1_share_pct | 7.51 | 8.74 | **8.13** |
| side_flips_by_class.2_per_player_min | 21.07 | 23.00 | **22.03** |
| side_flips_by_class.2_share_pct | 41.31 | 39.86 | **40.59** |
| side_flips_by_class.3_per_player_min | 15.03 | 17.61 | **16.32** |
| side_flips_by_class.3_share_pct | 9.26 | 9.05 | **9.15** |
| side_flips_cause.desired_per_player_min | 14.14 | 15.94 | **15.04** |
| side_flips_cause.filter_per_player_min | 13.82 | 14.97 | **14.39** |
| side_flips_cause.limiter_per_player_min | 1.19 | 1.69 | **1.44** |
| side_flips_cause.sampler_per_player_min | 1.74 | 2.27 | **2.01** |
| side_flips_per_player_min | 30.90 | 34.87 | **32.89** |
| side_flips_schmitt_per_player_min | 44.34 | 46.24 | **45.29** |
| side_flips_speed_ge3_per_player_min | 39.60 | 44.93 | **42.26** |
| side_flips_speed_lt3_per_player_min | 13.43 | 14.40 | **13.92** |
| speed_oscillation_pct | 5.17 | 5.24 | **5.20** |
| turn_rate_mean_deg_per_s | 109.5 | 112.3 | **110.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.39 | 0.37 | **0.38** |
| correction_vel_corrected_p99_mps | 12.68 | 12.86 | **12.77** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.37 | 13.30 | **13.34** |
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
| opponent.ticks_per_min | 0.20 | 0.20 | **0.20** |
| teammate.depth_max_m | 0.00 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0.00 | 0.07 | **0.04** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0.20 | 0.03 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 6 | 6 | **6** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.52 | 7.52 | **7.52** |
| depth.mean_cm | 11.24 | 11.24 | **11.24** |
| depth.onset_closing_speed_mean_mps | 2.83 | 2.83 | **2.83** |
| depth.onset_closing_speed_shallow_mean_mps | 2.83 | 2.83 | **2.83** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.82 | 32.75 | **31.78** |
| dual_chaser_pct_of_loose | 18.96 | 18.52 | **18.74** |
| dual_chaser_ticks_per_min | 345.8 | 337.8 | **341.8** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.32 | **0.18** |
| engagers3_ticks_per_min | 0.30 | 2.90 | **1.60** |
| mark_steal_per_defender_min | 0.20 | 0.14 | **0.17** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.67 | **4.33** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 1.33 | 2 | **1.67** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 7 | 5 | **6** |
| jumps_outfield | 11.33 | 9.67 | **10.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.67 | 15.82 | 31-46 |
| width_m | 16.68 | 15.73 | 35-48 |
| stretch_m | 9.55 | 8.20 | 7-16 |
| nearest_mate_mean_m | 10.77 | 9.57 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.32 | 4.15 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `2915c847b8fa633c` | |
| 5 | `34d6e5f7f30e5bd5` | |
| 6 | `2479414764137c37` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.37, shots_total = 16.33, ticks_simulated = 38167.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 3 | 1 | **2** |
| goals | 2.33 | 2.33 | **2.33** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 84.78 | 88.07 | **86.42** |
| possession_pct | 51.32 | 48.68 | **50** |
| shots | 8 | 8.33 | **8.17** |
| shots_on_target | 4.67 | 4 | **4.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 8.33 | **8.17** |
| goals_per_shot | 0.30 | 0.29 | **0.29** |
| mean_distance_m | 9.88 | 9.68 | **9.78** |
| outside_box_pct | 32.54 | 47.22 | **39.88** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.00 | 8.33 | **8.16** |
| sot_pct | 57.94 | 46.11 | **52.02** |
| xg | 1.84 | 2.30 | **2.07** |
| xg_per_10min | 1.84 | 2.30 | **2.07** |
| xg_per_shot | 0.23 | 0.28 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 225.6 | 208.3 | **216.9** |
| clearances_per_10min | 2.67 | 1.67 | **2.17** |
| completion.ground_pct | 90.59 | 92.89 | **91.74** |
| completion.lofted_pct | 50 | 63.55 | **56.78** |
| completion.switch_pct | 41.67 | 60 | **50.83** |
| completion.through_pct | 81.31 | 84.37 | **82.84** |
| completion_pct | 85.48 | 88.59 | **87.04** |
| forward_share_pct | 48.09 | 51.18 | **49.63** |
| ground_share_pct | 57.57 | 55.28 | **56.43** |
| intercepted_pct | 11.16 | 8.34 | **9.75** |
| lofted_share_pct | 3.93 | 3.42 | **3.67** |
| mean_length_m | 12.41 | 12.40 | **12.40** |
| restart_passes_per_10min | 11.33 | 9.33 | **10.33** |
| switch_share_pct | 2.11 | 2.41 | **2.26** |
| through_share_pct | 38.50 | 41.30 | **39.90** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.00 | 23.66 | **18.83** |
| interceptions_per_10min | 17.33 | 24.99 | **21.16** |
| tackle_attempts_per_10min | 43.99 | 39.99 | **41.99** |
| tackle_success_pct | 70.50 | 54.01 | **62.25** |
| tackles_won_per_10min | 30.99 | 21.66 | **26.32** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.31 | **0.30** |
| closing_down_median_s | 0.07 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 48.73 | 48.14 | **48.43** |
| pressure_share_pct | 32.80 | 33.19 | **32.99** |
| receptions_per_10min | 240.6 | 245.3 | **242.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 4.17 | **2.08** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 11.00 | 12.00 | **11.50** |
| shot_pct_of_high_turnovers | 18.54 | 23.38 | **20.96** |
| shots_within_10s_per_10min | 2.00 | 3.00 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 2.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 3 | 1 | **2** |
| fouls.challenge_per_10min | 2.33 | 0.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 3.00 | 1.00 | **2.00** |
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
| carrier_episodes_per_10min | 22.99 | 29.32 | **26.16** |
| controlled_player_episodes_per_10min | 88.97 | 98.30 | **93.64** |
| episodes_per_10min | 140.0 | 140.0 | **140.0** |
| initiated_per_10min | 70.64 | 69.31 | **69.98** |
| off_ball_episodes_per_10min | 87.64 | 87.64 | **87.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 17.78 | **22.78** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 4.33 | 5 | **4.67** |
| dive.down_max_ticks | 35.33 | 44.33 | **39.83** |
| dive.down_mean_ticks | 22.54 | 19.71 | **21.12** |
| dive.duration_max_ticks | 48.67 | 63.33 | **56** |
| dive.duration_mean_ticks | 34 | 34.29 | **34.15** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 35.32 | 66.65 | **50.98** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 35.98 | 79.97 | **57.98** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.67 | 9.66 | **6.16** |
| dive.live_ball_down_ticks | 38.67 | 89.67 | **64.17** |
| dive.live_ball_down_ticks_per_10min | 38.65 | 89.64 | **64.14** |
| dive.per_10min | 4.33 | 5.00 | **4.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.33 | 61.79 | **65.56** |
| excursion_mean_s | 0.51 | 0.12 | **0.32** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3 | 0.67 | **1.83** |
| goals_conceded | 2.33 | 2.33 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.56 | 1.30 | **0.93** |
| hands.hold_mean_s | 1.52 | 1.95 | **1.74** |
| hands.holds | 1.67 | 0.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.66 | 3.20 | **2.43** |
| line_dist_max_m | 7.04 | 5.51 | **6.27** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 1 | 2.33 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.17 | 0.02 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 0.67 | **1** |
| rush_per_10min | 1.33 | 0.67 | **1.00** |
| saves | 2.67 | 3.67 | **3.17** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.96 | 8.42 | **8.69** |
| attacking.anchor_dist_m.forward | 11.99 | 13.55 | **12.77** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.26 | 16.97 | **16.12** |
| attacking.anchor_dist_shape_m.defender | 5.40 | 5.59 | **5.49** |
| attacking.anchor_dist_shape_m.forward | 10.18 | 10.08 | **10.13** |
| attacking.anchor_dist_shape_m.midfielder | 10.14 | 12.09 | **11.11** |
| attacking.bbox_area_m2 | 323.6 | 325.6 | **324.6** |
| attacking.bbox_depth_m | 19.11 | 19.04 | **19.08** |
| attacking.bbox_width_m | 16.54 | 16.52 | **16.53** |
| attacking.length_m | 19.11 | 19.04 | **19.08** |
| attacking.nearest_mate_mean_m | 10.43 | 10.44 | **10.43** |
| attacking.nearest_mate_p10_m | 3.83 | 3.92 | **3.88** |
| attacking.pct_of_open_play | 51.94 | 48.06 | **50** |
| attacking.stretch_m | 9.33 | 9.29 | **9.31** |
| attacking.width_m | 16.54 | 16.52 | **16.53** |
| defending.anchor_dist_m.defender | 8.40 | 7.64 | **8.02** |
| defending.anchor_dist_m.forward | 14.75 | 14.85 | **14.80** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.36 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.22 | 15.53 | **14.88** |
| defending.anchor_dist_shape_m.defender | 7.79 | 7.96 | **7.88** |
| defending.anchor_dist_shape_m.forward | 9.94 | 9.58 | **9.76** |
| defending.anchor_dist_shape_m.midfielder | 9.25 | 11.15 | **10.20** |
| defending.bbox_area_m2 | 254.6 | 252.4 | **253.5** |
| defending.bbox_depth_m | 15.72 | 15.42 | **15.57** |
| defending.bbox_width_m | 15.48 | 15.66 | **15.57** |
| defending.length_m | 15.72 | 15.42 | **15.57** |
| defending.line_x_std_m | 4.85 | 4.49 | **4.67** |
| defending.line_x_variance_m2 | 34.59 | 30.17 | **32.38** |
| defending.nearest_mate_mean_m | 9.27 | 9.35 | **9.31** |
| defending.nearest_mate_p10_m | 3.33 | 3.75 | **3.54** |
| defending.pct_of_open_play | 48.06 | 51.94 | **50** |
| defending.pct_outfield_behind_ball | 64.26 | 64.38 | **64.32** |
| defending.stretch_m | 8.12 | 8.09 | **8.10** |
| defending.swarm2_pct | 4.11 | 2.13 | **3.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.48 | 15.66 | **15.57** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.32 | 41.32 | **40.82** |
| counterpress_pct | 53.68 | 54.20 | **53.94** |
| forward_recovery_speed_mps_0_5s | 6.20 | 5.86 | **6.03** |
| forward_sprint_share_0_5s | 54.63 | 48.55 | **51.59** |
| forward_sprint_share_0_5s_7mps | 42.24 | 36.66 | **39.45** |
| forwards_staying_high_mean | 0.77 | 0.86 | **0.81** |
| in_shape_at_turnover_pct | 48.61 | 43.22 | **45.91** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.17 | **6.12** |
| mid_sprint_share_0_5s | 53.21 | 54.25 | **53.73** |
| mid_sprint_share_0_5s_7mps | 41.62 | 43.26 | **42.44** |
| outfield_stamina_end_permille | 965.3 | 979 | **972.2** |
| pct_outfield_behind_ball_at_3s | 69.54 | 58.39 | **63.96** |
| pct_outfield_behind_ball_at_6s | 63.82 | 60.10 | **61.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.45 | 17.71 | **15.08** |
| time_to_shape_s | 0.89 | 0.85 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.96 | 25.73 | **27.34** |
| time_to_shape_static_s | 0.81 | 1.01 | **0.91** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.35 | 21.34 | **21.85** |
| cluster_pct | 4.92 | 5.94 | **5.43** |
| depth_m | 19.30 | 19.14 | **19.22** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.75 | 12.62 | **12.69** |
| open_options_mean | 1.19 | 1.16 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.86 | 62.12 | **61.99** |
| passes_completed_tracked | 190 | 184.3 | **187.2** |
| release_pass_completed_pct | 65.19 | 54.55 | **59.87** |
| releases_per_10min | 46.32 | 26.99 | **36.66** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 7.66 | 5.67 | **6.66** |
| ticks_with_le1_option_pct | 59.64 | 61.17 | **60.41** |
| width_m | 16.00 | 16.42 | **16.21** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.29 | 13.47 | **13.38** |
| accel_gt10_pct | 50.21 | 50.50 | **50.36** |
| accel_mean_mps2 | 13.18 | 13.33 | **13.26** |
| class_time_pct.0 | 13.02 | 12.68 | **12.85** |
| class_time_pct.1 | 9.50 | 9.07 | **9.28** |
| class_time_pct.2 | 59.92 | 60.03 | **59.97** |
| class_time_pct.3 | 17.57 | 18.22 | **17.90** |
| dspeed_max_mps_per_tick | 6.43 | 6.44 | **6.43** |
| heading_change_p95_deg_per_tick_gt3mps | 4.67 | 4.71 | **4.69** |
| heading_change_pct.0_10 | 97.92 | 97.82 | **97.87** |
| heading_change_pct.10_45 | 2.07 | 2.16 | **2.12** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.30 | 16.32 | **16.31** |
| lateral_accel_mean_mps2 | 8.91 | 8.94 | **8.93** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 120.6 | 121.9 | **121.3** |
| side_flips_by_class.0_share_pct | 42.14 | 41.47 | **41.80** |
| side_flips_by_class.1_per_player_min | 35.56 | 35.79 | **35.68** |
| side_flips_by_class.1_share_pct | 9.09 | 8.71 | **8.90** |
| side_flips_by_class.2_per_player_min | 24.04 | 25.34 | **24.69** |
| side_flips_by_class.2_share_pct | 38.67 | 40.80 | **39.73** |
| side_flips_by_class.3_per_player_min | 21.45 | 18.43 | **19.94** |
| side_flips_by_class.3_share_pct | 10.11 | 9.03 | **9.57** |
| side_flips_cause.desired_per_player_min | 17.32 | 16.62 | **16.97** |
| side_flips_cause.filter_per_player_min | 15.97 | 15.82 | **15.90** |
| side_flips_cause.limiter_per_player_min | 1.38 | 1.88 | **1.63** |
| side_flips_cause.sampler_per_player_min | 2.55 | 2.88 | **2.72** |
| side_flips_per_player_min | 37.23 | 37.20 | **37.22** |
| side_flips_schmitt_per_player_min | 47.85 | 47.92 | **47.89** |
| side_flips_speed_ge3_per_player_min | 47.63 | 47.01 | **47.32** |
| side_flips_speed_lt3_per_player_min | 15.36 | 16.40 | **15.88** |
| speed_oscillation_pct | 5.37 | 5.48 | **5.43** |
| turn_rate_mean_deg_per_s | 114.3 | 115.3 | **114.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.35 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 12.12 | 12.74 | **12.43** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 12.91 | 13.49 | **13.20** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.07 | 0.00 | **0.04** |
| teammate.depth_mean_m | 0.07 | 0.00 | **0.04** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.03 | 0.03 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.37 | 7.37 | **7.37** |
| depth.mean_cm | 5.62 | 5.62 | **5.62** |
| depth.onset_closing_speed_mean_mps | 5.29 | 5.29 | **5.29** |
| depth.onset_closing_speed_shallow_mean_mps | 5.29 | 5.29 | **5.29** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.91 | 31.09 | **31.50** |
| dual_chaser_pct_of_loose | 20.23 | 19.80 | **20.02** |
| dual_chaser_ticks_per_min | 404.8 | 396.1 | **400.5** |
| engagers3_pct_of_carrier_ticks | 0.40 | 0.03 | **0.22** |
| engagers3_ticks_per_min | 3.07 | 0.20 | **1.63** |
| mark_steal_per_defender_min | 0.16 | 0.15 | **0.15** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 3.33 | **4.33** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 2.67 | 2 | **2.33** |
| headers_shot | 2.33 | 0.33 | **1.33** |
| jumps_gk | 4 | 4.33 | **4.17** |
| jumps_outfield | 11.33 | 10.67 | **11** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.08 | 15.57 | 31-46 |
| width_m | 16.53 | 15.57 | 35-48 |
| stretch_m | 9.31 | 8.10 | 7-16 |
| nearest_mate_mean_m | 10.43 | 9.31 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.88 | 3.54 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `3ba20e6f019b0e81` | |
| 5 | `80af218b302ea7e7` | |
| 6 | `4b738fe68fbd42c8` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 93.70, shots_total = 21, ticks_simulated = 38421.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 3.33 | **2.33** |
| goals | 1.67 | 3.33 | **2.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.61 | 87.56 | **87.08** |
| possession_pct | 47.60 | 52.40 | **50** |
| shots | 10 | 11 | **10.50** |
| shots_on_target | 4 | 6 | **5** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10 | 11 | **10.50** |
| goals_per_shot | 0.17 | 0.31 | **0.24** |
| mean_distance_m | 10.86 | 11.22 | **11.04** |
| outside_box_pct | 45.08 | 48.15 | **46.61** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 10 | 11 | **10.50** |
| sot_pct | 42.05 | 55.56 | **48.80** |
| xg | 2.21 | 2.12 | **2.17** |
| xg_per_10min | 2.21 | 2.12 | **2.17** |
| xg_per_shot | 0.22 | 0.19 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 185 | 237.3 | **211.2** |
| clearances_per_10min | 2.67 | 2 | **2.33** |
| completion.ground_pct | 92.32 | 92.20 | **92.26** |
| completion.lofted_pct | 51.21 | 45.32 | **48.27** |
| completion.switch_pct | 24.44 | 33.97 | **29.21** |
| completion.through_pct | 81.01 | 83.43 | **82.22** |
| completion_pct | 86.34 | 87.14 | **86.74** |
| forward_share_pct | 48.50 | 48.35 | **48.43** |
| ground_share_pct | 56.34 | 61.21 | **58.78** |
| intercepted_pct | 10.23 | 9.05 | **9.64** |
| lofted_share_pct | 3.89 | 4.33 | **4.11** |
| mean_length_m | 12.56 | 12.32 | **12.44** |
| restart_passes_per_10min | 15 | 10.33 | **12.67** |
| switch_share_pct | 1.76 | 2.08 | **1.92** |
| through_share_pct | 39.77 | 34.47 | **37.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20 | 17 | **18.50** |
| interceptions_per_10min | 21.33 | 19 | **20.17** |
| tackle_attempts_per_10min | 36.33 | 41.67 | **39** |
| tackle_success_pct | 60.74 | 67.63 | **64.18** |
| tackles_won_per_10min | 21.67 | 28.33 | **25** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.29 | **0.33** |
| closing_down_median_s | 0.04 | 0.09 | **0.07** |
| closing_down_unpressed_pct | 51.85 | 45.19 | **48.52** |
| pressure_share_pct | 28.41 | 36.64 | **32.52** |
| receptions_per_10min | 260.3 | 212.3 | **236.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.08 | 6.67 | **4.38** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 10.33 | 13.33 | **11.83** |
| shot_pct_of_high_turnovers | 26.85 | 31.30 | **29.07** |
| shots_within_10s_per_10min | 3.33 | 4.33 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 0.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 3.33 | **2.33** |
| fouls.challenge_per_10min | 1.33 | 3 | **2.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 3.33 | **2.33** |
| fouls_per_yellow | 1 | 3 | **2** |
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
| carrier_episodes_per_10min | 29 | 23.67 | **26.33** |
| controlled_player_episodes_per_10min | 100.3 | 92.67 | **96.50** |
| episodes_per_10min | 146.7 | 146.7 | **146.7** |
| initiated_per_10min | 63.67 | 83 | **73.33** |
| off_ball_episodes_per_10min | 94 | 94 | **94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 55.56 | 70 | **62.78** |
| catches | 2 | 3.33 | **2.67** |
| claims_non_save | 0.67 | 1.33 | **1** |
| dive.count | 7.33 | 5.67 | **6.50** |
| dive.down_max_ticks | 45.67 | 45 | **45.33** |
| dive.down_mean_ticks | 24.44 | 20.70 | **22.57** |
| dive.duration_max_ticks | 68.33 | 67.33 | **67.83** |
| dive.duration_mean_ticks | 35.96 | 35.04 | **35.50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 22.62 | 11.11 | **16.87** |
| dive.live_ball_down.airborne_ticks_per_10min | 95 | 76.67 | **85.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 98 | 81 | **89.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12 | 10.67 | **11.33** |
| dive.live_ball_down_ticks | 110 | 91.67 | **100.8** |
| dive.live_ball_down_ticks_per_10min | 110 | 91.67 | **100.8** |
| dive.per_10min | 7.33 | 5.67 | **6.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.55 | 70.51 | **70.53** |
| excursion_mean_s | 0.42 | 0.30 | **0.36** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 2.67 | 4.67 | **3.67** |
| goals_conceded | 3.33 | 1.67 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.20 | 1.80 | **2.00** |
| hands.hold_mean_s | 1.67 | 1.44 | **1.55** |
| hands.holds | 2.67 | 4 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 4.21 | 3.82 | **4.01** |
| line_dist_max_m | 5.47 | 6.12 | **5.79** |
| line_dist_mean_m | 3.08 | 3.08 | **3.08** |
| parries | 1.67 | 1.33 | **1.50** |
| parry_central_rest_pct | 0 | 25 | **12.50** |
| pct_outside_6yd | 0.09 | 0.10 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 1.33 | **1.50** |
| rush_per_10min | 1.67 | 1.33 | **1.50** |
| saves | 3.67 | 4.67 | **4.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.05 | 9.54 | **9.30** |
| attacking.anchor_dist_m.forward | 12.70 | 13.09 | **12.90** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.15 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.40 | 16.28 | **15.84** |
| attacking.anchor_dist_shape_m.defender | 5.89 | 5.88 | **5.88** |
| attacking.anchor_dist_shape_m.forward | 10.13 | 10.71 | **10.42** |
| attacking.anchor_dist_shape_m.midfielder | 10.22 | 11.01 | **10.61** |
| attacking.bbox_area_m2 | 310.0 | 334.9 | **322.4** |
| attacking.bbox_depth_m | 18.90 | 19.09 | **18.99** |
| attacking.bbox_width_m | 15.84 | 17.02 | **16.43** |
| attacking.length_m | 18.90 | 19.09 | **18.99** |
| attacking.nearest_mate_mean_m | 10.20 | 10.51 | **10.36** |
| attacking.nearest_mate_p10_m | 3.86 | 3.84 | **3.85** |
| attacking.pct_of_open_play | 46.66 | 53.34 | **50** |
| attacking.stretch_m | 9.10 | 9.46 | **9.28** |
| attacking.width_m | 15.84 | 17.02 | **16.43** |
| defending.anchor_dist_m.defender | 8.07 | 8.19 | **8.13** |
| defending.anchor_dist_m.forward | 15.38 | 15.03 | **15.20** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.36 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.29 | 14.06 | **14.17** |
| defending.anchor_dist_shape_m.defender | 8.09 | 8.05 | **8.07** |
| defending.anchor_dist_shape_m.forward | 9.83 | 10.09 | **9.96** |
| defending.anchor_dist_shape_m.midfielder | 9.11 | 9.21 | **9.16** |
| defending.bbox_area_m2 | 258.4 | 260.2 | **259.3** |
| defending.bbox_depth_m | 15.64 | 15.63 | **15.63** |
| defending.bbox_width_m | 15.72 | 15.89 | **15.81** |
| defending.length_m | 15.64 | 15.63 | **15.63** |
| defending.line_x_std_m | 4.66 | 4.83 | **4.75** |
| defending.line_x_variance_m2 | 33.04 | 35.22 | **34.13** |
| defending.nearest_mate_mean_m | 9.43 | 9.34 | **9.39** |
| defending.nearest_mate_p10_m | 4.01 | 3.17 | **3.59** |
| defending.pct_of_open_play | 53.34 | 46.66 | **50** |
| defending.pct_outfield_behind_ball | 66.15 | 64.38 | **65.27** |
| defending.stretch_m | 8.10 | 8.22 | **8.16** |
| defending.swarm2_pct | 2.28 | 4.34 | **3.31** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 15.72 | 15.89 | **15.81** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.67 | 39 | **39.83** |
| counterpress_pct | 43.15 | 53.56 | **48.36** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.18 | **6.13** |
| forward_sprint_share_0_5s | 52.93 | 54.08 | **53.51** |
| forward_sprint_share_0_5s_7mps | 41.05 | 42.50 | **41.77** |
| forwards_staying_high_mean | 0.76 | 0.82 | **0.79** |
| in_shape_at_turnover_pct | 58.99 | 46.44 | **52.71** |
| mid_recovery_speed_mps_0_5s | 6.01 | 6.15 | **6.08** |
| mid_sprint_share_0_5s | 52.26 | 53.66 | **52.96** |
| mid_sprint_share_0_5s_7mps | 41.22 | 43.42 | **42.32** |
| outfield_stamina_end_permille | 980.1 | 959.1 | **969.6** |
| pct_outfield_behind_ball_at_3s | 66.38 | 61.41 | **63.89** |
| pct_outfield_behind_ball_at_6s | 71.19 | 62.87 | **67.03** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.59 | 19.72 | **19.16** |
| time_to_shape_s | 0.60 | 0.86 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.32 | 25.79 | **27.56** |
| time_to_shape_static_s | 0.55 | 0.87 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.04 | 21.78 | **20.91** |
| cluster_pct | 4.57 | 5.01 | **4.79** |
| depth_m | 19.08 | 19.06 | **19.07** |
| forward_options_mean | 0.23 | 0.21 | **0.22** |
| nearest_option_dist_m | 12.57 | 12.36 | **12.46** |
| open_options_mean | 1.10 | 1.23 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.29 | 66.47 | **62.88** |
| passes_completed_tracked | 156 | 202 | **179** |
| release_pass_completed_pct | 59.33 | 60.08 | **59.70** |
| releases_per_10min | 33 | 40.67 | **36.83** |
| run_abandon_per_10min | 0.67 | 0.33 | **0.50** |
| runs_in_behind_per_10min | 5.67 | 5.67 | **5.67** |
| ticks_with_le1_option_pct | 63.69 | 57.76 | **60.72** |
| width_m | 15.60 | 16.59 | **16.09** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.42 | 13.53 | **13.48** |
| accel_gt10_pct | 50.87 | 50.84 | **50.86** |
| accel_mean_mps2 | 13.30 | 13.43 | **13.36** |
| class_time_pct.0 | 12.31 | 13.28 | **12.80** |
| class_time_pct.1 | 9.42 | 9.16 | **9.29** |
| class_time_pct.2 | 60.23 | 60.17 | **60.20** |
| class_time_pct.3 | 18.04 | 17.39 | **17.71** |
| dspeed_max_mps_per_tick | 6.39 | 6.72 | **6.56** |
| heading_change_p95_deg_per_tick_gt3mps | 4.66 | 4.74 | **4.70** |
| heading_change_pct.0_10 | 97.79 | 97.84 | **97.81** |
| heading_change_pct.10_45 | 2.20 | 2.15 | **2.18** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.25 | 16.40 | **15.82** |
| lateral_accel_mean_mps2 | 8.75 | 9.01 | **8.88** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 107.4 | 118.3 | **112.9** |
| side_flips_by_class.0_share_pct | 38.36 | 41.78 | **40.07** |
| side_flips_by_class.1_per_player_min | 34.82 | 36.39 | **35.60** |
| side_flips_by_class.1_share_pct | 9.50 | 8.79 | **9.15** |
| side_flips_by_class.2_per_player_min | 23.99 | 25.32 | **24.65** |
| side_flips_by_class.2_share_pct | 41.80 | 40.45 | **41.12** |
| side_flips_by_class.3_per_player_min | 19.91 | 19.46 | **19.68** |
| side_flips_by_class.3_share_pct | 10.35 | 8.97 | **9.66** |
| side_flips_cause.desired_per_player_min | 14.83 | 17.81 | **16.32** |
| side_flips_cause.filter_per_player_min | 15.62 | 15.52 | **15.57** |
| side_flips_cause.limiter_per_player_min | 1.66 | 1.72 | **1.69** |
| side_flips_cause.sampler_per_player_min | 2.42 | 2.60 | **2.51** |
| side_flips_per_player_min | 34.53 | 37.65 | **36.09** |
| side_flips_schmitt_per_player_min | 46.48 | 47.86 | **47.17** |
| side_flips_speed_ge3_per_player_min | 43.69 | 47.99 | **45.84** |
| side_flips_speed_lt3_per_player_min | 15.63 | 15.88 | **15.76** |
| speed_oscillation_pct | 5.34 | 5.38 | **5.36** |
| turn_rate_mean_deg_per_s | 115.2 | 115.4 | **115.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.09 | 0.09 | **0.09** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p50_mps | 0.33 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 13.16 | 12.81 | **12.99** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 16.65 | 13.18 | **14.91** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.27 | 0.27 | **0.27** |
| teammate.depth_max_m | 0.00 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0.00 | 0.15 | **0.07** |
| teammate.events_per_min | 0.03 | 0.10 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.10 | **0.05** |
| teammate.ticks_per_min | 0.20 | 0.10 | **0.15** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4.50 | 4.50 | **4.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.97 | 14.97 | **14.97** |
| depth.mean_cm | 9.49 | 9.49 | **9.49** |
| depth.onset_closing_speed_mean_mps | 4.75 | 4.75 | **4.75** |
| depth.onset_closing_speed_shallow_mean_mps | 4.75 | 4.75 | **4.75** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.66 | 33.34 | **32.50** |
| dual_chaser_pct_of_loose | 19.96 | 19.78 | **19.87** |
| dual_chaser_ticks_per_min | 407.7 | 402.9 | **405.3** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.16 | **0.13** |
| engagers3_ticks_per_min | 0.83 | 1.30 | **1.07** |
| mark_steal_per_defender_min | 0.10 | 0.03 | **0.07** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.33 | 4.33 | **5.33** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 2.33 | 1.67 | **2** |
| headers_shot | 2.67 | 2 | **2.33** |
| jumps_gk | 6.67 | 6.33 | **6.50** |
| jumps_outfield | 12.33 | 11.33 | **11.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.99 | 15.63 | 31-46 |
| width_m | 16.43 | 15.81 | 35-48 |
| stretch_m | 9.28 | 8.16 | 7-16 |
| nearest_mate_mean_m | 10.36 | 9.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.85 | 3.59 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `7bff7a8a1d4ad1b5` | |
| 5 | `9e2d73d951875970` | |
| 6 | `505f751133ddb51e` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.75, shots_total = 22.33, ticks_simulated = 38832

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 4.67 | 1.67 | **3.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.05 | 86.49 | **85.27** |
| possession_pct | 52.98 | 47.02 | **50** |
| shots | 13 | 9.33 | **11.17** |
| shots_on_target | 6.33 | 4 | **5.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13 | 9.33 | **11.17** |
| goals_per_shot | 0.36 | 0.18 | **0.27** |
| mean_distance_m | 9.65 | 11.56 | **10.60** |
| outside_box_pct | 31.57 | 42.96 | **37.26** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 13.00 | 9.33 | **11.16** |
| sot_pct | 48.48 | 43.33 | **45.91** |
| xg | 3.26 | 1.92 | **2.59** |
| xg_per_10min | 3.26 | 1.92 | **2.59** |
| xg_per_shot | 0.26 | 0.20 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 217.9 | 137.3 | **177.6** |
| clearances_per_10min | 6.00 | 2.33 | **4.17** |
| completion.ground_pct | 91.34 | 84.75 | **88.05** |
| completion.lofted_pct | 39.66 | 55 | **47.33** |
| completion.switch_pct | 30.95 | 50 | **40.48** |
| completion.through_pct | 78.15 | 81.48 | **79.81** |
| completion_pct | 84.71 | 83.17 | **83.94** |
| forward_share_pct | 49.06 | 53.13 | **51.10** |
| ground_share_pct | 61.69 | 74.72 | **68.21** |
| intercepted_pct | 10.78 | 15.45 | **13.11** |
| lofted_share_pct | 4.59 | 2.64 | **3.62** |
| mean_length_m | 12.66 | 11.79 | **12.23** |
| restart_passes_per_10min | 10.33 | 14.99 | **12.66** |
| switch_share_pct | 2.42 | 0.52 | **1.47** |
| through_share_pct | 33.71 | 22.64 | **28.18** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 26.32 | **21.33** |
| interceptions_per_10min | 20.99 | 23.32 | **22.16** |
| tackle_attempts_per_10min | 39.65 | 9.00 | **24.32** |
| tackle_success_pct | 58.79 | 95.83 | **77.31** |
| tackles_won_per_10min | 23.32 | 8.66 | **15.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.37 | **0.35** |
| closing_down_median_s | 0.14 | 0.04 | **0.09** |
| closing_down_unpressed_pct | 42.45 | 55.72 | **49.08** |
| pressure_share_pct | 35.63 | 34.34 | **34.99** |
| receptions_per_10min | 162.9 | 238.6 | **200.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 21.67 | 15.20 | **18.43** |
| goals_within_10s_per_10min | 3.00 | 1.33 | **2.17** |
| high_turnovers_won_per_10min | 13.99 | 9.00 | **11.50** |
| shot_pct_of_high_turnovers | 28.89 | 38.19 | **33.54** |
| shots_within_10s_per_10min | 4.33 | 3.66 | **4.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0.33 | 0 | **0.17** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 1.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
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
| carrier_episodes_per_10min | 16.66 | 25.32 | **20.99** |
| controlled_player_episodes_per_10min | 70.64 | 77.97 | **74.31** |
| episodes_per_10min | 108.0 | 108.0 | **108.0** |
| initiated_per_10min | 63.98 | 43.98 | **53.98** |
| off_ball_episodes_per_10min | 65.97 | 65.97 | **65.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 8.33 | 41.67 | **25** |
| catches | 0.33 | 1.33 | **0.83** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 3.33 | 5.33 | **4.33** |
| dive.down_max_ticks | 32 | 45.33 | **38.67** |
| dive.down_mean_ticks | 25.12 | 24.31 | **24.72** |
| dive.duration_max_ticks | 53.67 | 67.33 | **60.50** |
| dive.duration_mean_ticks | 44.47 | 34.04 | **39.25** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 19.17 | **12.92** |
| dive.live_ball_down.airborne_ticks_per_10min | 62.64 | 43.98 | **53.31** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 73.64 | 50.31 | **61.97** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.33 | 2.00 | **3.66** |
| dive.live_ball_down_ticks | 79 | 52.33 | **65.67** |
| dive.live_ball_down_ticks_per_10min | 78.96 | 52.31 | **65.64** |
| dive.per_10min | 3.33 | 5.33 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 85.02 | 66.84 | **75.93** |
| excursion_mean_s | 0 | 0.22 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.67 | 2 | **1.83** |
| goals_conceded | 1.67 | 4.67 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 2.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.53 | 1.27 | **0.90** |
| hands.hold_mean_s | 0.69 | 1.47 | **1.08** |
| hands.holds | 1 | 1.67 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 2.53 | 3.38 | **2.96** |
| line_dist_max_m | 5.07 | 5.56 | **5.31** |
| line_dist_mean_m | 3.08 | 3.07 | **3.07** |
| parries | 2.67 | 1 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.04 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.67 | **0.33** |
| rush_per_10min | 0 | 0.67 | **0.33** |
| saves | 3.33 | 2.67 | **3** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.47 | 9.81 | **9.64** |
| attacking.anchor_dist_m.forward | 12.26 | 13.85 | **13.05** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.16 | **1.14** |
| attacking.anchor_dist_m.midfielder | 14.93 | 15.13 | **15.03** |
| attacking.anchor_dist_shape_m.defender | 5.41 | 6.17 | **5.79** |
| attacking.anchor_dist_shape_m.forward | 9.60 | 10.24 | **9.92** |
| attacking.anchor_dist_shape_m.midfielder | 8.86 | 9.57 | **9.22** |
| attacking.bbox_area_m2 | 353.4 | 306.9 | **330.1** |
| attacking.bbox_depth_m | 19.75 | 18.43 | **19.09** |
| attacking.bbox_width_m | 17.53 | 16.36 | **16.94** |
| attacking.length_m | 19.75 | 18.43 | **19.09** |
| attacking.nearest_mate_mean_m | 11.10 | 10.19 | **10.65** |
| attacking.nearest_mate_p10_m | 4.12 | 4.08 | **4.10** |
| attacking.pct_of_open_play | 54.23 | 45.77 | **50** |
| attacking.stretch_m | 9.81 | 9.11 | **9.46** |
| attacking.width_m | 17.53 | 16.36 | **16.94** |
| defending.anchor_dist_m.defender | 8.29 | 8.26 | **8.27** |
| defending.anchor_dist_m.forward | 15.16 | 15.87 | **15.52** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.34 | **1.35** |
| defending.anchor_dist_m.midfielder | 13.67 | 12.66 | **13.17** |
| defending.anchor_dist_shape_m.defender | 7.89 | 8.37 | **8.13** |
| defending.anchor_dist_shape_m.forward | 9.93 | 9.60 | **9.76** |
| defending.anchor_dist_shape_m.midfielder | 7.94 | 6.84 | **7.39** |
| defending.bbox_area_m2 | 311.4 | 240.5 | **275.9** |
| defending.bbox_depth_m | 16.77 | 14.38 | **15.57** |
| defending.bbox_width_m | 17.19 | 16.56 | **16.87** |
| defending.length_m | 16.77 | 14.38 | **15.57** |
| defending.line_x_std_m | 5.33 | 3.95 | **4.64** |
| defending.line_x_variance_m2 | 41.90 | 23.26 | **32.58** |
| defending.nearest_mate_mean_m | 10.11 | 9.46 | **9.79** |
| defending.nearest_mate_p10_m | 3.22 | 4.77 | **3.99** |
| defending.pct_of_open_play | 45.77 | 54.23 | **50** |
| defending.pct_outfield_behind_ball | 62.08 | 67.52 | **64.80** |
| defending.stretch_m | 8.86 | 7.96 | **8.41** |
| defending.swarm2_pct | 3.78 | 0.51 | **2.15** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 17.19 | 16.56 | **16.87** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.99 | 40.99 | **34.99** |
| counterpress_pct | 62.00 | 33.21 | **47.61** |
| forward_recovery_speed_mps_0_5s | 6.28 | 5.64 | **5.96** |
| forward_sprint_share_0_5s | 55.86 | 44.65 | **50.26** |
| forward_sprint_share_0_5s_7mps | 45.73 | 33.37 | **39.55** |
| forwards_staying_high_mean | 0.86 | 0.88 | **0.87** |
| in_shape_at_turnover_pct | 44.32 | 45.32 | **44.82** |
| mid_recovery_speed_mps_0_5s | 6.23 | 5.69 | **5.96** |
| mid_sprint_share_0_5s | 56.33 | 46.48 | **51.40** |
| mid_sprint_share_0_5s_7mps | 45.45 | 35.31 | **40.38** |
| outfield_stamina_end_permille | 941.2 | 995.4 | **968.3** |
| pct_outfield_behind_ball_at_3s | 60.48 | 70.50 | **65.49** |
| pct_outfield_behind_ball_at_6s | 60.30 | 57.75 | **59.03** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.52 | 15.51 | **17.51** |
| time_to_shape_s | 0.88 | 0.77 | **0.82** |
| time_to_shape_static_capped_pct | 0 | 1.04 | **0.52** |
| time_to_shape_static_excluded_pct | 25.31 | 25.27 | **25.29** |
| time_to_shape_static_s | 0.87 | 0.95 | **0.91** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.45 | 20.52 | **21.98** |
| cluster_pct | 2.61 | 3.34 | **2.97** |
| depth_m | 19.82 | 18.65 | **19.24** |
| forward_options_mean | 0.25 | 0.17 | **0.21** |
| nearest_option_dist_m | 12.75 | 12.56 | **12.66** |
| open_options_mean | 1.26 | 1.11 | **1.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.70 | 66.20 | **69.45** |
| passes_completed_tracked | 184.3 | 112.3 | **148.3** |
| release_pass_completed_pct | 61.62 | 73.13 | **67.38** |
| releases_per_10min | 39.65 | 8.33 | **23.99** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 6.33 | 3.33 | **4.83** |
| ticks_with_le1_option_pct | 56.15 | 63.21 | **59.68** |
| width_m | 17.46 | 16.60 | **17.03** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.67 | 12.58 | **12.63** |
| accel_gt10_pct | 47.69 | 46.73 | **47.21** |
| accel_mean_mps2 | 12.62 | 12.50 | **12.56** |
| class_time_pct.0 | 13.14 | 11.48 | **12.31** |
| class_time_pct.1 | 8.86 | 9.01 | **8.94** |
| class_time_pct.2 | 60.84 | 59.29 | **60.07** |
| class_time_pct.3 | 17.15 | 20.22 | **18.69** |
| dspeed_max_mps_per_tick | 6.77 | 6.44 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.56 | **4.57** |
| heading_change_pct.0_10 | 97.88 | 97.93 | **97.91** |
| heading_change_pct.10_45 | 2.11 | 2.06 | **2.08** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 13.99 | 11.63 | **12.81** |
| lateral_accel_mean_mps2 | 8.59 | 8.11 | **8.35** |
| reversals_per_player_min | 0.03 | 0 | **0.02** |
| side_flips_by_class.0_per_player_min | 114.2 | 87.86 | **101.0** |
| side_flips_by_class.0_share_pct | 44.31 | 36.08 | **40.20** |
| side_flips_by_class.1_per_player_min | 31.64 | 29.44 | **30.54** |
| side_flips_by_class.1_share_pct | 8.28 | 9.52 | **8.90** |
| side_flips_by_class.2_per_player_min | 21.38 | 20.16 | **20.77** |
| side_flips_by_class.2_share_pct | 38.49 | 43.00 | **40.75** |
| side_flips_by_class.3_per_player_min | 17.55 | 15.60 | **16.57** |
| side_flips_by_class.3_share_pct | 8.92 | 11.40 | **10.16** |
| side_flips_cause.desired_per_player_min | 15.84 | 11.42 | **13.63** |
| side_flips_cause.filter_per_player_min | 14.41 | 13.92 | **14.17** |
| side_flips_cause.limiter_per_player_min | 1.46 | 0.99 | **1.23** |
| side_flips_cause.sampler_per_player_min | 2.09 | 1.51 | **1.80** |
| side_flips_per_player_min | 33.80 | 27.85 | **30.83** |
| side_flips_schmitt_per_player_min | 43.96 | 42.30 | **43.13** |
| side_flips_speed_ge3_per_player_min | 45.02 | 35.32 | **40.17** |
| side_flips_speed_lt3_per_player_min | 12.04 | 13.38 | **12.71** |
| speed_oscillation_pct | 5.00 | 5.22 | **5.11** |
| turn_rate_mean_deg_per_s | 111.3 | 109.0 | **110.2** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 12.10 | 12.41 | **12.26** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 12.80 | 13.10 | **12.95** |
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
| cruise_over72_pct | 33.09 | 29.03 | **31.06** |
| dual_chaser_pct_of_loose | 17.37 | 15.53 | **16.45** |
| dual_chaser_ticks_per_min | 346.8 | 309.7 | **328.3** |
| engagers3_pct_of_carrier_ticks | 0.20 | 0 | **0.10** |
| engagers3_ticks_per_min | 1.50 | 0 | **0.75** |
| mark_steal_per_defender_min | 0.08 | 0.18 | **0.13** |
| max_simultaneous_chasers | 4 | 3.33 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 4.67 | **4.17** |
| headers_clear | 0.67 | 2.33 | **1.50** |
| headers_pass | 2.33 | 1 | **1.67** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 3.33 | 4.67 | **4** |
| jumps_outfield | 11 | 9.67 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.09 | 15.57 | 31-46 |
| width_m | 16.94 | 16.87 | 35-48 |
| stretch_m | 9.46 | 8.41 | 7-16 |
| nearest_mate_mean_m | 10.65 | 9.79 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.10 | 3.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `5964e3a8626138cb` | |
| 5 | `8513b925ab7c26d5` | |
| 6 | `1cf9984ca970547b` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.03, shots_total = 24.67, ticks_simulated = 39137.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2 | **1.17** |
| goals | 1.33 | 6 | **3.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 90.38 | 85.84 | **88.11** |
| possession_pct | 44.75 | 55.25 | **50** |
| shots | 7.67 | 17 | **12.33** |
| shots_on_target | 3 | 9.67 | **6.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.67 | 17 | **12.33** |
| goals_per_shot | 0.15 | 0.37 | **0.26** |
| mean_distance_m | 11.66 | 10.36 | **11.01** |
| outside_box_pct | 63.49 | 35.08 | **49.29** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 7.66 | 16.99 | **12.33** |
| sot_pct | 36.51 | 56.13 | **46.32** |
| xg | 1.79 | 3.66 | **2.73** |
| xg_per_10min | 1.79 | 3.66 | **2.72** |
| xg_per_shot | 0.23 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 120.0 | 247.6 | **183.8** |
| clearances_per_10min | 0.33 | 1.67 | **1.00** |
| completion.ground_pct | 88.82 | 92.76 | **90.79** |
| completion.lofted_pct | 43.33 | 59.84 | **51.58** |
| completion.switch_pct | 16.67 | 69.19 | **42.93** |
| completion.through_pct | 83.44 | 80.63 | **82.04** |
| completion_pct | 86.24 | 88.05 | **87.14** |
| forward_share_pct | 61.44 | 46.35 | **53.89** |
| ground_share_pct | 73.45 | 67.40 | **70.43** |
| intercepted_pct | 12.08 | 7.20 | **9.64** |
| lofted_share_pct | 3.00 | 3.79 | **3.40** |
| mean_length_m | 12.06 | 12.38 | **12.22** |
| restart_passes_per_10min | 16.66 | 9.00 | **12.83** |
| switch_share_pct | 1.09 | 2.62 | **1.86** |
| through_share_pct | 23.54 | 28.81 | **26.18** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 11.66 | **16.50** |
| interceptions_per_10min | 18.00 | 14.33 | **16.16** |
| tackle_attempts_per_10min | 9.33 | 38.32 | **23.83** |
| tackle_success_pct | 100 | 78.27 | **89.13** |
| tackles_won_per_10min | 9.33 | 29.66 | **19.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.38 | **0.36** |
| closing_down_median_s | 0.02 | 0.18 | **0.10** |
| closing_down_unpressed_pct | 56.43 | 40.98 | **48.70** |
| pressure_share_pct | 30.85 | 38.38 | **34.62** |
| receptions_per_10min | 267.9 | 150.6 | **209.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.69 | 9.09 | **11.39** |
| goals_within_10s_per_10min | 1.00 | 1.00 | **1.00** |
| high_turnovers_won_per_10min | 7.00 | 12.33 | **9.66** |
| shot_pct_of_high_turnovers | 31.55 | 33.13 | **32.34** |
| shots_within_10s_per_10min | 2.33 | 4.66 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 0.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2 | **1.17** |
| fouls.challenge_per_10min | 0.33 | 2.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2.00 | **1.17** |
| fouls_per_yellow | NaN | 4 | **4** |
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
| carrier_episodes_per_10min | 26.99 | 19.66 | **23.33** |
| controlled_player_episodes_per_10min | 88.31 | 75.64 | **81.97** |
| episodes_per_10min | 123.3 | 123.3 | **123.3** |
| initiated_per_10min | 51.65 | 71.64 | **61.65** |
| off_ball_episodes_per_10min | 76.64 | 76.64 | **76.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 26.67 | 16.67 | **21.67** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 9 | 2.67 | **5.83** |
| dive.down_max_ticks | 43 | 30 | **36.50** |
| dive.down_mean_ticks | 24.18 | 23.78 | **23.98** |
| dive.duration_max_ticks | 61.33 | 40.67 | **51** |
| dive.duration_mean_ticks | 34.67 | 33.22 | **33.95** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 39.68 | 11.11 | **25.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 96.96 | 24.66 | **60.81** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 104.3 | 25.32 | **64.81** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.33 | 3.00 | **8.16** |
| dive.live_ball_down_ticks | 117.7 | 28.33 | **73** |
| dive.live_ball_down_ticks_per_10min | 117.6 | 28.32 | **72.97** |
| dive.per_10min | 9.00 | 2.67 | **5.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.40 | 63.67 | **66.54** |
| excursion_mean_s | 0.24 | 0 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 0.33 | **1.17** |
| goals_conceded | 6 | 1.33 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 4.67 | 0.67 | **2.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.16 | 0.57 | **0.86** |
| hands.hold_mean_s | 1.15 | 1.70 | **1.42** |
| hands.holds | 1.67 | 0.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 3.11 | 1.47 | **2.29** |
| line_dist_max_m | 5.68 | 5.14 | **5.41** |
| line_dist_mean_m | 3.05 | 3.14 | **3.09** |
| parries | 3 | 1.33 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.04 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1.00 | 0 | **0.50** |
| saves | 4.67 | 1.67 | **3.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.08 | 9.69 | **9.38** |
| attacking.anchor_dist_m.forward | 13.18 | 11.49 | **12.34** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.08 | **1.11** |
| attacking.anchor_dist_m.midfielder | 13.40 | 15.90 | **14.65** |
| attacking.anchor_dist_shape_m.defender | 5.92 | 5.13 | **5.53** |
| attacking.anchor_dist_shape_m.forward | 8.96 | 9.12 | **9.04** |
| attacking.anchor_dist_shape_m.midfielder | 8.18 | 9.56 | **8.87** |
| attacking.bbox_area_m2 | 304.5 | 369.7 | **337.1** |
| attacking.bbox_depth_m | 19.00 | 20.14 | **19.57** |
| attacking.bbox_width_m | 15.88 | 18.09 | **16.99** |
| attacking.length_m | 19.00 | 20.14 | **19.57** |
| attacking.nearest_mate_mean_m | 10.29 | 11.23 | **10.76** |
| attacking.nearest_mate_p10_m | 4.05 | 4.11 | **4.08** |
| attacking.pct_of_open_play | 44.04 | 55.96 | **50** |
| attacking.stretch_m | 9.13 | 10.00 | **9.56** |
| attacking.width_m | 15.88 | 18.09 | **16.99** |
| defending.anchor_dist_m.defender | 8.06 | 8.80 | **8.43** |
| defending.anchor_dist_m.forward | 16.33 | 14.28 | **15.30** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.27 | **1.31** |
| defending.anchor_dist_m.midfielder | 12.27 | 13.66 | **12.96** |
| defending.anchor_dist_shape_m.defender | 8.19 | 7.73 | **7.96** |
| defending.anchor_dist_shape_m.forward | 9.33 | 9.64 | **9.48** |
| defending.anchor_dist_shape_m.midfielder | 5.98 | 8.55 | **7.27** |
| defending.bbox_area_m2 | 232.8 | 317.5 | **275.1** |
| defending.bbox_depth_m | 14.09 | 16.63 | **15.36** |
| defending.bbox_width_m | 16.33 | 17.79 | **17.06** |
| defending.length_m | 14.09 | 16.63 | **15.36** |
| defending.line_x_std_m | 3.78 | 5.33 | **4.56** |
| defending.line_x_variance_m2 | 20.43 | 40.77 | **30.60** |
| defending.nearest_mate_mean_m | 9.35 | 10.34 | **9.84** |
| defending.nearest_mate_p10_m | 4.80 | 3.21 | **4.00** |
| defending.pct_of_open_play | 55.96 | 44.04 | **50** |
| defending.pct_outfield_behind_ball | 65.92 | 65.31 | **65.62** |
| defending.stretch_m | 7.82 | 8.93 | **8.38** |
| defending.swarm2_pct | 0.19 | 6.35 | **3.27** |
| defending.swarm3_pct | 0 | 0.01 | **0.01** |
| defending.width_m | 16.33 | 17.79 | **17.06** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.99 | 27.99 | **33.49** |
| counterpress_pct | 30.68 | 61.53 | **46.11** |
| forward_recovery_speed_mps_0_5s | 5.49 | 6.44 | **5.97** |
| forward_sprint_share_0_5s | 42.66 | 59.62 | **51.14** |
| forward_sprint_share_0_5s_7mps | 31.51 | 46.72 | **39.11** |
| forwards_staying_high_mean | 0.85 | 0.62 | **0.73** |
| in_shape_at_turnover_pct | 38.66 | 45.67 | **42.16** |
| mid_recovery_speed_mps_0_5s | 5.65 | 6.33 | **5.99** |
| mid_sprint_share_0_5s | 45.06 | 57.13 | **51.10** |
| mid_sprint_share_0_5s_7mps | 34.29 | 46.76 | **40.53** |
| outfield_stamina_end_permille | 991.2 | 975.8 | **983.5** |
| pct_outfield_behind_ball_at_3s | 65.24 | 64.53 | **64.88** |
| pct_outfield_behind_ball_at_6s | 63.09 | 75.69 | **69.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.86 | 16.60 | **14.23** |
| time_to_shape_s | 0.77 | 0.89 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.44 | 29.51 | **27.47** |
| time_to_shape_static_s | 0.90 | 0.64 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.24 | 25.39 | **22.81** |
| cluster_pct | 2.89 | 3.06 | **2.97** |
| depth_m | 19.69 | 20.04 | **19.86** |
| forward_options_mean | 0.23 | 0.23 | **0.23** |
| nearest_option_dist_m | 12.65 | 12.79 | **12.72** |
| open_options_mean | 1.09 | 1.34 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.94 | 71.26 | **68.60** |
| passes_completed_tracked | 101.3 | 217.3 | **159.3** |
| release_pass_completed_pct | 65.83 | 60.72 | **63.28** |
| releases_per_10min | 7.33 | 44.66 | **25.99** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 7.00 | **5.17** |
| ticks_with_le1_option_pct | 63.29 | 50.82 | **57.05** |
| width_m | 16.40 | 18.28 | **17.34** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.51 | 12.69 | **12.60** |
| accel_gt10_pct | 46.85 | 47.40 | **47.12** |
| accel_mean_mps2 | 12.39 | 12.63 | **12.51** |
| class_time_pct.0 | 11.06 | 13.15 | **12.10** |
| class_time_pct.1 | 9.41 | 8.39 | **8.90** |
| class_time_pct.2 | 59.47 | 60.31 | **59.89** |
| class_time_pct.3 | 20.06 | 18.15 | **19.10** |
| dspeed_max_mps_per_tick | 6.39 | 6.91 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 4.52 | 4.65 | **4.58** |
| heading_change_pct.0_10 | 97.88 | 97.87 | **97.87** |
| heading_change_pct.10_45 | 2.11 | 2.12 | **2.12** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.42 | 14.09 | **12.76** |
| lateral_accel_mean_mps2 | 7.92 | 8.57 | **8.25** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 84.57 | 114.1 | **99.33** |
| side_flips_by_class.0_share_pct | 33.85 | 45.68 | **39.76** |
| side_flips_by_class.1_per_player_min | 28.04 | 27.30 | **27.67** |
| side_flips_by_class.1_share_pct | 9.65 | 6.99 | **8.32** |
| side_flips_by_class.2_per_player_min | 20.34 | 20.70 | **20.52** |
| side_flips_by_class.2_share_pct | 43.76 | 38.05 | **40.90** |
| side_flips_by_class.3_per_player_min | 17.60 | 16.75 | **17.17** |
| side_flips_by_class.3_share_pct | 12.75 | 9.28 | **11.01** |
| side_flips_cause.desired_per_player_min | 10.67 | 15.91 | **13.29** |
| side_flips_cause.filter_per_player_min | 13.81 | 13.08 | **13.45** |
| side_flips_cause.limiter_per_player_min | 1.27 | 1.61 | **1.44** |
| side_flips_cause.sampler_per_player_min | 1.88 | 2.23 | **2.05** |
| side_flips_per_player_min | 27.64 | 32.83 | **30.24** |
| side_flips_schmitt_per_player_min | 42.50 | 43.55 | **43.03** |
| side_flips_speed_ge3_per_player_min | 34.00 | 43.59 | **38.80** |
| side_flips_speed_lt3_per_player_min | 15.04 | 12.00 | **13.52** |
| speed_oscillation_pct | 5.23 | 5.04 | **5.14** |
| turn_rate_mean_deg_per_s | 108.9 | 110.5 | **109.7** |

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
| correction_vel_corrected_p50_mps | 0.43 | 0.41 | **0.42** |
| correction_vel_corrected_p99_mps | 12.94 | 12.34 | **12.64** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.63 | 12.70 | **13.16** |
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
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.75 | 31.60 | **30.17** |
| dual_chaser_pct_of_loose | 17.34 | 16.55 | **16.95** |
| dual_chaser_ticks_per_min | 336.8 | 321.3 | **329.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0.24 | **0.12** |
| engagers3_ticks_per_min | 0 | 1.77 | **0.88** |
| mark_steal_per_defender_min | 0.18 | 0 | **0.09** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 3.67 | **4.33** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 3.67 | 1.67 | **2.67** |
| headers_shot | 0.33 | 2 | **1.17** |
| jumps_gk | 8.33 | 3 | **5.67** |
| jumps_outfield | 10.33 | 8.33 | **9.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.57 | 15.36 | 31-46 |
| width_m | 16.99 | 17.06 | 35-48 |
| stretch_m | 9.56 | 8.38 | 7-16 |
| nearest_mate_mean_m | 10.76 | 9.84 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.08 | 4.00 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `3b4c0598c641dfa4` | |
| 5 | `59a99009640915cf` | |
| 6 | `8c92a195d6062b81` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.83, shots_total = 11.67, ticks_simulated = 37573.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 2 | 1.33 | **1.67** |
| offsides | 0.67 | 0 | **0.33** |
| passes_completed_pct | 79.43 | 83.71 | **81.57** |
| possession_pct | 46.58 | 53.42 | **50** |
| shots | 7 | 4.67 | **5.83** |
| shots_on_target | 3.67 | 2.33 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 4.67 | **5.83** |
| goals_per_shot | 0.33 | 0.26 | **0.29** |
| mean_distance_m | 9.54 | 14.17 | **11.85** |
| outside_box_pct | 0 | 26.98 | **13.49** |
| penalties | 0 | 0 | **0** |
| per_10min | 7 | 4.67 | **5.83** |
| sot_pct | 53.33 | 50.40 | **51.87** |
| xg | 2.02 | 0.70 | **1.36** |
| xg_per_10min | 2.02 | 0.70 | **1.36** |
| xg_per_shot | 0.31 | 0.15 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 139.3 | 137.7 | **138.5** |
| clearances_per_10min | 7.33 | 3.67 | **5.50** |
| completion.ground_pct | 94.68 | 88.68 | **91.68** |
| completion.lofted_pct | 40.53 | 34.73 | **37.63** |
| completion.switch_pct | 50 | NaN | **50** |
| completion.through_pct | 89.07 | 81.98 | **85.53** |
| completion_pct | 77.78 | 79.35 | **78.56** |
| forward_share_pct | 66.68 | 63.85 | **65.27** |
| ground_share_pct | 41.04 | 61.68 | **51.36** |
| intercepted_pct | 17.98 | 18.22 | **18.10** |
| lofted_share_pct | 26.60 | 14.98 | **20.79** |
| mean_length_m | 15.91 | 14.98 | **15.44** |
| restart_passes_per_10min | 7 | 7.67 | **7.33** |
| switch_share_pct | 0.47 | 0 | **0.23** |
| through_share_pct | 32.36 | 23.34 | **27.85** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 23.33 | **20.50** |
| interceptions_per_10min | 25 | 25 | **25** |
| tackle_attempts_per_10min | 13.33 | 4.33 | **8.83** |
| tackle_success_pct | 35.06 | 93.33 | **64.20** |
| tackles_won_per_10min | 5.33 | 4 | **4.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.42 | **0.43** |
| closing_down_median_s | 0.14 | 0.07 | **0.11** |
| closing_down_unpressed_pct | 50.84 | 53.20 | **52.02** |
| pressure_share_pct | 32.83 | 30.60 | **31.71** |
| receptions_per_10min | 147.7 | 151.7 | **149.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.47 | 0 | **4.23** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 7.33 | 6 | **6.67** |
| shot_pct_of_high_turnovers | 27.25 | 0 | **13.62** |
| shots_within_10s_per_10min | 2.33 | 0 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.67 | **1.17** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 0 | **0.50** |
| yellow_cards_per_10min | 1 | 0 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11 | 8.33 | **9.67** |
| controlled_player_episodes_per_10min | 84 | 82 | **83** |
| episodes_per_10min | 109 | 109 | **109** |
| initiated_per_10min | 56.33 | 52.67 | **54.50** |
| off_ball_episodes_per_10min | 89.67 | 89.67 | **89.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 44.44 | **36.11** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 2.33 | 2.33 | **2.33** |
| dive.down_max_ticks | 22.33 | 26 | **24.17** |
| dive.down_mean_ticks | 14.92 | 28.83 | **21.88** |
| dive.duration_max_ticks | 33 | 39.33 | **36.17** |
| dive.duration_mean_ticks | 25 | 45.04 | **35.02** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 0 | **4.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 37.33 | 31.67 | **34.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39 | 35.67 | **37.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 0 | **3.67** |
| dive.live_ball_down_ticks | 46.33 | 35.67 | **41** |
| dive.live_ball_down_ticks_per_10min | 46.33 | 35.67 | **41** |
| dive.per_10min | 2.33 | 2.33 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.33 | 77.04 | **62.69** |
| excursion_mean_s | 0.89 | 1.08 | **0.99** |
| excursions_gt1s_per_10min | 3 | 2.33 | **2.67** |
| gathers | 1 | 2 | **1.50** |
| goals_conceded | 1.33 | 2 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.76 | 1.23 | **1.00** |
| hands.hold_mean_s | 1.14 | 1.15 | **1.15** |
| hands.holds | 0.67 | 1.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.39 | 2.69 | **2.54** |
| line_dist_max_m | 9.49 | 7.85 | **8.67** |
| line_dist_mean_m | 4.52 | 4.52 | **4.52** |
| parries | 1.33 | 1 | **1.17** |
| parry_central_rest_pct | 16.67 | 0 | **8.33** |
| pct_outside_6yd | 1.20 | 0.67 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8 | 4 | **6** |
| rush_per_10min | 8 | 4 | **6** |
| saves | 2 | 2 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.67 | 21.31 | **20.49** |
| attacking.anchor_dist_m.forward | 23.22 | 22.88 | **23.05** |
| attacking.anchor_dist_m.goalkeeper | 2.19 | 2.25 | **2.22** |
| attacking.anchor_dist_m.midfielder | 17.66 | 18.06 | **17.86** |
| attacking.anchor_dist_shape_m.defender | 15.37 | 16.14 | **15.75** |
| attacking.anchor_dist_shape_m.forward | 16.59 | 16.92 | **16.76** |
| attacking.anchor_dist_shape_m.midfielder | 11.01 | 10.74 | **10.87** |
| attacking.bbox_area_m2 | 1902.5 | 1871.2 | **1886.8** |
| attacking.bbox_depth_m | 41.86 | 40.18 | **41.02** |
| attacking.bbox_width_m | 44.32 | 44.86 | **44.59** |
| attacking.length_m | 41.86 | 40.18 | **41.02** |
| attacking.nearest_mate_mean_m | 12.16 | 11.95 | **12.05** |
| attacking.nearest_mate_p10_m | 6.13 | 5.82 | **5.97** |
| attacking.pct_of_open_play | 47.43 | 52.57 | **50** |
| attacking.stretch_m | 19.27 | 18.99 | **19.13** |
| attacking.width_m | 44.32 | 44.86 | **44.59** |
| defending.anchor_dist_m.defender | 18.13 | 19.37 | **18.75** |
| defending.anchor_dist_m.forward | 27.24 | 26.46 | **26.85** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.51 | **2.49** |
| defending.anchor_dist_m.midfielder | 18.15 | 18.45 | **18.30** |
| defending.anchor_dist_shape_m.defender | 16.44 | 16.66 | **16.55** |
| defending.anchor_dist_shape_m.forward | 18.22 | 18.76 | **18.49** |
| defending.anchor_dist_shape_m.midfielder | 10.44 | 10.35 | **10.39** |
| defending.bbox_area_m2 | 1481.2 | 1370.4 | **1425.8** |
| defending.bbox_depth_m | 37.31 | 35.04 | **36.18** |
| defending.bbox_width_m | 37.91 | 37.24 | **37.58** |
| defending.length_m | 37.31 | 35.04 | **36.18** |
| defending.line_x_std_m | 5.40 | 4.62 | **5.01** |
| defending.line_x_variance_m2 | 54.36 | 40.96 | **47.66** |
| defending.nearest_mate_mean_m | 10.91 | 10.38 | **10.64** |
| defending.nearest_mate_p10_m | 6.00 | 5.83 | **5.92** |
| defending.pct_of_open_play | 52.57 | 47.43 | **50** |
| defending.pct_outfield_behind_ball | 70.29 | 71.98 | **71.14** |
| defending.stretch_m | 16.72 | 16.00 | **16.36** |
| defending.swarm2_pct | 0 | 0.04 | **0.02** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.91 | 37.24 | **37.58** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 15.67 | 22.67 | **19.17** |
| counterpress_pct | 36.17 | 41.11 | **38.64** |
| forward_recovery_speed_mps_0_5s | 7.17 | 7.07 | **7.12** |
| forward_sprint_share_0_5s | 69.26 | 67.74 | **68.50** |
| forward_sprint_share_0_5s_7mps | 61.07 | 59.37 | **60.22** |
| forwards_staying_high_mean | 1.62 | 1.33 | **1.47** |
| in_shape_at_turnover_pct | 47.75 | 44.49 | **46.12** |
| mid_recovery_speed_mps_0_5s | 6.15 | 6.14 | **6.14** |
| mid_sprint_share_0_5s | 56.54 | 54.60 | **55.57** |
| mid_sprint_share_0_5s_7mps | 44.39 | 42.94 | **43.66** |
| outfield_stamina_end_permille | 926.7 | 911.9 | **919.3** |
| pct_outfield_behind_ball_at_3s | 73.17 | 75.45 | **74.31** |
| pct_outfield_behind_ball_at_6s | 75.54 | 80.38 | **77.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.15 | 7.38 | **9.76** |
| time_to_shape_s | 1.23 | 1.39 | **1.31** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.92 | 20.75 | **19.34** |
| time_to_shape_static_s | 0.82 | 1.16 | **0.99** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.74 | 20.09 | **18.91** |
| cluster_pct | 4.84 | 2.21 | **3.53** |
| depth_m | 41.47 | 40.39 | **40.93** |
| forward_options_mean | 0.65 | 0.53 | **0.59** |
| nearest_option_dist_m | 13.13 | 13.14 | **13.14** |
| open_options_mean | 3.08 | 2.92 | **3.00** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.25 | 65.23 | **64.74** |
| passes_completed_tracked | 110.7 | 107.7 | **109.2** |
| release_pass_completed_pct | 44.44 | 0 | **22.22** |
| releases_per_10min | 4 | 3.33 | **3.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1 | **0.83** |
| ticks_with_le1_option_pct | 32.48 | 32.67 | **32.57** |
| width_m | 43.93 | 45.69 | **44.81** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.76 | 9.70 | **9.73** |
| accel_gt10_pct | 33.91 | 33.76 | **33.84** |
| accel_mean_mps2 | 9.75 | 9.69 | **9.72** |
| class_time_pct.0 | 5.67 | 6.01 | **5.84** |
| class_time_pct.1 | 3.20 | 3.00 | **3.10** |
| class_time_pct.2 | 68.84 | 69.92 | **69.38** |
| class_time_pct.3 | 22.30 | 21.07 | **21.68** |
| dspeed_max_mps_per_tick | 6.76 | 6.77 | **6.77** |
| heading_change_p95_deg_per_tick_gt3mps | 3.78 | 3.69 | **3.74** |
| heading_change_pct.0_10 | 98.64 | 98.70 | **98.67** |
| heading_change_pct.10_45 | 1.36 | 1.29 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.57 | 5.01 | **5.29** |
| lateral_accel_mean_mps2 | 5.81 | 5.86 | **5.83** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 94.32 | 86.90 | **90.61** |
| side_flips_by_class.0_share_pct | 38.74 | 39.22 | **38.98** |
| side_flips_by_class.1_per_player_min | 22.55 | 25.51 | **24.03** |
| side_flips_by_class.1_share_pct | 5.21 | 5.69 | **5.45** |
| side_flips_by_class.2_per_player_min | 8.96 | 8.48 | **8.72** |
| side_flips_by_class.2_share_pct | 44.75 | 44.49 | **44.62** |
| side_flips_by_class.3_per_player_min | 6.98 | 6.69 | **6.84** |
| side_flips_by_class.3_share_pct | 11.30 | 10.60 | **10.95** |
| side_flips_cause.desired_per_player_min | 5.47 | 5.41 | **5.44** |
| side_flips_cause.filter_per_player_min | 7.06 | 6.79 | **6.93** |
| side_flips_cause.limiter_per_player_min | 0.64 | 0.57 | **0.60** |
| side_flips_cause.sampler_per_player_min | 0.62 | 0.54 | **0.58** |
| side_flips_per_player_min | 13.79 | 13.31 | **13.55** |
| side_flips_schmitt_per_player_min | 31.31 | 31.89 | **31.60** |
| side_flips_speed_ge3_per_player_min | 16.29 | 15.74 | **16.02** |
| side_flips_speed_lt3_per_player_min | 7.58 | 6.76 | **7.17** |
| speed_oscillation_pct | 3.50 | 3.50 | **3.50** |
| turn_rate_mean_deg_per_s | 79.81 | 79.30 | **79.56** |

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
| correction_vel_corrected_p99_mps | 9.89 | 9.33 | **9.61** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 11.53 | 11.57 | **11.55** |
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
| cruise_over72_pct | 34.76 | 36.04 | **35.40** |
| dual_chaser_pct_of_loose | 14.41 | 17.13 | **15.77** |
| dual_chaser_ticks_per_min | 319.5 | 380.4 | **349.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.08 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.47 | **0.23** |
| mark_steal_per_defender_min | 0.25 | 0.09 | **0.17** |
| max_simultaneous_chasers | 4.33 | 3.67 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17 | 16.33 | **16.67** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 14.33 | 15 | **14.67** |
| headers_shot | 2.33 | 0.67 | **1.50** |
| jumps_gk | 2.33 | 3 | **2.67** |
| jumps_outfield | 36.67 | 35.33 | **36** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.02 | 36.18 | 31-46 |
| width_m | 44.59 | 37.58 | 35-48 |
| stretch_m | 19.13 (outside) | 16.36 (outside) | 7-16 |
| nearest_mate_mean_m | 12.05 | 10.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.92 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `9177ca2350c82609` | |
| 5 | `dc39e67f757a450b` | |
| 6 | `6d98228f6142875b` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.62, shots_total = 12, ticks_simulated = 37277

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.53 | 79.68 | **82.10** |
| possession_pct | 50.70 | 49.30 | **50** |
| shots | 5.67 | 6.33 | **6** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 6.33 | **6** |
| goals_per_shot | 0.25 | 0.22 | **0.24** |
| mean_distance_m | 12.77 | 13.25 | **13.01** |
| outside_box_pct | 0 | 13.89 | **6.94** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 5.67 | 6.33 | **6.00** |
| sot_pct | 31.75 | 47.22 | **39.48** |
| xg | 1.00 | 1.46 | **1.23** |
| xg_per_10min | 1.00 | 1.45 | **1.23** |
| xg_per_shot | 0.18 | 0.23 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 133.3 | 147.6 | **140.5** |
| clearances_per_10min | 4.33 | 6.67 | **5.50** |
| completion.ground_pct | 90.23 | 88.17 | **89.20** |
| completion.lofted_pct | 39.04 | 37.32 | **38.18** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 79.65 | 85.58 | **82.61** |
| completion_pct | 79.93 | 73.91 | **76.92** |
| forward_share_pct | 68.84 | 60.29 | **64.57** |
| ground_share_pct | 60.21 | 41.07 | **50.64** |
| intercepted_pct | 18.16 | 17.40 | **17.78** |
| lofted_share_pct | 14.82 | 26.03 | **20.43** |
| mean_length_m | 15.05 | 16.12 | **15.59** |
| restart_passes_per_10min | 4.00 | 9.66 | **6.83** |
| switch_share_pct | 0 | 0.24 | **0.12** |
| through_share_pct | 24.97 | 32.89 | **28.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 17.66 | **21.49** |
| interceptions_per_10min | 25.66 | 23.66 | **24.66** |
| tackle_attempts_per_10min | 6.00 | 16.33 | **11.16** |
| tackle_success_pct | 90.48 | 69.32 | **79.90** |
| tackles_won_per_10min | 5.33 | 11.00 | **8.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.38 | **0.36** |
| closing_down_median_s | 0.08 | 0.05 | **0.07** |
| closing_down_unpressed_pct | 48.88 | 49.54 | **49.21** |
| pressure_share_pct | 35.30 | 33.74 | **34.52** |
| receptions_per_10min | 153.6 | 150.0 | **151.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 6.11 | **5.44** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 4.00 | 10.66 | **7.33** |
| shot_pct_of_high_turnovers | 34.52 | 6.11 | **20.32** |
| shots_within_10s_per_10min | 1.67 | 0.67 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1 | **1.00** |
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
| carrier_episodes_per_10min | 11.00 | 15.66 | **13.33** |
| controlled_player_episodes_per_10min | 88.98 | 91.98 | **90.48** |
| episodes_per_10min | 125.0 | 125.0 | **125.0** |
| initiated_per_10min | 63.98 | 60.99 | **62.49** |
| off_ball_episodes_per_10min | 98.31 | 98.31 | **98.31** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 50 | **33.33** |
| catches | 0.33 | 0.67 | **0.50** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 2 | 1.67 | **1.83** |
| dive.down_max_ticks | 19.67 | 32 | **25.83** |
| dive.down_mean_ticks | 21.50 | 34.67 | **28.08** |
| dive.duration_max_ticks | 34 | 49.33 | **41.67** |
| dive.duration_mean_ticks | 32.67 | 51.42 | **42.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.00 | 23.66 | **27.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 33.33 | 23.99 | **28.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.00 | 1 | **2.00** |
| dive.live_ball_down_ticks | 36.33 | 25 | **30.67** |
| dive.live_ball_down_ticks_per_10min | 36.33 | 24.99 | **30.66** |
| dive.per_10min | 2.00 | 1.67 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58 | 101.4 | **79.71** |
| excursion_mean_s | 0.81 | 0.82 | **0.81** |
| excursions_gt1s_per_10min | 2.00 | 2.00 | **2.00** |
| gathers | 1 | 1.67 | **1.33** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.61 | 1.53 | **1.07** |
| hands.hold_mean_s | 0.92 | 2.17 | **1.54** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.17 | 2.25 | **2.21** |
| line_dist_max_m | 7.81 | 7.87 | **7.84** |
| line_dist_mean_m | 4.41 | 4.56 | **4.49** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.78 | 0.79 | **0.78** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6 | 5.67 | **5.83** |
| rush_per_10min | 6.00 | 5.67 | **5.83** |
| saves | 1.67 | 1.33 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.77 | 22.47 | **21.62** |
| attacking.anchor_dist_m.forward | 25.85 | 23.60 | **24.72** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 17.56 | 17.80 | **17.68** |
| attacking.anchor_dist_shape_m.defender | 16.93 | 16.22 | **16.58** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.51 | **18.41** |
| attacking.anchor_dist_shape_m.midfielder | 9.76 | 10.42 | **10.09** |
| attacking.bbox_area_m2 | 1819.8 | 1981.8 | **1900.8** |
| attacking.bbox_depth_m | 41.03 | 42.16 | **41.59** |
| attacking.bbox_width_m | 43.09 | 45.69 | **44.39** |
| attacking.length_m | 41.03 | 42.16 | **41.59** |
| attacking.nearest_mate_mean_m | 11.69 | 12.32 | **12.01** |
| attacking.nearest_mate_p10_m | 5.75 | 6.02 | **5.89** |
| attacking.pct_of_open_play | 50.05 | 49.95 | **50** |
| attacking.stretch_m | 18.71 | 19.56 | **19.14** |
| attacking.width_m | 43.09 | 45.69 | **44.39** |
| defending.anchor_dist_m.defender | 18.57 | 20.68 | **19.63** |
| defending.anchor_dist_m.forward | 28.93 | 26.38 | **27.66** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 18.14 | 18.42 | **18.28** |
| defending.anchor_dist_shape_m.defender | 17.70 | 16.63 | **17.17** |
| defending.anchor_dist_shape_m.forward | 19.52 | 19.12 | **19.32** |
| defending.anchor_dist_shape_m.midfielder | 9.20 | 10.12 | **9.66** |
| defending.bbox_area_m2 | 1381.2 | 1497.7 | **1439.4** |
| defending.bbox_depth_m | 36.07 | 36.68 | **36.38** |
| defending.bbox_width_m | 36.81 | 38.67 | **37.74** |
| defending.length_m | 36.07 | 36.68 | **36.38** |
| defending.line_x_std_m | 4.94 | 5.40 | **5.17** |
| defending.line_x_variance_m2 | 47.82 | 52.77 | **50.30** |
| defending.nearest_mate_mean_m | 10.24 | 10.91 | **10.57** |
| defending.nearest_mate_p10_m | 5.42 | 5.96 | **5.69** |
| defending.pct_of_open_play | 49.95 | 50.05 | **50** |
| defending.pct_outfield_behind_ball | 70.14 | 71.46 | **70.80** |
| defending.stretch_m | 16.19 | 16.91 | **16.55** |
| defending.swarm2_pct | 0.29 | 0.28 | **0.28** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.81 | 38.67 | **37.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.66 | 20.00 | **22.83** |
| counterpress_pct | 38.18 | 47.42 | **42.80** |
| forward_recovery_speed_mps_0_5s | 6.85 | 7.13 | **6.99** |
| forward_sprint_share_0_5s | 64.91 | 68.93 | **66.92** |
| forward_sprint_share_0_5s_7mps | 56.15 | 60.59 | **58.37** |
| forwards_staying_high_mean | 1.58 | 1.06 | **1.32** |
| in_shape_at_turnover_pct | 58.16 | 61.92 | **60.04** |
| mid_recovery_speed_mps_0_5s | 6.12 | 6.08 | **6.10** |
| mid_sprint_share_0_5s | 55.44 | 53.27 | **54.36** |
| mid_sprint_share_0_5s_7mps | 42.82 | 42.99 | **42.91** |
| outfield_stamina_end_permille | 922.9 | 920.0 | **921.5** |
| pct_outfield_behind_ball_at_3s | 73.02 | 77.50 | **75.26** |
| pct_outfield_behind_ball_at_6s | 75.40 | 83.52 | **79.46** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.08 | 7.47 | **7.28** |
| time_to_shape_s | 1.04 | 1.13 | **1.08** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.56 | 21.62 | **24.09** |
| time_to_shape_static_s | 0.95 | 0.46 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.21 | 18.43 | **18.82** |
| cluster_pct | 5.21 | 3.71 | **4.46** |
| depth_m | 41.93 | 41.39 | **41.66** |
| forward_options_mean | 0.61 | 0.54 | **0.57** |
| nearest_option_dist_m | 13.23 | 13.15 | **13.19** |
| open_options_mean | 2.94 | 2.89 | **2.92** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.90 | 62.98 | **63.94** |
| passes_completed_tracked | 108 | 108.7 | **108.3** |
| release_pass_completed_pct | 25 | 13.33 | **19.17** |
| releases_per_10min | 2.67 | 4.00 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1.00** |
| ticks_with_le1_option_pct | 29.91 | 33.41 | **31.66** |
| width_m | 44.08 | 44.87 | **44.47** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.94 | 9.85 | **9.89** |
| accel_gt10_pct | 34.70 | 34.33 | **34.51** |
| accel_mean_mps2 | 9.91 | 9.84 | **9.88** |
| class_time_pct.0 | 5.97 | 5.79 | **5.88** |
| class_time_pct.1 | 3.14 | 3.07 | **3.11** |
| class_time_pct.2 | 70.65 | 69.56 | **70.10** |
| class_time_pct.3 | 20.24 | 21.58 | **20.91** |
| dspeed_max_mps_per_tick | 6.44 | 6.89 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.77 | **3.78** |
| heading_change_pct.0_10 | 98.64 | 98.65 | **98.65** |
| heading_change_pct.10_45 | 1.35 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.20 | 5.90 | **5.55** |
| lateral_accel_mean_mps2 | 5.98 | 5.96 | **5.97** |
| reversals_per_player_min | 0 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 81.05 | 99.62 | **90.33** |
| side_flips_by_class.0_share_pct | 35.14 | 40.41 | **37.78** |
| side_flips_by_class.1_per_player_min | 28.93 | 25.71 | **27.32** |
| side_flips_by_class.1_share_pct | 6.59 | 5.50 | **6.04** |
| side_flips_by_class.2_per_player_min | 9.33 | 8.88 | **9.11** |
| side_flips_by_class.2_share_pct | 47.89 | 43.22 | **45.55** |
| side_flips_by_class.3_per_player_min | 7.05 | 7.21 | **7.13** |
| side_flips_by_class.3_share_pct | 10.38 | 10.88 | **10.63** |
| side_flips_cause.desired_per_player_min | 4.89 | 5.67 | **5.28** |
| side_flips_cause.filter_per_player_min | 7.44 | 7.23 | **7.33** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.74 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.65 | **0.66** |
| side_flips_per_player_min | 13.76 | 14.28 | **14.02** |
| side_flips_schmitt_per_player_min | 32.84 | 32.05 | **32.45** |
| side_flips_speed_ge3_per_player_min | 16.02 | 16.79 | **16.41** |
| side_flips_speed_lt3_per_player_min | 7.71 | 7.78 | **7.74** |
| speed_oscillation_pct | 3.50 | 3.53 | **3.51** |
| turn_rate_mean_deg_per_s | 80.85 | 80.62 | **80.74** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.32** |
| correction_vel_corrected_p99_mps | 11.62 | 12.18 | **11.90** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.70 | 13.21 | **12.95** |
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
| cruise_over72_pct | 35.43 | 36.40 | **35.91** |
| dual_chaser_pct_of_loose | 17.18 | 13.34 | **15.26** |
| dual_chaser_ticks_per_min | 381.8 | 297.4 | **339.6** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.60 | 0 | **0.30** |
| mark_steal_per_defender_min | 0.16 | 0.21 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14 | 23.67 | **18.83** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 12 | 19.67 | **15.83** |
| headers_shot | 1 | 3 | **2** |
| jumps_gk | 2 | 2.33 | **2.17** |
| jumps_outfield | 33.33 | 42 | **37.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.59 | 36.38 | 31-46 |
| width_m | 44.39 | 37.74 | 35-48 |
| stretch_m | 19.14 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 12.01 | 10.57 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.89 | 5.69 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `38615299b2d213ca` | |
| 5 | `9fefb279e089ea08` | |
| 6 | `261f543cadfb61ed` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10, open_play_pct_of_ticks = 97.49, shots_total = 10, ticks_simulated = 36930.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 0 | 1.67 | **0.83** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 80.60 | 81.46 | **81.03** |
| possession_pct | 45.67 | 54.33 | **50** |
| shots | 4.33 | 5.67 | **5** |
| shots_on_target | 1 | 2.67 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.33 | 5.67 | **5** |
| goals_per_shot | 0 | 0.35 | **0.18** |
| mean_distance_m | 15.66 | 11.18 | **13.42** |
| outside_box_pct | 16.67 | 0 | **8.33** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 4.33 | 5.67 | **5** |
| sot_pct | 23.33 | 54.76 | **39.05** |
| xg | 0.67 | 1.70 | **1.19** |
| xg_per_10min | 0.67 | 1.70 | **1.19** |
| xg_per_shot | 0.14 | 0.33 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 166 | 148.3 | **157.2** |
| clearances_per_10min | 8.33 | 5 | **6.67** |
| completion.ground_pct | 95.52 | 93.35 | **94.43** |
| completion.lofted_pct | 42.67 | 32.30 | **37.49** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 86.89 | 85.32 | **86.10** |
| completion_pct | 78.91 | 75.32 | **77.11** |
| forward_share_pct | 62.44 | 63.55 | **63.00** |
| ground_share_pct | 39.32 | 41.22 | **40.27** |
| intercepted_pct | 19.27 | 21.72 | **20.49** |
| lofted_share_pct | 25.57 | 25.11 | **25.34** |
| mean_length_m | 16.05 | 15.61 | **15.83** |
| restart_passes_per_10min | 6.67 | 3 | **4.83** |
| switch_share_pct | 0.19 | 0.64 | **0.42** |
| through_share_pct | 35.11 | 33.67 | **34.39** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 27 | **24.83** |
| interceptions_per_10min | 32.33 | 32 | **32.17** |
| tackle_attempts_per_10min | 17.67 | 21.33 | **19.50** |
| tackle_success_pct | 58.60 | 65.83 | **62.22** |
| tackles_won_per_10min | 10.33 | 14 | **12.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.26 | **0.30** |
| closing_down_median_s | 0.02 | 0 | **0.01** |
| closing_down_unpressed_pct | 47.35 | 53.76 | **50.55** |
| pressure_share_pct | 32.24 | 24.52 | **28.38** |
| receptions_per_10min | 165.7 | 185.7 | **175.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 5.79 | **2.89** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 9.33 | 13.67 | **11.50** |
| shot_pct_of_high_turnovers | 15.25 | 21.53 | **18.39** |
| shots_within_10s_per_10min | 1.33 | 3 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
| fouls_per_yellow | 1 | 1 | **1** |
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
| carrier_episodes_per_10min | 16 | 15 | **15.50** |
| controlled_player_episodes_per_10min | 104 | 108.3 | **106.2** |
| episodes_per_10min | 136.7 | 136.7 | **136.7** |
| initiated_per_10min | 67 | 69.67 | **68.33** |
| off_ball_episodes_per_10min | 105.7 | 105.7 | **105.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 50 | **33.33** |
| catches | 0.33 | 0.67 | **0.50** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 1 | 2 | **1.50** |
| dive.down_max_ticks | 20.67 | 33.33 | **27** |
| dive.down_mean_ticks | 22.50 | 23.11 | **22.81** |
| dive.duration_max_ticks | 29 | 53.33 | **41.17** |
| dive.duration_mean_ticks | 28.75 | 43.94 | **36.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 20 | 24.33 | **22.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 20.67 | 26.33 | **23.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 3.33 | **5.67** |
| dive.live_ball_down_ticks | 28.67 | 29.67 | **29.17** |
| dive.live_ball_down_ticks_per_10min | 28.67 | 29.67 | **29.17** |
| dive.per_10min | 1 | 2 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.75 | 77.28 | **69.51** |
| excursion_mean_s | 0.85 | 1.23 | **1.04** |
| excursions_gt1s_per_10min | 2 | 1.67 | **1.83** |
| gathers | 1.33 | 1 | **1.17** |
| goals_conceded | 1.67 | 0 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.22 | 0.94 | **0.58** |
| hands.hold_mean_s | 0.33 | 2.23 | **1.28** |
| hands.holds | 0.67 | 0.67 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 1.12 | 0 | **0.56** |
| line_dist_max_m | 7.86 | 7.48 | **7.67** |
| line_dist_mean_m | 4.49 | 4.61 | **4.55** |
| parries | 1 | 0.33 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.98 | 0.58 | **0.78** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 7 | 3.33 | **5.17** |
| rush_per_10min | 7 | 3.33 | **5.17** |
| saves | 1.33 | 1 | **1.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.35 | 20.21 | **19.28** |
| attacking.anchor_dist_m.forward | 22.95 | 20.46 | **21.70** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.29 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.20 | 17.29 | **16.75** |
| attacking.anchor_dist_shape_m.defender | 15.73 | 14.05 | **14.89** |
| attacking.anchor_dist_shape_m.forward | 16.59 | 16.09 | **16.34** |
| attacking.anchor_dist_shape_m.midfielder | 9.60 | 10.94 | **10.27** |
| attacking.bbox_area_m2 | 1835.1 | 1858.1 | **1846.6** |
| attacking.bbox_depth_m | 40.57 | 40.11 | **40.34** |
| attacking.bbox_width_m | 44.05 | 45.00 | **44.52** |
| attacking.length_m | 40.57 | 40.11 | **40.34** |
| attacking.nearest_mate_mean_m | 12.09 | 12.10 | **12.09** |
| attacking.nearest_mate_p10_m | 6.06 | 6.28 | **6.17** |
| attacking.pct_of_open_play | 48.62 | 51.38 | **50** |
| attacking.stretch_m | 18.95 | 19.04 | **18.99** |
| attacking.width_m | 44.05 | 45.00 | **44.52** |
| defending.anchor_dist_m.defender | 16.99 | 18.46 | **17.73** |
| defending.anchor_dist_m.forward | 26.60 | 23.19 | **24.89** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.09 | 17.24 | **17.16** |
| defending.anchor_dist_shape_m.defender | 16.41 | 15.10 | **15.75** |
| defending.anchor_dist_shape_m.forward | 17.61 | 17.44 | **17.53** |
| defending.anchor_dist_shape_m.midfielder | 9.59 | 9.81 | **9.70** |
| defending.bbox_area_m2 | 1426.1 | 1366.3 | **1396.2** |
| defending.bbox_depth_m | 36.13 | 34.81 | **35.47** |
| defending.bbox_width_m | 37.90 | 37.48 | **37.69** |
| defending.length_m | 36.13 | 34.81 | **35.47** |
| defending.line_x_std_m | 5.19 | 4.70 | **4.95** |
| defending.line_x_variance_m2 | 47.51 | 42.64 | **45.08** |
| defending.nearest_mate_mean_m | 10.75 | 10.34 | **10.54** |
| defending.nearest_mate_p10_m | 6.00 | 5.81 | **5.90** |
| defending.pct_of_open_play | 51.38 | 48.62 | **50** |
| defending.pct_outfield_behind_ball | 67.14 | 75.18 | **71.16** |
| defending.stretch_m | 16.55 | 16.10 | **16.32** |
| defending.swarm2_pct | 0.08 | 0.20 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.90 | 37.48 | **37.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29 | 30.33 | **29.67** |
| counterpress_pct | 56.47 | 58.88 | **57.67** |
| forward_recovery_speed_mps_0_5s | 6.63 | 7.07 | **6.85** |
| forward_sprint_share_0_5s | 61.23 | 67.73 | **64.48** |
| forward_sprint_share_0_5s_7mps | 52.64 | 58.87 | **55.76** |
| forwards_staying_high_mean | 2.01 | 1.38 | **1.69** |
| in_shape_at_turnover_pct | 57.33 | 61.65 | **59.49** |
| mid_recovery_speed_mps_0_5s | 5.89 | 6.36 | **6.12** |
| mid_sprint_share_0_5s | 50.05 | 58.25 | **54.15** |
| mid_sprint_share_0_5s_7mps | 38.63 | 46.82 | **42.72** |
| outfield_stamina_end_permille | 895.7 | 900 | **897.9** |
| pct_outfield_behind_ball_at_3s | 64.92 | 76.41 | **70.67** |
| pct_outfield_behind_ball_at_6s | 66.73 | 77.88 | **72.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.11 | 13.68 | **10.40** |
| time_to_shape_s | 1.01 | 1.09 | **1.05** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.00 | 18.10 | **23.55** |
| time_to_shape_static_s | 0.42 | 0.74 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.69 | 19.63 | **18.16** |
| cluster_pct | 5.81 | 4.23 | **5.02** |
| depth_m | 39.14 | 39.72 | **39.43** |
| forward_options_mean | 0.73 | 0.48 | **0.61** |
| nearest_option_dist_m | 12.31 | 13.32 | **12.82** |
| open_options_mean | 3.68 | 2.89 | **3.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.98 | 61.49 | **63.24** |
| passes_completed_tracked | 133.3 | 113 | **123.2** |
| release_pass_completed_pct | 48.89 | 24.44 | **36.67** |
| releases_per_10min | 4.67 | 3 | **3.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 21.92 | 30.84 | **26.38** |
| width_m | 43.56 | 44.34 | **43.95** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.17 | 9.91 | **10.04** |
| accel_gt10_pct | 35.67 | 34.63 | **35.15** |
| accel_mean_mps2 | 10.14 | 9.88 | **10.01** |
| class_time_pct.0 | 6.07 | 6.21 | **6.14** |
| class_time_pct.1 | 2.96 | 2.97 | **2.97** |
| class_time_pct.2 | 70.65 | 70.92 | **70.78** |
| class_time_pct.3 | 20.32 | 19.90 | **20.11** |
| dspeed_max_mps_per_tick | 6.56 | 6.54 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.74 | **3.76** |
| heading_change_pct.0_10 | 98.61 | 98.69 | **98.65** |
| heading_change_pct.10_45 | 1.38 | 1.31 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.45 | 6.01 | **6.23** |
| lateral_accel_mean_mps2 | 6.07 | 6.09 | **6.08** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 107.5 | 94.50 | **101.0** |
| side_flips_by_class.0_share_pct | 40.72 | 38.98 | **39.85** |
| side_flips_by_class.1_per_player_min | 27.79 | 27.01 | **27.40** |
| side_flips_by_class.1_share_pct | 5.12 | 5.31 | **5.22** |
| side_flips_by_class.2_per_player_min | 10.10 | 9.45 | **9.77** |
| side_flips_by_class.2_share_pct | 44.50 | 44.52 | **44.51** |
| side_flips_by_class.3_per_player_min | 7.63 | 8.43 | **8.03** |
| side_flips_by_class.3_share_pct | 9.66 | 11.18 | **10.42** |
| side_flips_cause.desired_per_player_min | 6.64 | 6.07 | **6.35** |
| side_flips_cause.filter_per_player_min | 7.85 | 7.51 | **7.68** |
| side_flips_cause.limiter_per_player_min | 0.73 | 0.84 | **0.79** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.62 | **0.71** |
| side_flips_per_player_min | 16.03 | 15.05 | **15.54** |
| side_flips_schmitt_per_player_min | 34.43 | 33.37 | **33.90** |
| side_flips_speed_ge3_per_player_min | 18.16 | 17.09 | **17.62** |
| side_flips_speed_lt3_per_player_min | 9.64 | 8.86 | **9.25** |
| speed_oscillation_pct | 3.61 | 3.51 | **3.56** |
| turn_rate_mean_deg_per_s | 81.07 | 79.98 | **80.53** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 12.70 | 12.01 | **12.36** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.24 | 13.70 | **13.97** |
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
| depth.max_cm | 7.75 | 7.75 | **7.75** |
| depth.mean_cm | 11.10 | 11.10 | **11.10** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.46 | 38.77 | **38.11** |
| dual_chaser_pct_of_loose | 16.62 | 14.72 | **15.67** |
| dual_chaser_ticks_per_min | 378.8 | 335.3 | **357.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.20 | 0.12 | **0.16** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 22.67 | **22.50** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 19 | 21.33 | **20.17** |
| headers_shot | 2.33 | 1.33 | **1.83** |
| jumps_gk | 1.67 | 2.67 | **2.17** |
| jumps_outfield | 52 | 54 | **53** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.34 | 35.47 | 31-46 |
| width_m | 44.52 | 37.69 | 35-48 |
| stretch_m | 18.99 (outside) | 16.32 (outside) | 7-16 |
| nearest_mate_mean_m | 12.09 | 10.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.17 | 5.90 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `0bfaa03f5583447e` | |
| 5 | `0c4a6995d0b281f6` | |
| 6 | `aa156a2b363ee077` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.27, shots_total = 13.33, ticks_simulated = 37400.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 0.33 | 2.67 | **1.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 80.98 | 79.47 | **80.23** |
| possession_pct | 52.19 | 47.81 | **50** |
| shots | 5.33 | 8 | **6.67** |
| shots_on_target | 2 | 4 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 8 | **6.67** |
| goals_per_shot | 0.04 | 0.35 | **0.20** |
| mean_distance_m | 12.60 | 12.50 | **12.55** |
| outside_box_pct | 0 | 9.52 | **4.76** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.33 | 8 | **6.67** |
| sot_pct | 40.28 | 52.86 | **46.57** |
| xg | 1.50 | 1.81 | **1.65** |
| xg_per_10min | 1.50 | 1.81 | **1.65** |
| xg_per_shot | 0.24 | 0.23 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 135.7 | 162.7 | **149.2** |
| clearances_per_10min | 4 | 4.67 | **4.33** |
| completion.ground_pct | 90.28 | 93.58 | **91.93** |
| completion.lofted_pct | 27.39 | 38.47 | **32.93** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 84.12 | 87.42 | **85.77** |
| completion_pct | 74.49 | 75.20 | **74.85** |
| forward_share_pct | 63.49 | 66.79 | **65.14** |
| ground_share_pct | 43.79 | 38.64 | **41.22** |
| intercepted_pct | 23.46 | 19.69 | **21.57** |
| lofted_share_pct | 22.19 | 29.90 | **26.04** |
| mean_length_m | 15.86 | 16.18 | **16.02** |
| restart_passes_per_10min | 7.33 | 5 | **6.17** |
| switch_share_pct | 0 | 0.40 | **0.20** |
| through_share_pct | 34.02 | 31.45 | **32.74** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29 | 23.33 | **26.17** |
| interceptions_per_10min | 32 | 32 | **32** |
| tackle_attempts_per_10min | 17.67 | 20 | **18.83** |
| tackle_success_pct | 57.30 | 55.40 | **56.35** |
| tackles_won_per_10min | 10 | 11 | **10.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.40 | **0.36** |
| closing_down_median_s | 0.02 | 0.06 | **0.04** |
| closing_down_unpressed_pct | 48.68 | 46.24 | **47.46** |
| pressure_share_pct | 35.56 | 30.70 | **33.13** |
| receptions_per_10min | 175 | 152.3 | **163.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 14.44 | **8.50** |
| goals_within_10s_per_10min | 0.33 | 1.33 | **0.83** |
| high_turnovers_won_per_10min | 9.67 | 10.33 | **10** |
| shot_pct_of_high_turnovers | 21.29 | 36.48 | **28.88** |
| shots_within_10s_per_10min | 2.33 | 4 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1 | **1.17** |
| fouls_per_yellow | 1 | 1 | **1** |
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
| carrier_episodes_per_10min | 16.33 | 15.67 | **16** |
| controlled_player_episodes_per_10min | 98.67 | 100 | **99.33** |
| episodes_per_10min | 131.3 | 131.3 | **131.3** |
| initiated_per_10min | 73.33 | 58 | **65.67** |
| off_ball_episodes_per_10min | 99.33 | 99.33 | **99.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 55.56 | **44.44** |
| catches | 0.67 | 1.33 | **1** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 3.33 | 1.67 | **2.50** |
| dive.down_max_ticks | 24 | 34 | **29** |
| dive.down_mean_ticks | 16.04 | 32.92 | **24.48** |
| dive.duration_max_ticks | 29 | 51 | **40** |
| dive.duration_mean_ticks | 20.40 | 55.58 | **37.99** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 25.67 | 24 | **24.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 27.67 | 26.33 | **27** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.67 | 0.67 | **5.17** |
| dive.live_ball_down_ticks | 37.33 | 27 | **32.17** |
| dive.live_ball_down_ticks_per_10min | 37.33 | 27 | **32.17** |
| dive.per_10min | 3.33 | 1.67 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 43.69 | 111.4 | **77.55** |
| excursion_mean_s | 1.02 | 1.02 | **1.02** |
| excursions_gt1s_per_10min | 1.33 | 4.33 | **2.83** |
| gathers | 0.67 | 1.67 | **1.17** |
| goals_conceded | 2.67 | 0.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.64 | 1.29 | **0.97** |
| hands.hold_mean_s | 0.96 | 0.92 | **0.94** |
| hands.holds | 0.67 | 1.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.35 | 1.06 | **1.71** |
| line_dist_max_m | 7.36 | 8.07 | **7.71** |
| line_dist_mean_m | 4.52 | 4.59 | **4.56** |
| parries | 1.33 | 1.33 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.59 | 1.65 | **1.12** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 9.67 | **6.67** |
| rush_per_10min | 3.67 | 9.67 | **6.67** |
| saves | 2 | 2.67 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.21 | 19.41 | **19.31** |
| attacking.anchor_dist_m.forward | 23.89 | 20.87 | **22.38** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.23 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.78 | 15.90 | **16.84** |
| attacking.anchor_dist_shape_m.defender | 14.19 | 14.50 | **14.34** |
| attacking.anchor_dist_shape_m.forward | 16.92 | 15.15 | **16.04** |
| attacking.anchor_dist_shape_m.midfielder | 10.37 | 8.85 | **9.61** |
| attacking.bbox_area_m2 | 1774.7 | 1932.6 | **1853.6** |
| attacking.bbox_depth_m | 40.19 | 41.04 | **40.62** |
| attacking.bbox_width_m | 42.91 | 45.68 | **44.30** |
| attacking.length_m | 40.19 | 41.04 | **40.62** |
| attacking.nearest_mate_mean_m | 11.66 | 12.29 | **11.98** |
| attacking.nearest_mate_p10_m | 5.81 | 5.90 | **5.86** |
| attacking.pct_of_open_play | 50.00 | 50.00 | **50** |
| attacking.stretch_m | 18.56 | 19.21 | **18.89** |
| attacking.width_m | 42.91 | 45.68 | **44.30** |
| defending.anchor_dist_m.defender | 16.33 | 18.12 | **17.22** |
| defending.anchor_dist_m.forward | 26.25 | 25.41 | **25.83** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.48 | **2.47** |
| defending.anchor_dist_m.midfielder | 17.43 | 17.89 | **17.66** |
| defending.anchor_dist_shape_m.defender | 14.81 | 15.61 | **15.21** |
| defending.anchor_dist_shape_m.forward | 18.05 | 16.20 | **17.12** |
| defending.anchor_dist_shape_m.midfielder | 9.94 | 8.85 | **9.40** |
| defending.bbox_area_m2 | 1389.5 | 1499.6 | **1444.5** |
| defending.bbox_depth_m | 36.21 | 36.43 | **36.32** |
| defending.bbox_width_m | 36.95 | 39.11 | **38.03** |
| defending.length_m | 36.21 | 36.43 | **36.32** |
| defending.line_x_std_m | 4.60 | 5.70 | **5.15** |
| defending.line_x_variance_m2 | 40.14 | 55.91 | **48.03** |
| defending.nearest_mate_mean_m | 10.51 | 10.91 | **10.71** |
| defending.nearest_mate_p10_m | 5.88 | 5.74 | **5.81** |
| defending.pct_of_open_play | 50.00 | 50.00 | **50** |
| defending.pct_outfield_behind_ball | 72.57 | 65.94 | **69.26** |
| defending.stretch_m | 16.28 | 16.73 | **16.51** |
| defending.swarm2_pct | 0.09 | 0.07 | **0.08** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.95 | 39.11 | **38.03** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30 | 21 | **25.50** |
| counterpress_pct | 49.34 | 71.53 | **60.43** |
| forward_recovery_speed_mps_0_5s | 6.82 | 6.57 | **6.70** |
| forward_sprint_share_0_5s | 64.58 | 60.67 | **62.62** |
| forward_sprint_share_0_5s_7mps | 54.93 | 52.04 | **53.48** |
| forwards_staying_high_mean | 1.67 | 1.59 | **1.63** |
| in_shape_at_turnover_pct | 67.90 | 48.33 | **58.12** |
| mid_recovery_speed_mps_0_5s | 6.17 | 5.98 | **6.08** |
| mid_sprint_share_0_5s | 55.61 | 51.34 | **53.48** |
| mid_sprint_share_0_5s_7mps | 43.07 | 39.97 | **41.52** |
| outfield_stamina_end_permille | 901.6 | 897.6 | **899.6** |
| pct_outfield_behind_ball_at_3s | 76.98 | 68.72 | **72.85** |
| pct_outfield_behind_ball_at_6s | 71.28 | 73 | **72.14** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.52 | 17.38 | **11.95** |
| time_to_shape_s | 0.58 | 1.07 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.52 | 26.48 | **23.00** |
| time_to_shape_static_s | 0.55 | 0.91 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.29 | 18.41 | **19.35** |
| cluster_pct | 3.05 | 2.94 | **2.99** |
| depth_m | 40.93 | 40.06 | **40.49** |
| forward_options_mean | 0.46 | 0.60 | **0.53** |
| nearest_option_dist_m | 13.77 | 13.38 | **13.57** |
| open_options_mean | 2.91 | 3.06 | **2.98** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.67 | 61.71 | **60.69** |
| passes_completed_tracked | 100.7 | 122.7 | **111.7** |
| release_pass_completed_pct | 58.33 | 36.67 | **47.50** |
| releases_per_10min | 3 | 3 | **3** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 0.67 | **1.17** |
| ticks_with_le1_option_pct | 31.16 | 32.38 | **31.77** |
| width_m | 43.23 | 45.14 | **44.18** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.84 | 10.05 | **9.94** |
| accel_gt10_pct | 34.34 | 35.28 | **34.81** |
| accel_mean_mps2 | 9.81 | 10.02 | **9.92** |
| class_time_pct.0 | 6.17 | 6.07 | **6.12** |
| class_time_pct.1 | 2.97 | 2.89 | **2.93** |
| class_time_pct.2 | 71.52 | 71.16 | **71.34** |
| class_time_pct.3 | 19.34 | 19.88 | **19.61** |
| dspeed_max_mps_per_tick | 6.78 | 6.59 | **6.69** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.81 | **3.78** |
| heading_change_pct.0_10 | 98.72 | 98.60 | **98.66** |
| heading_change_pct.10_45 | 1.27 | 1.39 | **1.33** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.96 | 6.31 | **6.13** |
| lateral_accel_mean_mps2 | 5.95 | 6.04 | **6.00** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 89.16 | 96.95 | **93.05** |
| side_flips_by_class.0_share_pct | 37.24 | 38.30 | **37.77** |
| side_flips_by_class.1_per_player_min | 30.12 | 25.54 | **27.83** |
| side_flips_by_class.1_share_pct | 6.04 | 4.80 | **5.42** |
| side_flips_by_class.2_per_player_min | 9.62 | 9.95 | **9.79** |
| side_flips_by_class.2_share_pct | 46.49 | 46.08 | **46.28** |
| side_flips_by_class.3_per_player_min | 7.83 | 8.33 | **8.08** |
| side_flips_by_class.3_share_pct | 10.23 | 10.82 | **10.53** |
| side_flips_cause.desired_per_player_min | 5.89 | 6.20 | **6.05** |
| side_flips_cause.filter_per_player_min | 7.47 | 7.73 | **7.60** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.66 | **0.68** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.77 | **0.75** |
| side_flips_per_player_min | 14.79 | 15.36 | **15.08** |
| side_flips_schmitt_per_player_min | 33.25 | 32.92 | **33.09** |
| side_flips_speed_ge3_per_player_min | 16.63 | 17.23 | **16.93** |
| side_flips_speed_lt3_per_player_min | 9.32 | 9.69 | **9.50** |
| speed_oscillation_pct | 3.50 | 3.53 | **3.51** |
| turn_rate_mean_deg_per_s | 79.07 | 79.80 | **79.43** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.31 | 12.49 | **12.40** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.92 | 14.29 | **13.60** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 8.89 | 8.89 | **8.89** |
| depth.onset_closing_speed_mean_mps | 10.85 | 10.85 | **10.85** |
| depth.onset_closing_speed_shallow_mean_mps | 10.85 | 10.85 | **10.85** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.77 | 39.83 | **38.80** |
| dual_chaser_pct_of_loose | 17.07 | 16.92 | **17.00** |
| dual_chaser_ticks_per_min | 374.7 | 370.6 | **372.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.27 | **0.13** |
| mark_steal_per_defender_min | 0.14 | 0.23 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23 | 26 | **24.50** |
| headers_clear | 1.67 | 0.33 | **1** |
| headers_pass | 19.67 | 23.33 | **21.50** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 2 | 2.33 | **2.17** |
| jumps_outfield | 49 | 52 | **50.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.62 | 36.32 | 31-46 |
| width_m | 44.30 | 38.03 | 35-48 |
| stretch_m | 18.89 (outside) | 16.51 (outside) | 7-16 |
| nearest_mate_mean_m | 11.98 | 10.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.81 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `a694f2c83fc407c3` | |
| 5 | `eeaabfc973d9f1ed` | |
| 6 | `c0174cbe19e79af8` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.60, shots_total = 10, ticks_simulated = 37317.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.33 | **1.67** |
| goals | 2 | 0.33 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.10 | 79.88 | **79.99** |
| possession_pct | 53.36 | 46.64 | **50** |
| shots | 7 | 3 | **5** |
| shots_on_target | 2.33 | 1 | **1.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 3 | **5** |
| goals_per_shot | 0.28 | 0.08 | **0.18** |
| mean_distance_m | 10.05 | 14.63 | **12.34** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 6.99 | 2.99 | **4.99** |
| sot_pct | 31.48 | 33.33 | **32.41** |
| xg | 1.81 | 0.74 | **1.27** |
| xg_per_10min | 1.80 | 0.74 | **1.27** |
| xg_per_shot | 0.25 | 0.20 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.4 | 158.8 | **160.1** |
| clearances_per_10min | 3.99 | 6.98 | **5.49** |
| completion.ground_pct | 89.11 | 94.12 | **91.62** |
| completion.lofted_pct | 29.79 | 27.74 | **28.77** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 86.48 | 90.19 | **88.33** |
| completion_pct | 73.50 | 74.17 | **73.84** |
| forward_share_pct | 61.96 | 61.47 | **61.71** |
| ground_share_pct | 42.16 | 35.32 | **38.74** |
| intercepted_pct | 22.65 | 22.74 | **22.69** |
| lofted_share_pct | 24.61 | 28.20 | **26.40** |
| mean_length_m | 16.09 | 16.19 | **16.14** |
| restart_passes_per_10min | 5.32 | 8.32 | **6.82** |
| switch_share_pct | 0.24 | 0 | **0.12** |
| through_share_pct | 33.23 | 36.48 | **34.86** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.30 | 22.63 | **24.97** |
| interceptions_per_10min | 35.95 | 35.95 | **35.95** |
| tackle_attempts_per_10min | 20.64 | 12.32 | **16.48** |
| tackle_success_pct | 67.93 | 63.48 | **65.71** |
| tackles_won_per_10min | 13.98 | 7.99 | **10.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.44 | **0.40** |
| closing_down_median_s | 0.07 | 0 | **0.04** |
| closing_down_unpressed_pct | 51.68 | 55.94 | **53.81** |
| pressure_share_pct | 24.49 | 27.91 | **26.20** |
| receptions_per_10min | 174.4 | 176.7 | **175.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.41 | 3.03 | **5.22** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 9.65 | 9.32 | **9.49** |
| shot_pct_of_high_turnovers | 28.28 | 9.39 | **18.84** |
| shots_within_10s_per_10min | 2.66 | 1.33 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.33 | **1.67** |
| fouls.challenge_per_10min | 1.99 | 0.33 | **1.16** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 1 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.99 | 1.33 | **1.66** |
| fouls_per_yellow | 4 | 2 | **3** |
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
| carrier_episodes_per_10min | 10.32 | 15.31 | **12.82** |
| controlled_player_episodes_per_10min | 105.9 | 104.5 | **105.2** |
| episodes_per_10min | 135.2 | 135.2 | **135.2** |
| initiated_per_10min | 71.25 | 63.91 | **67.58** |
| off_ball_episodes_per_10min | 109.5 | 109.5 | **109.5** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 83.33 | **41.67** |
| catches | 0 | 1.67 | **0.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 1.67 | 3 | **2.33** |
| dive.down_max_ticks | 46.67 | 28.33 | **37.50** |
| dive.down_mean_ticks | 60.25 | 9.56 | **34.90** |
| dive.duration_max_ticks | 55 | 34.33 | **44.67** |
| dive.duration_mean_ticks | 73.12 | 25.11 | **49.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 8.33 | 11.11 | **9.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 24.28 | 14.31 | **19.29** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 24.94 | 17.65 | **21.29** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.97 | 0 | **3.49** |
| dive.live_ball_down_ticks | 32 | 17.67 | **24.83** |
| dive.live_ball_down_ticks_per_10min | 31.91 | 17.65 | **24.78** |
| dive.per_10min | 1.66 | 3.00 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 82.62 | 53.11 | **67.87** |
| excursion_mean_s | 0.71 | 1.32 | **1.02** |
| excursions_gt1s_per_10min | 1.00 | 3.66 | **2.33** |
| gathers | 0 | 2 | **1** |
| goals_conceded | 0.33 | 2 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0 | 1.67 | **0.83** |
| hands.hold_mean_s | NaN | 1.46 | **1.46** |
| hands.holds | 0 | 2 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.40 | 2.69 | **2.54** |
| line_dist_max_m | 6.98 | 7.87 | **7.42** |
| line_dist_mean_m | 4.62 | 4.58 | **4.60** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.43 | 1.44 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 6.67 | **4.50** |
| rush_per_10min | 2.33 | 6.66 | **4.49** |
| saves | 0.67 | 2 | **1.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.38 | 17.53 | **18.45** |
| attacking.anchor_dist_m.forward | 22.32 | 20.29 | **21.31** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.35 | 15.17 | **15.26** |
| attacking.anchor_dist_shape_m.defender | 15.60 | 13.60 | **14.60** |
| attacking.anchor_dist_shape_m.forward | 16.66 | 15.54 | **16.10** |
| attacking.anchor_dist_shape_m.midfielder | 8.52 | 8.84 | **8.68** |
| attacking.bbox_area_m2 | 1806.7 | 1855.5 | **1831.1** |
| attacking.bbox_depth_m | 40.46 | 40.47 | **40.46** |
| attacking.bbox_width_m | 43.57 | 44.49 | **44.03** |
| attacking.length_m | 40.46 | 40.47 | **40.46** |
| attacking.nearest_mate_mean_m | 11.97 | 12.10 | **12.04** |
| attacking.nearest_mate_p10_m | 6.22 | 5.94 | **6.08** |
| attacking.pct_of_open_play | 50.34 | 49.66 | **50** |
| attacking.stretch_m | 18.77 | 18.95 | **18.86** |
| attacking.width_m | 43.57 | 44.49 | **44.03** |
| defending.anchor_dist_m.defender | 17.21 | 17.17 | **17.19** |
| defending.anchor_dist_m.forward | 24.17 | 23.68 | **23.92** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.48 | **2.48** |
| defending.anchor_dist_m.midfielder | 14.73 | 16.30 | **15.52** |
| defending.anchor_dist_shape_m.defender | 15.83 | 14.85 | **15.34** |
| defending.anchor_dist_shape_m.forward | 17.43 | 16.68 | **17.05** |
| defending.anchor_dist_shape_m.midfielder | 8.47 | 8.51 | **8.49** |
| defending.bbox_area_m2 | 1444.6 | 1431.6 | **1438.1** |
| defending.bbox_depth_m | 37.23 | 36.04 | **36.64** |
| defending.bbox_width_m | 37.49 | 38.06 | **37.77** |
| defending.length_m | 37.23 | 36.04 | **36.64** |
| defending.line_x_std_m | 4.89 | 5.24 | **5.06** |
| defending.line_x_variance_m2 | 44.52 | 47.96 | **46.24** |
| defending.nearest_mate_mean_m | 10.70 | 10.67 | **10.68** |
| defending.nearest_mate_p10_m | 6.12 | 5.76 | **5.94** |
| defending.pct_of_open_play | 49.66 | 50.34 | **50** |
| defending.pct_outfield_behind_ball | 73.88 | 67.27 | **70.58** |
| defending.stretch_m | 16.62 | 16.34 | **16.48** |
| defending.swarm2_pct | 1.79 | 0.11 | **0.95** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.49 | 38.06 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.63 | 28.63 | **28.13** |
| counterpress_pct | 59.44 | 52.38 | **55.91** |
| forward_recovery_speed_mps_0_5s | 6.89 | 6.90 | **6.89** |
| forward_sprint_share_0_5s | 64.52 | 65.68 | **65.10** |
| forward_sprint_share_0_5s_7mps | 56.77 | 56.72 | **56.74** |
| forwards_staying_high_mean | 1.77 | 1.65 | **1.71** |
| in_shape_at_turnover_pct | 63.82 | 56.46 | **60.14** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.22 | **6.22** |
| mid_sprint_share_0_5s | 56.82 | 55.42 | **56.12** |
| mid_sprint_share_0_5s_7mps | 45.99 | 44.16 | **45.07** |
| outfield_stamina_end_permille | 886.1 | 880.6 | **883.3** |
| pct_outfield_behind_ball_at_3s | 75.68 | 70.81 | **73.24** |
| pct_outfield_behind_ball_at_6s | 70.63 | 72.56 | **71.60** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.83 | 16.85 | **12.34** |
| time_to_shape_s | 0.87 | 0.90 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.75 | 26.59 | **23.17** |
| time_to_shape_static_s | 0.47 | 0.68 | **0.57** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.65 | 16.77 | **18.21** |
| cluster_pct | 3.54 | 4.83 | **4.19** |
| depth_m | 40.15 | 38.68 | **39.41** |
| forward_options_mean | 0.43 | 0.66 | **0.54** |
| nearest_option_dist_m | 14.18 | 13.08 | **13.63** |
| open_options_mean | 3.14 | 3.57 | **3.36** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 70.35 | 67.75 | **69.05** |
| passes_completed_tracked | 121.3 | 119 | **120.2** |
| release_pass_completed_pct | 22.22 | 30.56 | **26.39** |
| releases_per_10min | 3.33 | 3.99 | **3.66** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 30.64 | 22.13 | **26.39** |
| width_m | 43.80 | 43.87 | **43.83** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.12 | 10.26 | **10.19** |
| accel_gt10_pct | 35.76 | 36.38 | **36.07** |
| accel_mean_mps2 | 10.10 | 10.24 | **10.17** |
| class_time_pct.0 | 6.36 | 6.17 | **6.26** |
| class_time_pct.1 | 3.20 | 2.99 | **3.09** |
| class_time_pct.2 | 70.82 | 72.89 | **71.86** |
| class_time_pct.3 | 19.62 | 17.95 | **18.79** |
| dspeed_max_mps_per_tick | 6.61 | 6.58 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.82 | **3.81** |
| heading_change_pct.0_10 | 98.67 | 98.62 | **98.64** |
| heading_change_pct.10_45 | 1.33 | 1.37 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.14 | 6.38 | **6.26** |
| lateral_accel_mean_mps2 | 6.17 | 6.19 | **6.18** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 95.41 | 100.0 | **97.72** |
| side_flips_by_class.0_share_pct | 38.81 | 39.19 | **39.00** |
| side_flips_by_class.1_per_player_min | 31.65 | 31.42 | **31.53** |
| side_flips_by_class.1_share_pct | 6.53 | 6.00 | **6.26** |
| side_flips_by_class.2_per_player_min | 9.73 | 9.71 | **9.72** |
| side_flips_by_class.2_share_pct | 44.01 | 45.01 | **44.51** |
| side_flips_by_class.3_per_player_min | 8.52 | 8.56 | **8.54** |
| side_flips_by_class.3_share_pct | 10.65 | 9.80 | **10.22** |
| side_flips_cause.desired_per_player_min | 6.07 | 6.49 | **6.28** |
| side_flips_cause.filter_per_player_min | 7.88 | 7.76 | **7.82** |
| side_flips_cause.limiter_per_player_min | 1.01 | 0.74 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.70 | 0.74 | **0.72** |
| side_flips_per_player_min | 15.66 | 15.73 | **15.69** |
| side_flips_schmitt_per_player_min | 34.78 | 34.40 | **34.59** |
| side_flips_speed_ge3_per_player_min | 17.33 | 17.31 | **17.32** |
| side_flips_speed_lt3_per_player_min | 10.30 | 10.30 | **10.30** |
| speed_oscillation_pct | 3.50 | 3.59 | **3.55** |
| turn_rate_mean_deg_per_s | 80.96 | 80.66 | **80.81** |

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
| correction_vel_corrected_p99_mps | 11.23 | 11.73 | **11.48** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.57 | 13.67 | **13.12** |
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
| cruise_over72_pct | 39.24 | 40.87 | **40.05** |
| dual_chaser_pct_of_loose | 14.73 | 15.55 | **15.14** |
| dual_chaser_ticks_per_min | 334.5 | 352.7 | **343.6** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.07 | 0 | **0.03** |
| mark_steal_per_defender_min | 0.09 | 0.12 | **0.11** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.67 | 28 | **27.33** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 24.67 | 25.67 | **25.17** |
| headers_shot | 1.33 | 1 | **1.17** |
| jumps_gk | 1.33 | 3 | **2.17** |
| jumps_outfield | 57.67 | 66.67 | **62.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.46 | 36.64 | 31-46 |
| width_m | 44.03 | 37.77 | 35-48 |
| stretch_m | 18.86 (outside) | 16.48 (outside) | 7-16 |
| nearest_mate_mean_m | 12.04 | 10.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.08 | 5.94 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `754926a8d780d5e6` | |
| 5 | `671a95c5773673cf` | |
| 6 | `6d4c761f6a1c62ae` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.81, shots_total = 10.33, ticks_simulated = 37190

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.67 | **1.67** |
| goals | 0.33 | 1.67 | **1** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 79.99 | 80.14 | **80.07** |
| possession_pct | 50.07 | 49.93 | **50** |
| shots | 2.67 | 7.67 | **5.17** |
| shots_on_target | 1 | 4.67 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2.67 | 7.67 | **5.17** |
| goals_per_shot | 0.10 | 0.21 | **0.16** |
| mean_distance_m | 12.63 | 11.48 | **12.05** |
| outside_box_pct | 0 | 3.70 | **1.85** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 2.67 | 7.67 | **5.17** |
| sot_pct | 43.33 | 61.11 | **52.22** |
| xg | 0.50 | 1.89 | **1.19** |
| xg_per_10min | 0.50 | 1.89 | **1.19** |
| xg_per_shot | 0.19 | 0.26 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 146 | 174.7 | **160.3** |
| clearances_per_10min | 7.33 | 4.33 | **5.83** |
| completion.ground_pct | 94.16 | 91.01 | **92.58** |
| completion.lofted_pct | 32.82 | 34.77 | **33.80** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 89.63 | 88.90 | **89.27** |
| completion_pct | 75.19 | 74.88 | **75.04** |
| forward_share_pct | 63.93 | 59.05 | **61.49** |
| ground_share_pct | 34.69 | 43.28 | **38.99** |
| intercepted_pct | 22.52 | 19.25 | **20.89** |
| lofted_share_pct | 28.03 | 27.54 | **27.78** |
| mean_length_m | 16.56 | 16.35 | **16.46** |
| restart_passes_per_10min | 8.67 | 5.67 | **7.17** |
| switch_share_pct | 0.45 | 0.37 | **0.41** |
| through_share_pct | 37.28 | 29.17 | **33.23** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.33 | 26.67 | **25.50** |
| interceptions_per_10min | 33.67 | 33 | **33.33** |
| tackle_attempts_per_10min | 17.67 | 24.33 | **21** |
| tackle_success_pct | 56.62 | 74.37 | **65.49** |
| tackles_won_per_10min | 10 | 18 | **14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.38 | **0.35** |
| closing_down_median_s | 0.02 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 50.31 | 49.84 | **50.08** |
| pressure_share_pct | 29.60 | 27.54 | **28.57** |
| receptions_per_10min | 188.7 | 166.7 | **177.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.22 | **1.11** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 8 | 14 | **11** |
| shot_pct_of_high_turnovers | 9.26 | 26.59 | **17.93** |
| shots_within_10s_per_10min | 0.67 | 3.67 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.67 | **1.67** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 1 | 0.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.67 | **1.67** |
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
| carrier_episodes_per_10min | 21 | 13.33 | **17.17** |
| controlled_player_episodes_per_10min | 112 | 113.3 | **112.7** |
| episodes_per_10min | 146.7 | 146.7 | **146.7** |
| initiated_per_10min | 69 | 77.67 | **73.33** |
| off_ball_episodes_per_10min | 112.3 | 112.3 | **112.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45 | 33.33 | **39.17** |
| catches | 1.67 | 0.33 | **1** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3.67 | 1 | **2.33** |
| dive.down_max_ticks | 49.33 | 29.67 | **39.50** |
| dive.down_mean_ticks | 26.12 | 35.25 | **30.68** |
| dive.duration_max_ticks | 74.67 | 43.33 | **59** |
| dive.duration_mean_ticks | 43.20 | 49.50 | **46.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 44.33 | 14.33 | **29.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 50.33 | 14.67 | **32.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 4.33 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 4 | **3.17** |
| dive.live_ball_down_ticks | 52.67 | 23 | **37.83** |
| dive.live_ball_down_ticks_per_10min | 52.67 | 23 | **37.83** |
| dive.per_10min | 3.67 | 1 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 75.27 | 97 | **86.13** |
| excursion_mean_s | 0.92 | 1.00 | **0.96** |
| excursions_gt1s_per_10min | 1 | 1.33 | **1.17** |
| gathers | 2 | 0.33 | **1.17** |
| goals_conceded | 1.67 | 0.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.63 | 0.18 | **0.91** |
| hands.hold_mean_s | 1.42 | 0.55 | **0.99** |
| hands.holds | 2 | 0.33 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.78 | 1.30 | **1.54** |
| line_dist_max_m | 7.39 | 7.80 | **7.59** |
| line_dist_mean_m | 4.42 | 4.63 | **4.53** |
| parries | 1.67 | 0.67 | **1.17** |
| parry_central_rest_pct | 0 | 50 | **25** |
| pct_outside_6yd | 0.40 | 0.51 | **0.46** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 3 | **2.83** |
| rush_per_10min | 2.67 | 3 | **2.83** |
| saves | 3.67 | 1 | **2.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.00 | 21.56 | **19.28** |
| attacking.anchor_dist_m.forward | 24.78 | 21.21 | **22.99** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.98 | 18.37 | **17.17** |
| attacking.anchor_dist_shape_m.defender | 14.55 | 15.70 | **15.13** |
| attacking.anchor_dist_shape_m.forward | 18.55 | 16.50 | **17.53** |
| attacking.anchor_dist_shape_m.midfielder | 9.55 | 12.25 | **10.90** |
| attacking.bbox_area_m2 | 1787.1 | 1838.4 | **1812.7** |
| attacking.bbox_depth_m | 40.18 | 39.99 | **40.09** |
| attacking.bbox_width_m | 43.41 | 44.79 | **44.10** |
| attacking.length_m | 40.18 | 39.99 | **40.09** |
| attacking.nearest_mate_mean_m | 11.86 | 11.95 | **11.90** |
| attacking.nearest_mate_p10_m | 6.09 | 5.81 | **5.95** |
| attacking.pct_of_open_play | 48.31 | 51.69 | **50** |
| attacking.stretch_m | 18.64 | 18.96 | **18.80** |
| attacking.width_m | 43.41 | 44.79 | **44.10** |
| defending.anchor_dist_m.defender | 15.84 | 19.09 | **17.46** |
| defending.anchor_dist_m.forward | 28.40 | 23.43 | **25.92** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.47 | **2.49** |
| defending.anchor_dist_m.midfielder | 17.43 | 17.66 | **17.55** |
| defending.anchor_dist_shape_m.defender | 15.53 | 16.03 | **15.78** |
| defending.anchor_dist_shape_m.forward | 19.82 | 17.61 | **18.71** |
| defending.anchor_dist_shape_m.midfielder | 9.42 | 11.52 | **10.47** |
| defending.bbox_area_m2 | 1367.0 | 1410.4 | **1388.7** |
| defending.bbox_depth_m | 35.67 | 35.73 | **35.70** |
| defending.bbox_width_m | 36.98 | 37.64 | **37.31** |
| defending.length_m | 35.67 | 35.73 | **35.70** |
| defending.line_x_std_m | 4.60 | 5.10 | **4.85** |
| defending.line_x_variance_m2 | 39.36 | 47.82 | **43.59** |
| defending.nearest_mate_mean_m | 10.38 | 10.41 | **10.39** |
| defending.nearest_mate_p10_m | 5.78 | 5.57 | **5.68** |
| defending.pct_of_open_play | 51.69 | 48.31 | **50** |
| defending.pct_outfield_behind_ball | 68.46 | 73.01 | **70.73** |
| defending.stretch_m | 16.12 | 16.35 | **16.24** |
| defending.swarm2_pct | 0.12 | 2.79 | **1.45** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.98 | 37.64 | **37.31** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33 | 27.67 | **30.33** |
| counterpress_pct | 52.38 | 64.64 | **58.51** |
| forward_recovery_speed_mps_0_5s | 6.82 | 6.97 | **6.89** |
| forward_sprint_share_0_5s | 63.83 | 66.81 | **65.32** |
| forward_sprint_share_0_5s_7mps | 55.52 | 57.85 | **56.69** |
| forwards_staying_high_mean | 1.75 | 1 | **1.38** |
| in_shape_at_turnover_pct | 59.72 | 66.97 | **63.34** |
| mid_recovery_speed_mps_0_5s | 6.10 | 6.16 | **6.13** |
| mid_sprint_share_0_5s | 54.32 | 53.37 | **53.85** |
| mid_sprint_share_0_5s_7mps | 42.27 | 43.32 | **42.79** |
| outfield_stamina_end_permille | 890.3 | 883.2 | **886.8** |
| pct_outfield_behind_ball_at_3s | 70.04 | 79.33 | **74.69** |
| pct_outfield_behind_ball_at_6s | 69.37 | 84.05 | **76.71** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.11 | 18.93 | **12.52** |
| time_to_shape_s | 0.86 | 0.80 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.53 | 20.87 | **20.70** |
| time_to_shape_static_s | 0.55 | 0.59 | **0.57** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.37 | 17.69 | **17.53** |
| cluster_pct | 3.97 | 6.08 | **5.02** |
| depth_m | 39.35 | 38.61 | **38.98** |
| forward_options_mean | 0.60 | 0.49 | **0.54** |
| nearest_option_dist_m | 12.94 | 13.15 | **13.05** |
| open_options_mean | 3.37 | 3.22 | **3.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.67 | 67.75 | **68.21** |
| passes_completed_tracked | 110.7 | 131 | **120.8** |
| release_pass_completed_pct | 26.67 | 60.74 | **43.70** |
| releases_per_10min | 4.67 | 6.33 | **5.50** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 1.67 | **1** |
| ticks_with_le1_option_pct | 25.47 | 28.68 | **27.08** |
| width_m | 43.16 | 43.77 | **43.46** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.35 | 10.23 | **10.29** |
| accel_gt10_pct | 36.70 | 36.19 | **36.45** |
| accel_mean_mps2 | 10.32 | 10.21 | **10.27** |
| class_time_pct.0 | 6.36 | 6.36 | **6.36** |
| class_time_pct.1 | 2.83 | 3.08 | **2.95** |
| class_time_pct.2 | 72.12 | 71.19 | **71.66** |
| class_time_pct.3 | 18.69 | 19.36 | **19.03** |
| dspeed_max_mps_per_tick | 6.79 | 6.63 | **6.71** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.83 | **3.81** |
| heading_change_pct.0_10 | 98.60 | 98.63 | **98.62** |
| heading_change_pct.10_45 | 1.39 | 1.36 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.14 | 6.93 | **6.54** |
| lateral_accel_mean_mps2 | 6.19 | 6.22 | **6.20** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 91.56 | 103.1 | **97.35** |
| side_flips_by_class.0_share_pct | 37.07 | 39.49 | **38.28** |
| side_flips_by_class.1_per_player_min | 33.22 | 30.95 | **32.08** |
| side_flips_by_class.1_share_pct | 5.98 | 5.71 | **5.85** |
| side_flips_by_class.2_per_player_min | 10.25 | 10.31 | **10.28** |
| side_flips_by_class.2_share_pct | 47.08 | 44.22 | **45.65** |
| side_flips_by_class.3_per_player_min | 8.30 | 9.08 | **8.69** |
| side_flips_by_class.3_share_pct | 9.86 | 10.58 | **10.22** |
| side_flips_cause.desired_per_player_min | 6.13 | 6.68 | **6.40** |
| side_flips_cause.filter_per_player_min | 7.99 | 8.24 | **8.11** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.85 | **0.84** |
| side_flips_cause.sampler_per_player_min | 0.76 | 0.85 | **0.80** |
| side_flips_per_player_min | 15.70 | 16.61 | **16.16** |
| side_flips_schmitt_per_player_min | 34.50 | 34.38 | **34.44** |
| side_flips_speed_ge3_per_player_min | 17.29 | 18.36 | **17.83** |
| side_flips_speed_lt3_per_player_min | 10.48 | 10.81 | **10.64** |
| speed_oscillation_pct | 3.61 | 3.59 | **3.60** |
| turn_rate_mean_deg_per_s | 81.50 | 80.75 | **81.13** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 12.47 | 11.67 | **12.07** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.16 | 12.64 | **13.40** |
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
| cruise_over72_pct | 38.70 | 40.27 | **39.49** |
| dual_chaser_pct_of_loose | 15.89 | 16.64 | **16.27** |
| dual_chaser_ticks_per_min | 369.1 | 386.5 | **377.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.12 | **0.06** |
| engagers3_ticks_per_min | 0 | 0.77 | **0.38** |
| mark_steal_per_defender_min | 0.21 | 0.19 | **0.20** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 27.67 | **26.33** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 22.67 | 23.67 | **23.17** |
| headers_shot | 1.33 | 3 | **2.17** |
| jumps_gk | 4 | 0.67 | **2.33** |
| jumps_outfield | 63.33 | 58.67 | **61** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.09 | 35.70 | 31-46 |
| width_m | 44.10 | 37.31 | 35-48 |
| stretch_m | 18.80 (outside) | 16.24 (outside) | 7-16 |
| nearest_mate_mean_m | 11.90 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.95 | 5.68 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `8056e47119c2ea56` | |
| 5 | `ba34fcc6e9cebd1f` | |
| 6 | `eadb4ea5f1a5ada9` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.30, shots_total = 8.67, ticks_simulated = 37008.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.67 | **2** |
| goals | 1.33 | 0.33 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.66 | 83.08 | **82.37** |
| possession_pct | 52.64 | 47.36 | **50** |
| shots | 3.67 | 5 | **4.33** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 5 | **4.33** |
| goals_per_shot | 0.28 | 0.08 | **0.18** |
| mean_distance_m | 15.37 | 12.61 | **13.99** |
| outside_box_pct | 8.33 | 0 | **4.17** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.67 | 5.00 | **4.33** |
| sot_pct | 45 | 57.78 | **51.39** |
| xg | 0.83 | 0.78 | **0.80** |
| xg_per_10min | 0.83 | 0.78 | **0.80** |
| xg_per_shot | 0.20 | 0.15 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 187.0 | 178.0 | **182.5** |
| clearances_per_10min | 3.33 | 3.33 | **3.33** |
| completion.ground_pct | 89.26 | 90.86 | **90.06** |
| completion.lofted_pct | 33.86 | 34.39 | **34.12** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 94.19 | 92.47 | **93.33** |
| completion_pct | 79.05 | 78.93 | **78.99** |
| forward_share_pct | 60.64 | 61.06 | **60.85** |
| ground_share_pct | 45.10 | 47.48 | **46.29** |
| intercepted_pct | 17.55 | 16.91 | **17.23** |
| lofted_share_pct | 21.03 | 22.18 | **21.61** |
| mean_length_m | 15.37 | 15.32 | **15.34** |
| restart_passes_per_10min | 6.00 | 6.33 | **6.17** |
| switch_share_pct | 0 | 0.39 | **0.19** |
| through_share_pct | 33.87 | 30.34 | **32.10** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.00 | 25.33 | **23.17** |
| interceptions_per_10min | 30.00 | 32.66 | **31.33** |
| tackle_attempts_per_10min | 26.33 | 31.00 | **28.66** |
| tackle_success_pct | 69.62 | 59.42 | **64.52** |
| tackles_won_per_10min | 18.00 | 18.67 | **18.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.34 | **0.31** |
| closing_down_median_s | 0.02 | 0.02 | **0.02** |
| closing_down_unpressed_pct | 56.83 | 53.95 | **55.39** |
| pressure_share_pct | 27.75 | 29.72 | **28.74** |
| receptions_per_10min | 195.7 | 204.3 | **200.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.41 | 0 | **3.70** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 11.00 | 13.33 | **12.17** |
| shot_pct_of_high_turnovers | 13.12 | 16.96 | **15.04** |
| shots_within_10s_per_10min | 1.33 | 2.33 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 1.33 | **1.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.67 | **2** |
| fouls.challenge_per_10min | 1.00 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 1.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.67 | **2.00** |
| fouls_per_yellow | 1 | 3 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20.66 | 20.67 | **20.67** |
| controlled_player_episodes_per_10min | 108.0 | 109.3 | **108.7** |
| episodes_per_10min | 151.3 | 151.3 | **151.3** |
| initiated_per_10min | 75.33 | 76.00 | **75.66** |
| off_ball_episodes_per_10min | 110.0 | 110.0 | **110.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 50 | **36.11** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 3.33 | 1.33 | **2.33** |
| dive.down_max_ticks | 55.67 | 18 | **36.83** |
| dive.down_mean_ticks | 35.92 | 24 | **29.96** |
| dive.duration_max_ticks | 87.33 | 18 | **52.67** |
| dive.duration_mean_ticks | 53.42 | 26.67 | **40.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 8.33 | 44.44 | **26.39** |
| dive.live_ball_down.airborne_ticks_per_10min | 61.66 | 13.33 | **37.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 63.33 | 14.00 | **38.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.33 | 3.00 | **3.17** |
| dive.live_ball_down_ticks | 66.67 | 17 | **41.83** |
| dive.live_ball_down_ticks_per_10min | 66.66 | 17.00 | **41.83** |
| dive.per_10min | 3.33 | 1.33 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 107.6 | 57.33 | **82.46** |
| excursion_mean_s | 0.93 | 0.97 | **0.95** |
| excursions_gt1s_per_10min | 1.00 | 1.67 | **1.33** |
| gathers | 0.67 | 0.33 | **0.50** |
| goals_conceded | 0.33 | 1.33 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.99 | 0.33 | **0.66** |
| hands.hold_mean_s | 1.48 | 1 | **1.24** |
| hands.holds | 0.67 | 0.33 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 1.73 | 1.49 | **1.61** |
| line_dist_max_m | 7.40 | 7.62 | **7.51** |
| line_dist_mean_m | 4.58 | 4.59 | **4.59** |
| parries | 2.33 | 0.33 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.55 | 0.57 | **0.56** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 3.67 | **3.50** |
| rush_per_10min | 3.33 | 3.67 | **3.50** |
| saves | 3 | 0.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.03 | 19.89 | **19.46** |
| attacking.anchor_dist_m.forward | 24.87 | 24.22 | **24.55** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.33 | 16.16 | **16.74** |
| attacking.anchor_dist_shape_m.defender | 15.33 | 15.84 | **15.59** |
| attacking.anchor_dist_shape_m.forward | 19.15 | 19.76 | **19.46** |
| attacking.anchor_dist_shape_m.midfielder | 11.37 | 10.41 | **10.89** |
| attacking.bbox_area_m2 | 1753.0 | 1720.2 | **1736.6** |
| attacking.bbox_depth_m | 39.22 | 37.91 | **38.56** |
| attacking.bbox_width_m | 43.53 | 44.14 | **43.83** |
| attacking.length_m | 39.22 | 37.91 | **38.56** |
| attacking.nearest_mate_mean_m | 11.64 | 11.49 | **11.56** |
| attacking.nearest_mate_p10_m | 5.67 | 5.46 | **5.57** |
| attacking.pct_of_open_play | 51.66 | 48.34 | **50** |
| attacking.stretch_m | 18.46 | 18.23 | **18.35** |
| attacking.width_m | 43.53 | 44.14 | **43.83** |
| defending.anchor_dist_m.defender | 17.15 | 18.74 | **17.94** |
| defending.anchor_dist_m.forward | 27.36 | 26.41 | **26.88** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.46 | **2.47** |
| defending.anchor_dist_m.midfielder | 17.26 | 17.24 | **17.25** |
| defending.anchor_dist_shape_m.defender | 16.41 | 16.63 | **16.52** |
| defending.anchor_dist_shape_m.forward | 20.21 | 19.84 | **20.03** |
| defending.anchor_dist_shape_m.midfielder | 11.48 | 10.65 | **11.07** |
| defending.bbox_area_m2 | 1370.3 | 1404.3 | **1387.3** |
| defending.bbox_depth_m | 35.06 | 35.04 | **35.05** |
| defending.bbox_width_m | 37.61 | 38.25 | **37.93** |
| defending.length_m | 35.06 | 35.04 | **35.05** |
| defending.line_x_std_m | 5.42 | 5.38 | **5.40** |
| defending.line_x_variance_m2 | 51.05 | 48.17 | **49.61** |
| defending.nearest_mate_mean_m | 10.31 | 10.37 | **10.34** |
| defending.nearest_mate_p10_m | 5.33 | 5.16 | **5.24** |
| defending.pct_of_open_play | 48.34 | 51.66 | **50** |
| defending.pct_outfield_behind_ball | 70.95 | 68.07 | **69.51** |
| defending.stretch_m | 16.24 | 16.15 | **16.20** |
| defending.swarm2_pct | 3.49 | 4.37 | **3.93** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 37.61 | 38.25 | **37.93** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.00 | 28.66 | **30.83** |
| counterpress_pct | 66.37 | 58.37 | **62.37** |
| forward_recovery_speed_mps_0_5s | 7.04 | 6.90 | **6.97** |
| forward_sprint_share_0_5s | 68.12 | 64.45 | **66.28** |
| forward_sprint_share_0_5s_7mps | 59.33 | 56.55 | **57.94** |
| forwards_staying_high_mean | 1.38 | 1.72 | **1.55** |
| in_shape_at_turnover_pct | 62.61 | 65.69 | **64.15** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.17 | **6.18** |
| mid_sprint_share_0_5s | 55.53 | 55.30 | **55.42** |
| mid_sprint_share_0_5s_7mps | 43.26 | 43.63 | **43.44** |
| outfield_stamina_end_permille | 877.5 | 880.5 | **879.0** |
| pct_outfield_behind_ball_at_3s | 69.57 | 69.71 | **69.64** |
| pct_outfield_behind_ball_at_6s | 76.84 | 72.40 | **74.62** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.21 | 16.44 | **15.83** |
| time_to_shape_s | 0.72 | 0.86 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.63 | 28.82 | **27.23** |
| time_to_shape_static_s | 0.47 | 0.67 | **0.57** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.58 | 16.78 | **17.68** |
| cluster_pct | 5.39 | 6.52 | **5.95** |
| depth_m | 39.05 | 37.16 | **38.11** |
| forward_options_mean | 0.45 | 0.52 | **0.49** |
| nearest_option_dist_m | 13.49 | 13.13 | **13.31** |
| open_options_mean | 3.06 | 3.31 | **3.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.59 | 70.34 | **70.46** |
| passes_completed_tracked | 149 | 140.3 | **144.7** |
| release_pass_completed_pct | 36.11 | 33.33 | **34.72** |
| releases_per_10min | 5.00 | 2.67 | **3.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.00 | **0.83** |
| ticks_with_le1_option_pct | 29.39 | 29.43 | **29.41** |
| width_m | 43.71 | 43.46 | **43.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.52 | 10.37 | **10.45** |
| accel_gt10_pct | 37.47 | 36.70 | **37.08** |
| accel_mean_mps2 | 10.48 | 10.33 | **10.40** |
| class_time_pct.0 | 6.47 | 6.22 | **6.34** |
| class_time_pct.1 | 3.61 | 3.48 | **3.55** |
| class_time_pct.2 | 70.31 | 71.82 | **71.06** |
| class_time_pct.3 | 19.62 | 18.48 | **19.05** |
| dspeed_max_mps_per_tick | 6.32 | 6.60 | **6.46** |
| heading_change_p95_deg_per_tick_gt3mps | 3.87 | 3.80 | **3.84** |
| heading_change_pct.0_10 | 98.56 | 98.62 | **98.59** |
| heading_change_pct.10_45 | 1.43 | 1.37 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.06 | 6.92 | **6.99** |
| lateral_accel_mean_mps2 | 6.40 | 6.24 | **6.32** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.2 | 102.8 | **102.5** |
| side_flips_by_class.0_share_pct | 37.46 | 36.82 | **37.14** |
| side_flips_by_class.1_per_player_min | 36.07 | 35.56 | **35.82** |
| side_flips_by_class.1_share_pct | 7.39 | 7.13 | **7.26** |
| side_flips_by_class.2_per_player_min | 11.08 | 11.21 | **11.14** |
| side_flips_by_class.2_share_pct | 44.16 | 46.28 | **45.22** |
| side_flips_by_class.3_per_player_min | 9.87 | 9.19 | **9.53** |
| side_flips_by_class.3_share_pct | 10.98 | 9.77 | **10.38** |
| side_flips_cause.desired_per_player_min | 6.91 | 6.57 | **6.74** |
| side_flips_cause.filter_per_player_min | 8.97 | 8.81 | **8.89** |
| side_flips_cause.limiter_per_player_min | 0.84 | 1.01 | **0.92** |
| side_flips_cause.sampler_per_player_min | 0.92 | 0.99 | **0.95** |
| side_flips_per_player_min | 17.64 | 17.38 | **17.51** |
| side_flips_schmitt_per_player_min | 37.36 | 36.65 | **37.01** |
| side_flips_speed_ge3_per_player_min | 19.42 | 18.99 | **19.20** |
| side_flips_speed_lt3_per_player_min | 11.70 | 11.84 | **11.77** |
| speed_oscillation_pct | 3.71 | 3.79 | **3.75** |
| turn_rate_mean_deg_per_s | 83.78 | 80.85 | **82.32** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.27 | 0.27 | **0.27** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 12.34 | 12.18 | **12.26** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 15.25 | 13.34 | **14.30** |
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
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.05 | 0.07 | **0.06** |
| teammate.events_per_min | 0.07 | 0.13 | **0.10** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.13 | **0.10** |
| teammate.ticks_per_min | 0.07 | 0.20 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.80 | 10.80 | **10.80** |
| depth.restart_onset_episodes_per_10min | 2 | 2 | **2** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 2 | 2 | **2** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.42 | 41.37 | **40.39** |
| dual_chaser_pct_of_loose | 18.54 | 17.54 | **18.04** |
| dual_chaser_ticks_per_min | 430.3 | 406.9 | **418.6** |
| engagers3_pct_of_carrier_ticks | 0.23 | 0.01 | **0.12** |
| engagers3_ticks_per_min | 1.40 | 0.07 | **0.73** |
| mark_steal_per_defender_min | 0.10 | 0.18 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.33 | 24.67 | **23** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 19 | 22.33 | **20.67** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 3 | 0.67 | **1.83** |
| jumps_outfield | 51.67 | 49.67 | **50.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.56 | 35.05 | 31-46 |
| width_m | 43.83 | 37.93 | 35-48 |
| stretch_m | 18.35 (outside) | 16.20 (outside) | 7-16 |
| nearest_mate_mean_m | 11.56 | 10.34 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.57 | 5.24 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `7067020b502b611c` | |
| 5 | `efdb8f80bce75536` | |
| 6 | `490828656c361658` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 97.63, shots_total = 7.33, ticks_simulated = 36875.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 0.67 | **1.33** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.15 | 79.07 | **79.61** |
| possession_pct | 51.98 | 48.02 | **50** |
| shots | 4 | 3.33 | **3.67** |
| shots_on_target | 2 | 1.67 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3.33 | **3.67** |
| goals_per_shot | 0.11 | 0.25 | **0.18** |
| mean_distance_m | 15.02 | 14.63 | **14.82** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 4 | 3.33 | **3.67** |
| sot_pct | 46.83 | 50 | **48.41** |
| xg | 0.74 | 0.53 | **0.63** |
| xg_per_10min | 0.74 | 0.53 | **0.63** |
| xg_per_shot | 0.16 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.7 | 181.7 | **179.7** |
| clearances_per_10min | 2.33 | 3 | **2.67** |
| completion.ground_pct | 89.47 | 87.03 | **88.25** |
| completion.lofted_pct | 36.73 | 35.19 | **35.96** |
| completion.switch_pct | NaN | 33.33 | **33.33** |
| completion.through_pct | 90.16 | 89.41 | **89.78** |
| completion_pct | 76.51 | 74.75 | **75.63** |
| forward_share_pct | 60.29 | 56.87 | **58.58** |
| ground_share_pct | 42.52 | 42.69 | **42.61** |
| intercepted_pct | 18.42 | 21.77 | **20.09** |
| lofted_share_pct | 25.52 | 25.08 | **25.30** |
| mean_length_m | 15.97 | 15.87 | **15.92** |
| restart_passes_per_10min | 5.33 | 9 | **7.17** |
| switch_share_pct | 0 | 0.55 | **0.28** |
| through_share_pct | 31.96 | 32.23 | **32.09** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 30.67 | 24.67 | **27.67** |
| interceptions_per_10min | 39.67 | 32.67 | **36.17** |
| tackle_attempts_per_10min | 20 | 31 | **25.50** |
| tackle_success_pct | 81.98 | 68.56 | **75.27** |
| tackles_won_per_10min | 16.33 | 21 | **18.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.23 | 0.29 | **0.26** |
| closing_down_median_s | 0.01 | 0.02 | **0.01** |
| closing_down_unpressed_pct | 57.32 | 49.40 | **53.36** |
| pressure_share_pct | 25.24 | 29.99 | **27.62** |
| receptions_per_10min | 197.3 | 195 | **196.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.22 | **1.11** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 14 | 13.67 | **13.83** |
| shot_pct_of_high_turnovers | 13.01 | 8.28 | **10.65** |
| shots_within_10s_per_10min | 2 | 1.33 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 0.67 | **1.33** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.67 | 0 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 0.67 | **1.33** |
| fouls_per_yellow | 3 | 2 | **2.50** |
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
| carrier_episodes_per_10min | 23 | 17.67 | **20.33** |
| controlled_player_episodes_per_10min | 118.3 | 114.7 | **116.5** |
| episodes_per_10min | 158 | 158 | **158** |
| initiated_per_10min | 70.33 | 87.67 | **79** |
| off_ball_episodes_per_10min | 117.3 | 117.3 | **117.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 75 | **75** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 1.33 | 2 | **1.67** |
| dive.down_max_ticks | 37 | 37 | **37** |
| dive.down_mean_ticks | 31.50 | 37.38 | **34.44** |
| dive.duration_max_ticks | 53.33 | 57 | **55.17** |
| dive.duration_mean_ticks | 45 | 55 | **50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 21.67 | 20.67 | **21.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22 | 21 | **21.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 1.33 | **1** |
| dive.live_ball_down_ticks | 22.67 | 22.33 | **22.50** |
| dive.live_ball_down_ticks_per_10min | 22.67 | 22.33 | **22.50** |
| dive.per_10min | 1.33 | 2 | **1.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 90.33 | 107 | **98.67** |
| excursion_mean_s | 0.90 | 0.55 | **0.72** |
| excursions_gt1s_per_10min | 1 | 0.67 | **0.83** |
| gathers | 0.67 | 1 | **0.83** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.25 | 1.77 | **1.51** |
| hands.hold_mean_s | 1.88 | 2.08 | **1.98** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.58 | 1.17 | **1.38** |
| line_dist_max_m | 7.59 | 6.88 | **7.23** |
| line_dist_mean_m | 4.60 | 4.56 | **4.58** |
| parries | 0.33 | 0.67 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.39 | 0.33 | **0.36** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 2.67 | **2.67** |
| rush_per_10min | 2.67 | 2.67 | **2.67** |
| saves | 1 | 1.67 | **1.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.49 | 18.64 | **19.07** |
| attacking.anchor_dist_m.forward | 23.82 | 23.27 | **23.54** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.24 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.15 | 17.00 | **16.57** |
| attacking.anchor_dist_shape_m.defender | 15.80 | 14.66 | **15.23** |
| attacking.anchor_dist_shape_m.forward | 18.85 | 18.73 | **18.79** |
| attacking.anchor_dist_shape_m.midfielder | 10.62 | 11.61 | **11.12** |
| attacking.bbox_area_m2 | 1762.4 | 1779.9 | **1771.1** |
| attacking.bbox_depth_m | 39.44 | 38.73 | **39.08** |
| attacking.bbox_width_m | 43.64 | 44.71 | **44.18** |
| attacking.length_m | 39.44 | 38.73 | **39.08** |
| attacking.nearest_mate_mean_m | 11.80 | 11.82 | **11.81** |
| attacking.nearest_mate_p10_m | 6.20 | 5.64 | **5.92** |
| attacking.pct_of_open_play | 50.01 | 49.99 | **50** |
| attacking.stretch_m | 18.63 | 18.63 | **18.63** |
| attacking.width_m | 43.64 | 44.71 | **44.18** |
| defending.anchor_dist_m.defender | 18.02 | 17.28 | **17.65** |
| defending.anchor_dist_m.forward | 26.30 | 26.65 | **26.48** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.47 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.23 | 17.14 | **16.68** |
| defending.anchor_dist_shape_m.defender | 16.77 | 15.72 | **16.25** |
| defending.anchor_dist_shape_m.forward | 20.29 | 20.23 | **20.26** |
| defending.anchor_dist_shape_m.midfielder | 10.57 | 11.33 | **10.95** |
| defending.bbox_area_m2 | 1441.7 | 1358.0 | **1399.9** |
| defending.bbox_depth_m | 36.55 | 34.41 | **35.48** |
| defending.bbox_width_m | 38.04 | 37.77 | **37.91** |
| defending.length_m | 36.55 | 34.41 | **35.48** |
| defending.line_x_std_m | 5.47 | 4.90 | **5.18** |
| defending.line_x_variance_m2 | 52.63 | 41.46 | **47.05** |
| defending.nearest_mate_mean_m | 10.76 | 10.13 | **10.45** |
| defending.nearest_mate_p10_m | 6.09 | 5.12 | **5.61** |
| defending.pct_of_open_play | 49.99 | 50.01 | **50** |
| defending.pct_outfield_behind_ball | 71.59 | 68.54 | **70.06** |
| defending.stretch_m | 16.60 | 15.93 | **16.26** |
| defending.swarm2_pct | 1.14 | 3.73 | **2.43** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.04 | 37.77 | **37.91** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.67 | 35 | **33.33** |
| counterpress_pct | 73.38 | 64.74 | **69.06** |
| forward_recovery_speed_mps_0_5s | 6.67 | 6.75 | **6.71** |
| forward_sprint_share_0_5s | 61.49 | 62.73 | **62.11** |
| forward_sprint_share_0_5s_7mps | 52.72 | 54.52 | **53.62** |
| forwards_staying_high_mean | 1.99 | 1.62 | **1.81** |
| in_shape_at_turnover_pct | 59.40 | 58.19 | **58.79** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.25 | **6.16** |
| mid_sprint_share_0_5s | 53.53 | 56.64 | **55.09** |
| mid_sprint_share_0_5s_7mps | 40.65 | 44.48 | **42.56** |
| outfield_stamina_end_permille | 872.4 | 869.8 | **871.1** |
| pct_outfield_behind_ball_at_3s | 72.62 | 65.31 | **68.96** |
| pct_outfield_behind_ball_at_6s | 70.67 | 74.09 | **72.38** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.70 | 19.24 | **17.47** |
| time_to_shape_s | 0.79 | 0.97 | **0.88** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.37 | 21.66 | **21.52** |
| time_to_shape_static_s | 0.88 | 1.07 | **0.98** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.01 | 14.68 | **15.34** |
| cluster_pct | 5.01 | 7.37 | **6.19** |
| depth_m | 38.28 | 37.66 | **37.97** |
| forward_options_mean | 0.52 | 0.62 | **0.57** |
| nearest_option_dist_m | 12.94 | 13.28 | **13.11** |
| open_options_mean | 3.25 | 3.47 | **3.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.21 | 74.70 | **67.45** |
| passes_completed_tracked | 134.7 | 135.7 | **135.2** |
| release_pass_completed_pct | 20.63 | 41.67 | **31.15** |
| releases_per_10min | 5.33 | 2 | **3.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 30.08 | 24.13 | **27.10** |
| width_m | 42.75 | 43.92 | **43.33** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.51 | 10.61 | **10.56** |
| accel_gt10_pct | 37.29 | 37.70 | **37.50** |
| accel_mean_mps2 | 10.46 | 10.57 | **10.51** |
| class_time_pct.0 | 6.57 | 6.52 | **6.54** |
| class_time_pct.1 | 2.92 | 3.44 | **3.18** |
| class_time_pct.2 | 70.79 | 71.81 | **71.30** |
| class_time_pct.3 | 19.72 | 18.23 | **18.97** |
| dspeed_max_mps_per_tick | 6.55 | 6.79 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.84 | 3.78 | **3.81** |
| heading_change_pct.0_10 | 98.62 | 98.58 | **98.60** |
| heading_change_pct.10_45 | 1.37 | 1.41 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.70 | 6.92 | **6.81** |
| lateral_accel_mean_mps2 | 6.41 | 6.38 | **6.40** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 97.02 | 104.4 | **100.7** |
| side_flips_by_class.0_share_pct | 37.35 | 38.52 | **37.93** |
| side_flips_by_class.1_per_player_min | 39.22 | 37.76 | **38.49** |
| side_flips_by_class.1_share_pct | 6.67 | 7.38 | **7.03** |
| side_flips_by_class.2_per_player_min | 11.11 | 10.86 | **10.98** |
| side_flips_by_class.2_share_pct | 46.16 | 44.30 | **45.23** |
| side_flips_by_class.3_per_player_min | 8.49 | 9.49 | **8.99** |
| side_flips_by_class.3_share_pct | 9.82 | 9.80 | **9.81** |
| side_flips_cause.desired_per_player_min | 6.54 | 6.99 | **6.76** |
| side_flips_cause.filter_per_player_min | 8.80 | 8.85 | **8.82** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.95 | **0.89** |
| side_flips_cause.sampler_per_player_min | 0.88 | 0.83 | **0.85** |
| side_flips_per_player_min | 17.04 | 17.62 | **17.33** |
| side_flips_schmitt_per_player_min | 37.35 | 37.11 | **37.23** |
| side_flips_speed_ge3_per_player_min | 18.63 | 19.39 | **19.01** |
| side_flips_speed_lt3_per_player_min | 11.38 | 11.22 | **11.30** |
| speed_oscillation_pct | 3.59 | 3.81 | **3.70** |
| turn_rate_mean_deg_per_s | 82.65 | 82.13 | **82.39** |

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
| correction_vel_corrected_p99_mps | 12.67 | 11.92 | **12.30** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.95 | 12.81 | **12.88** |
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
| cruise_over72_pct | 39.85 | 41.27 | **40.56** |
| dual_chaser_pct_of_loose | 14.88 | 17.72 | **16.30** |
| dual_chaser_ticks_per_min | 368.2 | 438.6 | **403.4** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.21 | **0.12** |
| engagers3_ticks_per_min | 0.13 | 1.20 | **0.67** |
| mark_steal_per_defender_min | 0.11 | 0.14 | **0.12** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 28 | 24.67 | **26.33** |
| headers_clear | 1 | 1.33 | **1.17** |
| headers_pass | 24.33 | 21.33 | **22.83** |
| headers_shot | 2.67 | 2 | **2.33** |
| jumps_gk | 1.33 | 2 | **1.67** |
| jumps_outfield | 58.33 | 61 | **59.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.08 | 35.48 | 31-46 |
| width_m | 44.18 | 37.91 | 35-48 |
| stretch_m | 18.63 (outside) | 16.26 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.92 | 5.61 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `47a2ccebb9dd7b06` | |
| 5 | `d86414a8d385159d` | |
| 6 | `18af9c9c3a18fbfb` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.47, shots_total = 7.67, ticks_simulated = 37318.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 2 | **2.17** |
| goals | 2 | 0.33 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 77.43 | 85.29 | **81.36** |
| possession_pct | 44.44 | 55.56 | **50** |
| shots | 4 | 3.67 | **3.83** |
| shots_on_target | 2.67 | 1.33 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3.67 | **3.83** |
| goals_per_shot | 0.52 | 0.11 | **0.32** |
| mean_distance_m | 9.92 | 13.64 | **11.78** |
| outside_box_pct | 0 | 6.67 | **3.33** |
| penalties | 0 | 0 | **0** |
| per_10min | 4 | 3.67 | **3.83** |
| sot_pct | 65.56 | 40 | **52.78** |
| xg | 1.19 | 0.58 | **0.88** |
| xg_per_10min | 1.19 | 0.58 | **0.88** |
| xg_per_shot | 0.30 | 0.17 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 172 | 139 | **155.5** |
| clearances_per_10min | 6.67 | 2.33 | **4.50** |
| completion.ground_pct | 89.52 | 84.54 | **87.03** |
| completion.lofted_pct | 41.86 | 36.51 | **39.18** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 88.23 | 89.63 | **88.93** |
| completion_pct | 76.72 | 80.04 | **78.38** |
| forward_share_pct | 56.60 | 66.93 | **61.76** |
| ground_share_pct | 46.36 | 62.32 | **54.34** |
| intercepted_pct | 17.06 | 17.58 | **17.32** |
| lofted_share_pct | 26.54 | 12.29 | **19.42** |
| mean_length_m | 15.78 | 14.34 | **15.06** |
| restart_passes_per_10min | 5.33 | 10 | **7.67** |
| switch_share_pct | 0.39 | 0 | **0.20** |
| through_share_pct | 27.10 | 25.39 | **26.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 26.33 | **22** |
| interceptions_per_10min | 24.33 | 29.33 | **26.83** |
| tackle_attempts_per_10min | 38 | 7 | **22.50** |
| tackle_success_pct | 71.98 | 96.67 | **84.32** |
| tackles_won_per_10min | 27.67 | 6.67 | **17.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.29 | **0.34** |
| closing_down_median_s | 0.10 | 0 | **0.05** |
| closing_down_unpressed_pct | 47.10 | 55.19 | **51.15** |
| pressure_share_pct | 36.09 | 31.46 | **33.77** |
| receptions_per_10min | 161 | 184.7 | **172.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.29 | 0 | **6.64** |
| goals_within_10s_per_10min | 1.67 | 0 | **0.83** |
| high_turnovers_won_per_10min | 12.33 | 6.67 | **9.50** |
| shot_pct_of_high_turnovers | 26.57 | 16.67 | **21.62** |
| shots_within_10s_per_10min | 3.33 | 0.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 1 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 2 | **2.17** |
| fouls.challenge_per_10min | 2.33 | 0.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 1.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 2 | **2.17** |
| fouls_per_yellow | 2 | 1 | **1.50** |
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
| carrier_episodes_per_10min | 12.33 | 25.67 | **19** |
| controlled_player_episodes_per_10min | 101 | 106.7 | **103.8** |
| episodes_per_10min | 146 | 146 | **146** |
| initiated_per_10min | 88 | 58 | **73** |
| off_ball_episodes_per_10min | 108 | 108 | **108** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 50 | **54.17** |
| catches | 1 | 0.33 | **0.67** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 1.33 | 2.33 | **1.83** |
| dive.down_max_ticks | 25 | 34 | **29.50** |
| dive.down_mean_ticks | 17.33 | 18.89 | **18.11** |
| dive.duration_max_ticks | 40.33 | 60 | **50.17** |
| dive.duration_mean_ticks | 32.83 | 36.56 | **34.69** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 11.11 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 20.33 | 9 | **14.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22.33 | 9.33 | **15.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5 | 3.33 | **4.17** |
| dive.live_ball_down_ticks | 27.33 | 12.67 | **20** |
| dive.live_ball_down_ticks_per_10min | 27.33 | 12.67 | **20** |
| dive.per_10min | 1.33 | 2.33 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.17 | 78.78 | **71.47** |
| excursion_mean_s | 0.56 | 1.09 | **0.83** |
| excursions_gt1s_per_10min | 0.33 | 1.67 | **1** |
| gathers | 1 | 1 | **1** |
| goals_conceded | 0.33 | 2 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.78 | 0.91 | **0.84** |
| hands.hold_mean_s | 0.83 | 1.11 | **0.97** |
| hands.holds | 1 | 1 | **1** |
| line_dist_at_conceded_shot_mean_m | 0.93 | 2.26 | **1.59** |
| line_dist_max_m | 7.23 | 7.95 | **7.59** |
| line_dist_mean_m | 4.55 | 4.55 | **4.55** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.54 | 0.66 | **0.60** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.33 | 3.67 | **4.50** |
| rush_per_10min | 5.33 | 3.67 | **4.50** |
| saves | 1.67 | 0.67 | **1.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.86 | 18.83 | **18.85** |
| attacking.anchor_dist_m.forward | 23.16 | 24.75 | **23.95** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.79 | 17.70 | **17.24** |
| attacking.anchor_dist_shape_m.defender | 15.08 | 14.66 | **14.87** |
| attacking.anchor_dist_shape_m.forward | 17.06 | 19.97 | **18.51** |
| attacking.anchor_dist_shape_m.midfielder | 10.20 | 11.62 | **10.91** |
| attacking.bbox_area_m2 | 1887.9 | 1747.3 | **1817.6** |
| attacking.bbox_depth_m | 41.36 | 38.55 | **39.95** |
| attacking.bbox_width_m | 44.57 | 43.74 | **44.15** |
| attacking.length_m | 41.36 | 38.55 | **39.95** |
| attacking.nearest_mate_mean_m | 12.17 | 11.44 | **11.81** |
| attacking.nearest_mate_p10_m | 6.10 | 5.62 | **5.86** |
| attacking.pct_of_open_play | 50.10 | 49.90 | **50** |
| attacking.stretch_m | 19.13 | 18.29 | **18.71** |
| attacking.width_m | 44.57 | 43.74 | **44.15** |
| defending.anchor_dist_m.defender | 17.33 | 18.61 | **17.97** |
| defending.anchor_dist_m.forward | 25.83 | 27.31 | **26.57** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.49 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.55 | 18.60 | **17.58** |
| defending.anchor_dist_shape_m.defender | 15.83 | 16.06 | **15.95** |
| defending.anchor_dist_shape_m.forward | 18.23 | 20.67 | **19.45** |
| defending.anchor_dist_shape_m.midfielder | 10.01 | 11.34 | **10.67** |
| defending.bbox_area_m2 | 1531.3 | 1317.1 | **1424.2** |
| defending.bbox_depth_m | 37.40 | 33.97 | **35.68** |
| defending.bbox_width_m | 38.98 | 37.05 | **38.02** |
| defending.length_m | 37.40 | 33.97 | **35.68** |
| defending.line_x_std_m | 5.93 | 4.78 | **5.35** |
| defending.line_x_variance_m2 | 61.55 | 41.96 | **51.75** |
| defending.nearest_mate_mean_m | 10.92 | 10.01 | **10.47** |
| defending.nearest_mate_p10_m | 5.41 | 5.49 | **5.45** |
| defending.pct_of_open_play | 49.90 | 50.10 | **50** |
| defending.pct_outfield_behind_ball | 69.05 | 73.33 | **71.19** |
| defending.stretch_m | 17.03 | 15.68 | **16.35** |
| defending.swarm2_pct | 4.86 | 0.16 | **2.51** |
| defending.swarm3_pct | 0.01 | 0 | **0.00** |
| defending.width_m | 38.98 | 37.05 | **38.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.33 | 38 | **28.17** |
| counterpress_pct | 61.96 | 44.41 | **53.19** |
| forward_recovery_speed_mps_0_5s | 6.82 | 6.76 | **6.79** |
| forward_sprint_share_0_5s | 64.36 | 63.29 | **63.82** |
| forward_sprint_share_0_5s_7mps | 55.90 | 54.80 | **55.35** |
| forwards_staying_high_mean | 1.29 | 1.51 | **1.40** |
| in_shape_at_turnover_pct | 65.17 | 56.25 | **60.71** |
| mid_recovery_speed_mps_0_5s | 5.75 | 6.12 | **5.93** |
| mid_sprint_share_0_5s | 48.50 | 54.26 | **51.38** |
| mid_sprint_share_0_5s_7mps | 39.01 | 42.87 | **40.94** |
| outfield_stamina_end_permille | 901.5 | 902.7 | **902.1** |
| pct_outfield_behind_ball_at_3s | 76.87 | 72.10 | **74.48** |
| pct_outfield_behind_ball_at_6s | 78.06 | 75.85 | **76.95** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.68 | 7.40 | **10.04** |
| time_to_shape_s | 0.63 | 0.88 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.28 | 20.41 | **21.84** |
| time_to_shape_static_s | 0.51 | 0.67 | **0.59** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.06 | 20.27 | **18.17** |
| cluster_pct | 4.16 | 5.85 | **5.01** |
| depth_m | 40.91 | 39.35 | **40.13** |
| forward_options_mean | 0.57 | 0.48 | **0.53** |
| nearest_option_dist_m | 13.49 | 12.76 | **13.13** |
| open_options_mean | 3.12 | 2.83 | **2.97** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.71 | 65.21 | **66.96** |
| passes_completed_tracked | 135 | 111.3 | **123.2** |
| release_pass_completed_pct | 26.67 | 50 | **38.33** |
| releases_per_10min | 5.67 | 1 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.33 | **0.33** |
| ticks_with_le1_option_pct | 30.67 | 35.67 | **33.17** |
| width_m | 44.05 | 44.79 | **44.42** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.34 | 10.09 | **10.22** |
| accel_gt10_pct | 36.64 | 35.40 | **36.02** |
| accel_mean_mps2 | 10.33 | 10.05 | **10.19** |
| class_time_pct.0 | 5.91 | 6.15 | **6.03** |
| class_time_pct.1 | 4.10 | 3.11 | **3.60** |
| class_time_pct.2 | 68.38 | 71.32 | **69.85** |
| class_time_pct.3 | 21.61 | 19.42 | **20.52** |
| dspeed_max_mps_per_tick | 6.34 | 6.40 | **6.37** |
| heading_change_p95_deg_per_tick_gt3mps | 3.87 | 3.80 | **3.83** |
| heading_change_pct.0_10 | 98.48 | 98.66 | **98.57** |
| heading_change_pct.10_45 | 1.51 | 1.34 | **1.42** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.53 | 5.83 | **6.18** |
| lateral_accel_mean_mps2 | 6.19 | 6.13 | **6.16** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 101.2 | 87.00 | **94.09** |
| side_flips_by_class.0_share_pct | 36.93 | 34.78 | **35.85** |
| side_flips_by_class.1_per_player_min | 27.00 | 31.70 | **29.35** |
| side_flips_by_class.1_share_pct | 6.84 | 6.42 | **6.63** |
| side_flips_by_class.2_per_player_min | 10.77 | 10.08 | **10.42** |
| side_flips_by_class.2_share_pct | 45.49 | 46.92 | **46.21** |
| side_flips_by_class.3_per_player_min | 8.12 | 9.36 | **8.74** |
| side_flips_by_class.3_share_pct | 10.75 | 11.88 | **11.31** |
| side_flips_cause.desired_per_player_min | 5.98 | 5.76 | **5.87** |
| side_flips_cause.filter_per_player_min | 8.35 | 8.15 | **8.25** |
| side_flips_cause.limiter_per_player_min | 0.88 | 0.67 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.98 | 0.77 | **0.87** |
| side_flips_per_player_min | 16.19 | 15.35 | **15.77** |
| side_flips_schmitt_per_player_min | 34.22 | 34.33 | **34.28** |
| side_flips_speed_ge3_per_player_min | 18.65 | 17.63 | **18.14** |
| side_flips_speed_lt3_per_player_min | 9.48 | 8.61 | **9.05** |
| speed_oscillation_pct | 3.62 | 3.57 | **3.59** |
| turn_rate_mean_deg_per_s | 83.51 | 81.42 | **82.47** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.37 | 0.37 | **0.37** |
| any.ticks_per_min | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 11.70 | 13.06 | **12.38** |
| correction_vel_corrected_pct | 0.06 | 0.05 | **0.06** |
| correction_vel_max_mps | 13.87 | 15.02 | **14.45** |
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
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.06 | 0 | **0.03** |
| teammate.events_per_min | 0.20 | 0 | **0.10** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.37 | 0 | **0.18** |
| teammate.ticks_per_min | 0.40 | 0 | **0.20** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.65 | 9.65 | **9.65** |
| depth.restart_onset_episodes_per_10min | 2 | 2 | **2** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt5cm_per_10min | 3 | 3 | **3** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.85 | 37.24 | **37.54** |
| dual_chaser_pct_of_loose | 15.63 | 17.56 | **16.59** |
| dual_chaser_ticks_per_min | 354.1 | 401.1 | **377.6** |
| engagers3_pct_of_carrier_ticks | 0.26 | 0 | **0.13** |
| engagers3_ticks_per_min | 2.10 | 0 | **1.05** |
| mark_steal_per_defender_min | 0.26 | 0.21 | **0.24** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18.33 | 15.67 | **17** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 17 | 14.67 | **15.83** |
| headers_shot | 0.67 | 0.67 | **0.67** |
| jumps_gk | 2 | 1.33 | **1.67** |
| jumps_outfield | 42.33 | 37.33 | **39.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.95 | 35.68 | 31-46 |
| width_m | 44.15 | 38.02 | 35-48 |
| stretch_m | 18.71 (outside) | 16.35 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.47 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.45 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `f35b9dfc63046115` | |
| 5 | `025b345667da095d` | |
| 6 | `2d219b240fb7bac3` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.46, shots_total = 9.33, ticks_simulated = 36988.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.67 | **1.33** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 84.86 | 77.86 | **81.36** |
| possession_pct | 56.61 | 43.39 | **50** |
| shots | 2 | 7.33 | **4.67** |
| shots_on_target | 1 | 4 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2 | 7.33 | **4.67** |
| goals_per_shot | 0 | 0.26 | **0.13** |
| mean_distance_m | 15.25 | 11.19 | **13.22** |
| outside_box_pct | 33.33 | 0 | **16.67** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 2.00 | 7.32 | **4.66** |
| sot_pct | 25 | 54.04 | **39.52** |
| xg | 0.69 | 1.34 | **1.02** |
| xg_per_10min | 0.69 | 1.34 | **1.02** |
| xg_per_shot | 0.21 | 0.25 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.8 | 179.1 | **157.0** |
| clearances_per_10min | 2.33 | 6.33 | **4.33** |
| completion.ground_pct | 86.85 | 90.36 | **88.61** |
| completion.lofted_pct | 40.07 | 37.03 | **38.55** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 88.04 | 95.85 | **91.95** |
| completion_pct | 81.34 | 77.20 | **79.27** |
| forward_share_pct | 69.00 | 55.90 | **62.45** |
| ground_share_pct | 62.13 | 44.43 | **53.28** |
| intercepted_pct | 16.87 | 17.41 | **17.14** |
| lofted_share_pct | 12.41 | 27.54 | **19.98** |
| mean_length_m | 14.94 | 15.77 | **15.35** |
| restart_passes_per_10min | 6.66 | 6.00 | **6.33** |
| switch_share_pct | 0 | 0.56 | **0.28** |
| through_share_pct | 25.45 | 28.03 | **26.74** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.97 | 18.31 | **23.64** |
| interceptions_per_10min | 30.97 | 22.64 | **26.81** |
| tackle_attempts_per_10min | 5.33 | 38.96 | **22.14** |
| tackle_success_pct | 85.56 | 69.39 | **77.47** |
| tackles_won_per_10min | 4.66 | 26.97 | **15.82** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.24 | 0.34 | **0.29** |
| closing_down_median_s | 0 | 0.12 | **0.06** |
| closing_down_unpressed_pct | 57.04 | 50.46 | **53.75** |
| pressure_share_pct | 31.36 | 35.71 | **33.53** |
| receptions_per_10min | 187.8 | 155.8 | **171.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 8.28 | **4.14** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 5.99 | 13.98 | **9.99** |
| shot_pct_of_high_turnovers | 3.70 | 30.82 | **17.26** |
| shots_within_10s_per_10min | 0.33 | 4.66 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 0.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.67 | **1.33** |
| fouls.challenge_per_10min | 0.67 | 1.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.67 | **1.33** |
| fouls_per_yellow | 2 | NaN | **2** |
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
| carrier_episodes_per_10min | 22.98 | 18.31 | **20.65** |
| controlled_player_episodes_per_10min | 100.2 | 94.23 | **97.23** |
| episodes_per_10min | 135.5 | 135.5 | **135.5** |
| initiated_per_10min | 62.94 | 72.59 | **67.76** |
| off_ball_episodes_per_10min | 94.23 | 94.23 | **94.23** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 69.05 | 33.33 | **51.19** |
| catches | 2.33 | 0.33 | **1.33** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3.67 | 1 | **2.33** |
| dive.down_max_ticks | 33 | 15.67 | **24.33** |
| dive.down_mean_ticks | 28.16 | 24.67 | **26.41** |
| dive.duration_max_ticks | 50 | 24 | **37** |
| dive.duration_mean_ticks | 48.54 | 38.33 | **43.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 57.54 | 16.67 | **37.11** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 65.86 | 17.33 | **41.60** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.67 | 2 | **2.33** |
| dive.live_ball_down_ticks | 68.67 | 19.33 | **44** |
| dive.live_ball_down_ticks_per_10min | 68.53 | 19.33 | **43.93** |
| dive.per_10min | 3.66 | 1 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 86.75 | 75.67 | **81.21** |
| excursion_mean_s | 0.58 | 0.60 | **0.59** |
| excursions_gt1s_per_10min | 1.00 | 0 | **0.50** |
| gathers | 2.67 | 0.33 | **1.50** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.63 | 0.79 | **1.21** |
| hands.hold_mean_s | 1.88 | 2.38 | **2.13** |
| hands.holds | 2.33 | 0.33 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.35 | 0 | **0.67** |
| line_dist_max_m | 6.50 | 7.09 | **6.80** |
| line_dist_mean_m | 4.39 | 4.61 | **4.50** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.41 | 0.48 | **0.45** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 4.67 | **3.50** |
| rush_per_10min | 2.33 | 4.66 | **3.50** |
| saves | 3.33 | 1 | **2.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.71 | 21.63 | **19.17** |
| attacking.anchor_dist_m.forward | 25.58 | 22.76 | **24.17** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.23 | **2.22** |
| attacking.anchor_dist_m.midfielder | 18.34 | 18.90 | **18.62** |
| attacking.anchor_dist_shape_m.defender | 14.11 | 15.78 | **14.94** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.09 | **18.20** |
| attacking.anchor_dist_shape_m.midfielder | 11.55 | 12.79 | **12.17** |
| attacking.bbox_area_m2 | 1750.2 | 1945.5 | **1847.9** |
| attacking.bbox_depth_m | 39.76 | 41.45 | **40.60** |
| attacking.bbox_width_m | 42.70 | 45.80 | **44.25** |
| attacking.length_m | 39.76 | 41.45 | **40.60** |
| attacking.nearest_mate_mean_m | 11.58 | 12.32 | **11.95** |
| attacking.nearest_mate_p10_m | 5.86 | 5.86 | **5.86** |
| attacking.pct_of_open_play | 50.20 | 49.80 | **50** |
| attacking.stretch_m | 18.46 | 19.52 | **18.99** |
| attacking.width_m | 42.70 | 45.80 | **44.25** |
| defending.anchor_dist_m.defender | 15.67 | 20.23 | **17.95** |
| defending.anchor_dist_m.forward | 28.48 | 24.46 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.52 | **2.52** |
| defending.anchor_dist_m.midfielder | 18.64 | 18.23 | **18.43** |
| defending.anchor_dist_shape_m.defender | 15.19 | 16.19 | **15.69** |
| defending.anchor_dist_shape_m.forward | 19.93 | 18.40 | **19.17** |
| defending.anchor_dist_shape_m.midfielder | 10.81 | 12.01 | **11.41** |
| defending.bbox_area_m2 | 1321.9 | 1573.2 | **1447.6** |
| defending.bbox_depth_m | 34.85 | 37.86 | **36.36** |
| defending.bbox_width_m | 36.64 | 39.38 | **38.01** |
| defending.length_m | 34.85 | 37.86 | **36.36** |
| defending.line_x_std_m | 4.63 | 5.68 | **5.16** |
| defending.line_x_variance_m2 | 41.52 | 56.41 | **48.96** |
| defending.nearest_mate_mean_m | 10.04 | 11.15 | **10.60** |
| defending.nearest_mate_p10_m | 5.77 | 5.41 | **5.59** |
| defending.pct_of_open_play | 49.80 | 50.20 | **50** |
| defending.pct_outfield_behind_ball | 72.50 | 70.04 | **71.27** |
| defending.stretch_m | 15.93 | 17.17 | **16.55** |
| defending.swarm2_pct | 0.20 | 5.82 | **3.01** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.64 | 39.38 | **38.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.96 | 12.32 | **25.14** |
| counterpress_pct | 33.67 | 60.46 | **47.06** |
| forward_recovery_speed_mps_0_5s | 6.67 | 6.83 | **6.75** |
| forward_sprint_share_0_5s | 61.31 | 64.69 | **63.00** |
| forward_sprint_share_0_5s_7mps | 52.34 | 56.33 | **54.34** |
| forwards_staying_high_mean | 1.45 | 1.22 | **1.33** |
| in_shape_at_turnover_pct | 52.19 | 40 | **46.10** |
| mid_recovery_speed_mps_0_5s | 6.15 | 5.86 | **6.00** |
| mid_sprint_share_0_5s | 55.09 | 50.36 | **52.73** |
| mid_sprint_share_0_5s_7mps | 43.49 | 39.64 | **41.56** |
| outfield_stamina_end_permille | 904.9 | 905.8 | **905.4** |
| pct_outfield_behind_ball_at_3s | 76.76 | 69.62 | **73.19** |
| pct_outfield_behind_ball_at_6s | 75.42 | 84.50 | **79.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 3.48 | 17.81 | **10.64** |
| time_to_shape_s | 0.91 | 1.34 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 9.69 | 30.39 | **20.04** |
| time_to_shape_static_s | 0.73 | 1.57 | **1.15** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.88 | 14.90 | **16.89** |
| cluster_pct | 4.10 | 8.27 | **6.18** |
| depth_m | 40.71 | 40.09 | **40.40** |
| forward_options_mean | 0.54 | 0.57 | **0.55** |
| nearest_option_dist_m | 12.68 | 13.20 | **12.94** |
| open_options_mean | 2.99 | 3.04 | **3.01** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.50 | 66.29 | **66.90** |
| passes_completed_tracked | 108.7 | 138.7 | **123.7** |
| release_pass_completed_pct | 25 | 72.22 | **48.61** |
| releases_per_10min | 1.33 | 2.66 | **2.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0 | **0** |
| ticks_with_le1_option_pct | 33.03 | 30.77 | **31.90** |
| width_m | 43.82 | 44.77 | **44.30** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.16 | 10.26 | **10.21** |
| accel_gt10_pct | 35.74 | 36.20 | **35.97** |
| accel_mean_mps2 | 10.11 | 10.25 | **10.18** |
| class_time_pct.0 | 6.31 | 5.83 | **6.07** |
| class_time_pct.1 | 2.97 | 3.90 | **3.44** |
| class_time_pct.2 | 70.60 | 67.90 | **69.25** |
| class_time_pct.3 | 20.11 | 22.37 | **21.24** |
| dspeed_max_mps_per_tick | 6.49 | 6.41 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 3.84 | 3.83 | **3.84** |
| heading_change_pct.0_10 | 98.59 | 98.54 | **98.57** |
| heading_change_pct.10_45 | 1.40 | 1.45 | **1.43** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.87 | 6.47 | **6.17** |
| lateral_accel_mean_mps2 | 6.14 | 6.14 | **6.14** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 85.29 | 103.7 | **94.50** |
| side_flips_by_class.0_share_pct | 35.42 | 37.46 | **36.44** |
| side_flips_by_class.1_per_player_min | 36.08 | 25.79 | **30.94** |
| side_flips_by_class.1_share_pct | 7.07 | 6.24 | **6.65** |
| side_flips_by_class.2_per_player_min | 9.86 | 10.67 | **10.27** |
| side_flips_by_class.2_share_pct | 45.91 | 44.96 | **45.44** |
| side_flips_by_class.3_per_player_min | 8.75 | 8.17 | **8.46** |
| side_flips_by_class.3_share_pct | 11.60 | 11.34 | **11.47** |
| side_flips_cause.desired_per_player_min | 5.73 | 6.25 | **5.99** |
| side_flips_cause.filter_per_player_min | 8.02 | 8.29 | **8.16** |
| side_flips_cause.limiter_per_player_min | 0.74 | 0.71 | **0.73** |
| side_flips_cause.sampler_per_player_min | 0.68 | 0.87 | **0.78** |
| side_flips_per_player_min | 15.18 | 16.12 | **15.65** |
| side_flips_schmitt_per_player_min | 34.45 | 34.88 | **34.67** |
| side_flips_speed_ge3_per_player_min | 17.12 | 18.86 | **17.99** |
| side_flips_speed_lt3_per_player_min | 9.58 | 9.01 | **9.29** |
| speed_oscillation_pct | 3.55 | 3.70 | **3.62** |
| turn_rate_mean_deg_per_s | 83.08 | 82.85 | **82.96** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 13.31 | 10.25 | **11.78** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 15.47 | 12.59 | **14.03** |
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
| depth.mean_cm | 9.57 | 9.57 | **9.57** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.07 | 37.59 | **36.33** |
| dual_chaser_pct_of_loose | 17.00 | 14.35 | **15.67** |
| dual_chaser_ticks_per_min | 399.6 | 337.8 | **368.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.21 | **0.10** |
| engagers3_ticks_per_min | 0 | 1.43 | **0.72** |
| mark_steal_per_defender_min | 0.14 | 0.13 | **0.14** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14 | 22 | **18** |
| headers_clear | 1.33 | 0 | **0.67** |
| headers_pass | 12.33 | 18.33 | **15.33** |
| headers_shot | 0.33 | 3.67 | **2** |
| jumps_gk | 3.67 | 1 | **2.33** |
| jumps_outfield | 37.33 | 39.67 | **38.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.60 | 36.36 | 31-46 |
| width_m | 44.25 | 38.01 | 35-48 |
| stretch_m | 18.99 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 11.95 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.59 | none published (in-possession mean near 9-10 m, estimate) |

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

