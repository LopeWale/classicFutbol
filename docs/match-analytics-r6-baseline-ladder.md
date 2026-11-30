# Match analytics: round-6 baseline, preset `ladder`

Round-6 baseline at commit `11c87ab` (gameplay identical to the PR #28 head), 3 seeds x 10-minute matches from seed 1, per team. Overall summary, files and how to rerun: `docs/match-analytics-r6-baseline-summary.md`. Data: `docs/match-analytics-r6-baseline-ladder.json`.

**Summary.** CPU vs CPU at different levels, both orientations, higher level's point of view. The ladder is inverted at the bottom: Professional loses all 6 matches to Semi-Pro (goal difference -5.33 in 5v5, -3.00 in 11v11) and Legendary loses 11 of 12 to Amateur (-6.00 and -3.00, under a fifth of the 11v11 shots). Only World Class over Professional has the right sign, and it is small (+0.83 and +0.33 goals per match).

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 3-0-3 | +0.00 (4.94) | +2.33 / -2.33 | 50 | 50 |
| 11v11 | professional vs semi_pro | 6 | 0-0-6 | -3.00 (1.26) | -2.33 / -3.67 | 17.35 | 16.84 |
| 11v11 | world_class vs professional | 6 | 2-4-0 | +0.33 (0.52) | +0.33 / +0.33 | 48.28 | 49.47 |
| 11v11 | legendary vs world_class | 6 | 1-4-1 | +0.00 (0.63) | +0.33 / -0.33 | 50 | 50 |
| 11v11 | legendary vs amateur | 6 | 1-0-5 | -3.00 (3.35) | -1.00 / -5.00 | 19.11 | 17.23 |
| 5v5 | semi_pro vs amateur | 6 | 3-0-3 | +0.00 (5.14) | -4.67 / +4.67 | 50 | 50 |
| 5v5 | professional vs semi_pro | 6 | 0-0-6 | -5.33 (2.58) | -5.00 / -5.67 | 42.84 | 38.87 |
| 5v5 | world_class vs professional | 6 | 3-2-1 | +0.83 (1.47) | +0.33 / +1.33 | 52.31 | 52.93 |
| 5v5 | legendary vs world_class | 6 | 3-0-3 | +0.00 (3.29) | -3.00 / +3.00 | 50 | 50 |
| 5v5 | legendary vs amateur | 6 | 0-0-6 | -6.00 (1.67) | -6.00 / -6.00 | 43.82 | 37.59 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 1 | H | 2-5 | 18-26 | 2.08-2.96 | 40.91 | 41.23 |
| 11v11 | semi_pro vs amateur | 2 | H | 9-3 | 33-18 | 3.93-2.55 | 64.71 | 60.66 |
| 11v11 | semi_pro vs amateur | 3 | H | 7-3 | 25-17 | 2.89-1.47 | 59.52 | 66.24 |
| 11v11 | semi_pro vs amateur | 1 | A | 5-2 | 26-18 | 2.96-2.08 | 59.09 | 58.77 |
| 11v11 | semi_pro vs amateur | 2 | A | 3-9 | 18-33 | 2.55-3.93 | 35.29 | 39.34 |
| 11v11 | semi_pro vs amateur | 3 | A | 3-7 | 17-25 | 1.47-2.89 | 40.48 | 33.76 |
| 11v11 | professional vs semi_pro | 1 | H | 2-3 | 9-27 | 0.88-2.47 | 25 | 26.38 |
| 11v11 | professional vs semi_pro | 2 | H | 0-3 | 1-34 | 0.09-2.60 | 2.86 | 3.37 |
| 11v11 | professional vs semi_pro | 3 | H | 0-3 | 4-26 | 0.23-2.41 | 13.33 | 8.63 |
| 11v11 | professional vs semi_pro | 1 | A | 0-5 | 8-27 | 0.79-3.30 | 22.86 | 19.39 |
| 11v11 | professional vs semi_pro | 2 | A | 0-3 | 11-23 | 1.04-1.89 | 32.35 | 35.51 |
| 11v11 | professional vs semi_pro | 3 | A | 0-3 | 2-24 | 0.19-2.23 | 7.69 | 7.74 |
| 11v11 | world_class vs professional | 1 | H | 1-0 | 6-14 | 0.47-0.92 | 30 | 33.91 |
| 11v11 | world_class vs professional | 2 | H | 0-0 | 7-6 | 0.62-0.42 | 53.85 | 59.32 |
| 11v11 | world_class vs professional | 3 | H | 0-0 | 10-11 | 0.60-1.02 | 47.62 | 37.05 |
| 11v11 | world_class vs professional | 1 | A | 1-0 | 7-4 | 0.40-0.18 | 63.64 | 69.13 |
| 11v11 | world_class vs professional | 2 | A | 0-0 | 5-15 | 0.38-1.04 | 25 | 26.64 |
| 11v11 | world_class vs professional | 3 | A | 0-0 | 16-7 | 1.14-0.47 | 69.57 | 70.75 |
| 11v11 | legendary vs world_class | 1 | H | 1-0 | 14-9 | 1.15-0.86 | 60.87 | 57.09 |
| 11v11 | legendary vs world_class | 2 | H | 0-0 | 4-12 | 0.25-0.79 | 25 | 23.83 |
| 11v11 | legendary vs world_class | 3 | H | 0-0 | 4-11 | 0.21-0.74 | 26.67 | 22.07 |
| 11v11 | legendary vs world_class | 1 | A | 0-1 | 9-14 | 0.86-1.15 | 39.13 | 42.91 |
| 11v11 | legendary vs world_class | 2 | A | 0-0 | 12-4 | 0.79-0.25 | 75 | 76.17 |
| 11v11 | legendary vs world_class | 3 | A | 0-0 | 11-4 | 0.74-0.21 | 73.33 | 77.93 |
| 11v11 | legendary vs amateur | 1 | H | 2-1 | 5-27 | 0.61-2.21 | 15.62 | 21.60 |
| 11v11 | legendary vs amateur | 2 | H | 0-3 | 8-38 | 0.59-3.75 | 17.39 | 13.52 |
| 11v11 | legendary vs amateur | 3 | H | 0-1 | 7-27 | 0.56-2.32 | 20.59 | 19.53 |
| 11v11 | legendary vs amateur | 1 | A | 0-7 | 5-24 | 0.37-2.95 | 17.24 | 11.20 |
| 11v11 | legendary vs amateur | 2 | A | 1-2 | 5-16 | 0.49-1.47 | 23.81 | 25.02 |
| 11v11 | legendary vs amateur | 3 | A | 0-7 | 6-24 | 0.40-2.78 | 20 | 12.52 |
| 5v5 | semi_pro vs amateur | 1 | H | 15-20 | 33-45 | 5.42-8.36 | 42.31 | 39.33 |
| 5v5 | semi_pro vs amateur | 2 | H | 14-19 | 43-36 | 7.35-5.98 | 54.43 | 55.11 |
| 5v5 | semi_pro vs amateur | 3 | H | 13-17 | 31-41 | 5.19-7.36 | 43.06 | 41.35 |
| 5v5 | semi_pro vs amateur | 1 | A | 20-15 | 45-33 | 8.36-5.42 | 57.69 | 60.67 |
| 5v5 | semi_pro vs amateur | 2 | A | 19-14 | 36-43 | 5.98-7.35 | 45.57 | 44.89 |
| 5v5 | semi_pro vs amateur | 3 | A | 17-13 | 41-31 | 7.36-5.19 | 56.94 | 58.65 |
| 5v5 | professional vs semi_pro | 1 | H | 1-8 | 17-44 | 2.23-6.42 | 27.87 | 25.77 |
| 5v5 | professional vs semi_pro | 2 | H | 4-5 | 30-30 | 3.95-4.14 | 50 | 48.84 |
| 5v5 | professional vs semi_pro | 3 | H | 6-13 | 26-38 | 3.78-6.94 | 40.62 | 35.24 |
| 5v5 | professional vs semi_pro | 1 | A | 3-11 | 31-33 | 3.96-5.92 | 48.44 | 40.06 |
| 5v5 | professional vs semi_pro | 2 | A | 4-9 | 28-38 | 3.46-6.17 | 42.42 | 35.93 |
| 5v5 | professional vs semi_pro | 3 | A | 6-10 | 31-34 | 4.52-5.02 | 47.69 | 47.34 |
| 5v5 | world_class vs professional | 1 | H | 1-1 | 31-22 | 4.01-2.79 | 58.49 | 58.91 |
| 5v5 | world_class vs professional | 2 | H | 2-1 | 30-21 | 4.33-2.86 | 58.82 | 60.17 |
| 5v5 | world_class vs professional | 3 | H | 1-1 | 22-26 | 3.31-3.18 | 45.83 | 50.96 |
| 5v5 | world_class vs professional | 1 | A | 3-4 | 30-29 | 3.78-3.58 | 50.85 | 51.34 |
| 5v5 | world_class vs professional | 2 | A | 3-0 | 27-29 | 3.22-3.69 | 48.21 | 46.64 |
| 5v5 | world_class vs professional | 3 | A | 4-2 | 31-29 | 4.03-4.11 | 51.67 | 49.55 |
| 5v5 | legendary vs world_class | 1 | H | 1-4 | 27-24 | 3.35-3.18 | 52.94 | 51.32 |
| 5v5 | legendary vs world_class | 2 | H | 0-3 | 22-28 | 2.95-3.87 | 44 | 43.31 |
| 5v5 | legendary vs world_class | 3 | H | 0-3 | 23-29 | 2.75-4.15 | 44.23 | 39.81 |
| 5v5 | legendary vs world_class | 1 | A | 4-1 | 24-27 | 3.18-3.35 | 47.06 | 48.68 |
| 5v5 | legendary vs world_class | 2 | A | 3-0 | 28-22 | 3.87-2.95 | 56 | 56.69 |
| 5v5 | legendary vs world_class | 3 | A | 3-0 | 29-23 | 4.15-2.75 | 55.77 | 60.19 |
| 5v5 | legendary vs amateur | 1 | H | 4-8 | 23-39 | 2.90-5.85 | 37.10 | 33.14 |
| 5v5 | legendary vs amateur | 2 | H | 5-12 | 23-36 | 2.72-6.41 | 38.98 | 29.83 |
| 5v5 | legendary vs amateur | 3 | H | 2-9 | 25-34 | 2.90-5.10 | 42.37 | 36.29 |
| 5v5 | legendary vs amateur | 1 | A | 4-10 | 33-36 | 3.90-5.79 | 47.83 | 40.27 |
| 5v5 | legendary vs amateur | 2 | A | 6-10 | 36-33 | 5.47-4.66 | 52.17 | 54.00 |
| 5v5 | legendary vs amateur | 3 | A | 4-12 | 28-35 | 3.39-7.21 | 44.44 | 32.01 |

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
| 5v5_semi_pro_vs_amateur_10min_3x1 | 35.67 **high** / 40.67 **high** | 83.11 **high** / 83.04 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 90.63 **high** / 93.41 **high** |
| 5v5_amateur_vs_semi_pro_10min_3x1 | 35.67 **high** / 40.67 **high** | 83.11 **high** / 83.04 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 90.63 **high** / 93.41 **high** |
| 5v5_professional_vs_semi_pro_10min_3x1 | 24.33 **high** / 37.33 **high** | 89.92 **high** / 85.87 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 85.82 / 89.06 |
| 5v5_semi_pro_vs_professional_10min_3x1 | 35 **high** / 30 **high** | 84.04 **high** / 85.56 **high** | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 90.92 **high** / 88.37 |
| 5v5_world_class_vs_professional_10min_3x1 | 27.67 **high** / 23 **high** | 82.83 **high** / 91.23 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.78 / 87.23 |
| 5v5_professional_vs_world_class_10min_3x1 | 29 **high** / 29.33 **high** | 87.36 **high** / 82.95 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.25 / 89.45 |
| 5v5_legendary_vs_world_class_10min_3x1 | 24 **high** / 27 **high** | 84.93 **high** / 82.79 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.65 / 86.96 |
| 5v5_world_class_vs_legendary_10min_3x1 | 24 **high** / 27 **high** | 84.93 **high** / 82.79 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.65 / 86.96 |
| 5v5_legendary_vs_amateur_10min_3x1 | 23.67 **high** / 36.33 **high** | 75.94 **high** / 80.94 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 87.92 / 91.05 **high** |
| 5v5_amateur_vs_legendary_10min_3x1 | 34.67 **high** / 32.33 **high** | 81.83 **high** / 78.08 **high** | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 92.90 **high** / 89.89 |
| 11v11_semi_pro_vs_amateur_10min_3x1 | 25.33 **high** / 20.33 **high** | 74.14 **high** / 82.76 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 93.01 **high** / 89.25 |
| 11v11_amateur_vs_semi_pro_10min_3x1 | 25.33 **high** / 20.33 **high** | 74.14 **high** / 82.76 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 93.01 **high** / 89.25 |
| 11v11_professional_vs_semi_pro_10min_3x1 | 4.67 / 29 **high** | 88.89 **high** / 78.09 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.63 **low** / 91.41 **high** |
| 11v11_semi_pro_vs_professional_10min_3x1 | 24.67 **high** / 7 | 85.59 **high** / 67.80 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.21 / 78.19 |
| 11v11_world_class_vs_professional_10min_3x1 | 7.67 **high** / 10.33 **high** | 73.49 **high** / 64.86 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 79.07 / 80.75 |
| 11v11_professional_vs_world_class_10min_3x1 | 8.67 **high** / 9.33 **high** | 59.13 **high** / 50.95 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.62 **low** / 77.70 **low** |
| 11v11_legendary_vs_world_class_10min_3x1 | 7.33 **high** / 10.67 **high** | 54.76 / 75.42 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.94 **low** / 78.64 |
| 11v11_world_class_vs_legendary_10min_3x1 | 7.33 **high** / 10.67 **high** | 54.76 / 75.42 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.94 **low** / 78.64 |
| 11v11_legendary_vs_amateur_10min_3x1 | 6.67 / 30.67 **high** | 77.74 **high** / 81.35 **high** | 0.67 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 78.57 / 89.61 |
| 11v11_amateur_vs_legendary_10min_3x1 | 21.33 **high** / 5.33 | 88.19 **high** / 67.78 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 91.69 **high** / 76.24 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2f9f4f164f1bdd51` | |
| 2 | `5853e1094e60b53a` | |
| 3 | `a9cf3306d032e282` | |

Match meta (mean over seeds): goals_total = 32.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 75.92, shots_total = 76.33, ticks_simulated = 47451

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 14 | 18.67 | **16.33** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 91.83 | 93.98 | **92.91** |
| possession_pct | 46.21 | 53.79 | **50** |
| shots | 35.67 | 40.67 | **38.17** |
| shots_on_target | 29.67 | 33.67 | **31.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 35.67 | 40.67 | **38.17** |
| goals_per_shot | 0.40 | 0.46 | **0.43** |
| mean_distance_m | 12.00 | 11.72 | **11.86** |
| outside_box_pct | 41.67 | 37.60 | **39.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 35.65 | 40.65 | **38.15** |
| sot_pct | 83.11 | 83.04 | **83.08** |
| xg | 5.99 | 7.24 | **6.61** |
| xg_per_10min | 5.98 | 7.23 | **6.61** |
| xg_per_shot | 0.17 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 111.6 | 116.9 | **114.3** |
| clearances_per_10min | 1.33 | 1.33 | **1.33** |
| completion.ground_pct | 91.68 | 94.79 | **93.23** |
| completion.lofted_pct | 16.67 | 33.33 | **25** |
| completion.switch_pct | 50 | 100 | **75** |
| completion_pct | 90.63 | 93.41 | **92.02** |
| forward_share_pct | 66.68 | 66.14 | **66.41** |
| ground_share_pct | 98.53 | 98.25 | **98.39** |
| intercepted_pct | 8.47 | 6.29 | **7.38** |
| lofted_share_pct | 1.47 | 1.75 | **1.61** |
| mean_length_m | 9.05 | 9.47 | **9.26** |
| restart_passes_per_10min | 25.99 | 26.32 | **26.15** |
| switch_share_pct | 0.62 | 0.28 | **0.45** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7.33 | 10.33 | **8.83** |
| interceptions_per_10min | 7.33 | 9.66 | **8.50** |
| tackle_attempts_per_10min | 7.66 | 6.00 | **6.83** |
| tackle_success_pct | 50 | 69.44 | **59.72** |
| tackles_won_per_10min | 4.00 | 4.00 | **4.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.61 | 0.52 | **0.57** |
| closing_down_median_s | 0.39 | 0.37 | **0.38** |
| closing_down_unpressed_pct | 44.31 | 49.69 | **47.00** |
| pressure_share_pct | 32.17 | 33.04 | **32.61** |
| receptions_per_10min | 156.3 | 149.9 | **153.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 30.95 | 54.72 | **42.84** |
| goals_within_10s_per_10min | 2.33 | 2.67 | **2.50** |
| high_turnovers_won_per_10min | 5.33 | 5.33 | **5.33** |
| shot_pct_of_high_turnovers | 95.24 | 100 | **97.62** |
| shots_within_10s_per_10min | 5.99 | 5.33 | **5.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.66 | 17.99 | **18.82** |
| controlled_player_episodes_per_10min | 56.30 | 51.64 | **53.97** |
| episodes_per_10min | 99.95 | 99.95 | **99.95** |
| initiated_per_10min | 54.30 | 45.64 | **49.97** |
| off_ball_episodes_per_10min | 62.30 | 62.30 | **62.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 7.14 | 35.56 | **21.35** |
| catches | 1.33 | 6 | **3.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 25.33 | 22 | **23.67** |
| dive.down_max_ticks | 29.67 | 30 | **29.83** |
| dive.down_mean_ticks | 19.74 | 20.90 | **20.32** |
| dive.duration_max_ticks | 37.67 | 38 | **37.83** |
| dive.duration_mean_ticks | 23.66 | 25.53 | **24.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 38.83 | 36.25 | **37.54** |
| dive.live_ball_down.airborne_ticks_per_10min | 299.9 | 241.9 | **270.9** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 320.5 | 252.2 | **286.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 77.98 | 46.64 | **62.31** |
| dive.live_ball_down_ticks | 398.7 | 299 | **348.8** |
| dive.live_ball_down_ticks_per_10min | 398.5 | 298.8 | **348.7** |
| dive.per_10min | 25.32 | 21.99 | **23.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.73 | 54.14 | **52.44** |
| excursion_mean_s | 0 | 0.49 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.67 | 6.67 | **4.17** |
| goals_conceded | 18.67 | 14 | **16.33** |
| goals_conceded_gk_gt3m_off_line | 13.33 | 11 | **12.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.29 | 1.71 | **1.50** |
| hands.hold_mean_s | 1.58 | 1.37 | **1.47** |
| hands.holds | 1.67 | 6.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 3.44 | **3.41** |
| line_dist_max_m | 5.34 | 6.48 | **5.91** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 14 | 9.67 | **11.83** |
| parry_central_rest_pct | 5.59 | 0 | **2.80** |
| pct_outside_6yd | 0 | 0.15 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 15.33 | 15.67 | **15.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.16 | 7.25 | **6.70** |
| attacking.anchor_dist_m.forward | 14.24 | 14.04 | **14.14** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.18 | **1.19** |
| attacking.anchor_dist_m.midfielder | 14.12 | 14.46 | **14.29** |
| attacking.anchor_dist_shape_m.defender | 6.44 | 6.57 | **6.50** |
| attacking.anchor_dist_shape_m.forward | 9.55 | 10.02 | **9.78** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 8.72 | **8.72** |
| attacking.bbox_area_m2 | 347.0 | 315.6 | **331.3** |
| attacking.bbox_depth_m | 20.34 | 20.14 | **20.24** |
| attacking.bbox_width_m | 16.25 | 15.19 | **15.72** |
| attacking.length_m | 20.34 | 20.14 | **20.24** |
| attacking.nearest_mate_mean_m | 10.66 | 10.22 | **10.44** |
| attacking.nearest_mate_p10_m | 3.61 | 3.49 | **3.55** |
| attacking.pct_of_open_play | 48.29 | 51.71 | **50** |
| attacking.stretch_m | 9.65 | 9.37 | **9.51** |
| attacking.width_m | 16.25 | 15.19 | **15.72** |
| defending.anchor_dist_m.defender | 7.02 | 6.61 | **6.81** |
| defending.anchor_dist_m.forward | 16.83 | 16.28 | **16.56** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.50 | 12.42 | **12.96** |
| defending.anchor_dist_shape_m.defender | 9.14 | 8.98 | **9.06** |
| defending.anchor_dist_shape_m.forward | 9.73 | 9.45 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 8.08 | 6.92 | **7.50** |
| defending.bbox_area_m2 | 283.3 | 293.1 | **288.2** |
| defending.bbox_depth_m | 16.82 | 16.80 | **16.81** |
| defending.bbox_width_m | 16.40 | 16.70 | **16.55** |
| defending.length_m | 16.82 | 16.80 | **16.81** |
| defending.line_x_std_m | 5.06 | 4.98 | **5.02** |
| defending.line_x_variance_m2 | 45.74 | 45.61 | **45.67** |
| defending.nearest_mate_mean_m | 9.77 | 10.07 | **9.92** |
| defending.nearest_mate_p10_m | 3.74 | 4.15 | **3.95** |
| defending.pct_of_open_play | 51.71 | 48.29 | **50** |
| defending.pct_outfield_behind_ball | 67.90 | 70.61 | **69.25** |
| defending.stretch_m | 8.72 | 8.73 | **8.73** |
| defending.swarm2_pct | 0.88 | 0.61 | **0.75** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.40 | 16.70 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.32 | 16.32 | **19.32** |
| counterpress_pct | 22.14 | 40.60 | **31.37** |
| forward_recovery_speed_mps_0_5s | 6.57 | 6.64 | **6.60** |
| forward_sprint_share_0_5s | 64.00 | 64.40 | **64.20** |
| forward_sprint_share_0_5s_7mps | 49.05 | 50.26 | **49.66** |
| forwards_staying_high_mean | 0.73 | 0.51 | **0.62** |
| in_shape_at_turnover_pct | 67.17 | 59.28 | **63.23** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.41 | **6.43** |
| mid_sprint_share_0_5s | 61.35 | 61.21 | **61.28** |
| mid_sprint_share_0_5s_7mps | 49.53 | 48.83 | **49.18** |
| outfield_stamina_end_permille | 959.3 | 950.8 | **955.1** |
| pct_outfield_behind_ball_at_3s | 65.12 | 55.48 | **60.30** |
| pct_outfield_behind_ball_at_6s | 64.08 | 69.72 | **66.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.20 | 21.79 | **14.50** |
| time_to_shape_s | 0.72 | 1.21 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.03 | 43.16 | **34.60** |
| time_to_shape_static_s | 0.34 | 0.68 | **0.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.09 | 28.28 | **26.69** |
| cluster_pct | 3.74 | 5.25 | **4.49** |
| depth_m | 22.53 | 22.08 | **22.31** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.20 | 11.79 | **12.00** |
| open_options_mean | 1.35 | 1.31 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.39 | 69.85 | **71.12** |
| passes_completed_tracked | 99.67 | 104.7 | **102.2** |
| release_pass_completed_pct | 100 | 96.97 | **98.48** |
| releases_per_10min | 6.33 | 7.66 | **7.00** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 2.00 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 51.69 | 53.40 | **52.55** |
| width_m | 16.53 | 15.11 | **15.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.57 | 10.66 | **10.62** |
| accel_gt10_pct | 49.04 | 49.02 | **49.03** |
| accel_mean_mps2 | 10.56 | 10.65 | **10.60** |
| class_time_pct.0 | 11.01 | 11.86 | **11.43** |
| class_time_pct.1 | 8.69 | 7.41 | **8.05** |
| class_time_pct.2 | 63.96 | 64.56 | **64.26** |
| class_time_pct.3 | 16.35 | 16.17 | **16.26** |
| dspeed_max_mps_per_tick | 4.14 | 3.82 | **3.98** |
| heading_change_p95_deg_per_tick_gt3mps | 3.37 | 3.43 | **3.40** |
| heading_change_pct.0_10 | 99.49 | 99.44 | **99.46** |
| heading_change_pct.10_45 | 0.49 | 0.54 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.18 | 13.99 | **14.09** |
| lateral_accel_mean_mps2 | 8.09 | 8.10 | **8.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.92 | 90.16 | **93.54** |
| side_flips_by_class.0_share_pct | 33.04 | 34.48 | **33.76** |
| side_flips_by_class.1_per_player_min | 43.58 | 39.65 | **41.61** |
| side_flips_by_class.1_share_pct | 11.72 | 9.45 | **10.58** |
| side_flips_by_class.2_per_player_min | 22.63 | 22.03 | **22.33** |
| side_flips_by_class.2_share_pct | 44.84 | 45.87 | **45.36** |
| side_flips_by_class.3_per_player_min | 20.51 | 19.53 | **20.02** |
| side_flips_by_class.3_share_pct | 10.40 | 10.20 | **10.30** |
| side_flips_cause.desired_per_player_min | 11.38 | 11.38 | **11.38** |
| side_flips_cause.filter_per_player_min | 17.24 | 16.35 | **16.80** |
| side_flips_cause.limiter_per_player_min | 1.79 | 1.74 | **1.76** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.53 | **1.70** |
| side_flips_per_player_min | 32.28 | 31.00 | **31.64** |
| side_flips_schmitt_per_player_min | 37.36 | 36.15 | **36.75** |
| side_flips_speed_ge3_per_player_min | 43.57 | 41.33 | **42.45** |
| side_flips_speed_lt3_per_player_min | 8.95 | 9.28 | **9.12** |
| speed_oscillation_pct | 4.26 | 4.26 | **4.26** |
| turn_rate_mean_deg_per_s | 100.1 | 100.7 | **100.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.27 | 1.27 | **1.27** |
| any.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| any.stuck_pairs | 4 | 4 | **4** |
| any.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| any.ticks_per_min | 11.69 | 11.69 | **11.69** |
| correction_vel_corrected_p50_mps | 0.44 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| opponent.stuck_pairs | 4 | 4 | **4** |
| opponent.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| opponent.ticks_per_min | 11.66 | 11.66 | **11.66** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.17 | 11.17 | **11.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 587.4 | 587.4 | **587.4** |
| depth.max_cm | 1.81 | 1.81 | **1.81** |
| depth.mean_cm | 0.55 | 0.55 | **0.55** |
| depth.onset_closing_speed_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.onset_closing_speed_shallow_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.55 | 32.25 | **31.40** |
| dual_chaser_pct_of_loose | 19.46 | 18.41 | **18.93** |
| dual_chaser_ticks_per_min | 313.9 | 297.0 | **305.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.50 | 0.36 | **0.43** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1 | 1.67 | **1.33** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 0.67 | 0 | **0.33** |
| headers_shot | 0.33 | 0.67 | **0.50** |
| jumps_gk | 11 | 12.67 | **11.83** |
| jumps_outfield | 3.33 | 4.33 | **3.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.24 | 16.81 | 31-46 |
| width_m | 15.72 | 16.55 | 35-48 |
| stretch_m | 9.51 | 8.73 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.55 | 3.95 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2f9f4f164f1bdd51` | |
| 2 | `5853e1094e60b53a` | |
| 3 | `a9cf3306d032e282` | |

Match meta (mean over seeds): goals_total = 32.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 75.92, shots_total = 76.33, ticks_simulated = 47451

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 14 | 18.67 | **16.33** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 91.83 | 93.98 | **92.91** |
| possession_pct | 46.21 | 53.79 | **50** |
| shots | 35.67 | 40.67 | **38.17** |
| shots_on_target | 29.67 | 33.67 | **31.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 35.67 | 40.67 | **38.17** |
| goals_per_shot | 0.40 | 0.46 | **0.43** |
| mean_distance_m | 12.00 | 11.72 | **11.86** |
| outside_box_pct | 41.67 | 37.60 | **39.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 35.65 | 40.65 | **38.15** |
| sot_pct | 83.11 | 83.04 | **83.08** |
| xg | 5.99 | 7.24 | **6.61** |
| xg_per_10min | 5.98 | 7.23 | **6.61** |
| xg_per_shot | 0.17 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 111.6 | 116.9 | **114.3** |
| clearances_per_10min | 1.33 | 1.33 | **1.33** |
| completion.ground_pct | 91.68 | 94.79 | **93.23** |
| completion.lofted_pct | 16.67 | 33.33 | **25** |
| completion.switch_pct | 50 | 100 | **75** |
| completion_pct | 90.63 | 93.41 | **92.02** |
| forward_share_pct | 66.68 | 66.14 | **66.41** |
| ground_share_pct | 98.53 | 98.25 | **98.39** |
| intercepted_pct | 8.47 | 6.29 | **7.38** |
| lofted_share_pct | 1.47 | 1.75 | **1.61** |
| mean_length_m | 9.05 | 9.47 | **9.26** |
| restart_passes_per_10min | 25.99 | 26.32 | **26.15** |
| switch_share_pct | 0.62 | 0.28 | **0.45** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7.33 | 10.33 | **8.83** |
| interceptions_per_10min | 7.33 | 9.66 | **8.50** |
| tackle_attempts_per_10min | 7.66 | 6.00 | **6.83** |
| tackle_success_pct | 50 | 69.44 | **59.72** |
| tackles_won_per_10min | 4.00 | 4.00 | **4.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.61 | 0.52 | **0.57** |
| closing_down_median_s | 0.39 | 0.37 | **0.38** |
| closing_down_unpressed_pct | 44.31 | 49.69 | **47.00** |
| pressure_share_pct | 32.17 | 33.04 | **32.61** |
| receptions_per_10min | 156.3 | 149.9 | **153.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 30.95 | 54.72 | **42.84** |
| goals_within_10s_per_10min | 2.33 | 2.67 | **2.50** |
| high_turnovers_won_per_10min | 5.33 | 5.33 | **5.33** |
| shot_pct_of_high_turnovers | 95.24 | 100 | **97.62** |
| shots_within_10s_per_10min | 5.99 | 5.33 | **5.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.66 | 17.99 | **18.82** |
| controlled_player_episodes_per_10min | 56.30 | 51.64 | **53.97** |
| episodes_per_10min | 99.95 | 99.95 | **99.95** |
| initiated_per_10min | 54.30 | 45.64 | **49.97** |
| off_ball_episodes_per_10min | 62.30 | 62.30 | **62.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 7.14 | 35.56 | **21.35** |
| catches | 1.33 | 6 | **3.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 25.33 | 22 | **23.67** |
| dive.down_max_ticks | 29.67 | 30 | **29.83** |
| dive.down_mean_ticks | 19.74 | 20.90 | **20.32** |
| dive.duration_max_ticks | 37.67 | 38 | **37.83** |
| dive.duration_mean_ticks | 23.66 | 25.53 | **24.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 38.83 | 36.25 | **37.54** |
| dive.live_ball_down.airborne_ticks_per_10min | 299.9 | 241.9 | **270.9** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 320.5 | 252.2 | **286.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 77.98 | 46.64 | **62.31** |
| dive.live_ball_down_ticks | 398.7 | 299 | **348.8** |
| dive.live_ball_down_ticks_per_10min | 398.5 | 298.8 | **348.7** |
| dive.per_10min | 25.32 | 21.99 | **23.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.73 | 54.14 | **52.44** |
| excursion_mean_s | 0 | 0.49 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.67 | 6.67 | **4.17** |
| goals_conceded | 18.67 | 14 | **16.33** |
| goals_conceded_gk_gt3m_off_line | 13.33 | 11 | **12.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.29 | 1.71 | **1.50** |
| hands.hold_mean_s | 1.58 | 1.37 | **1.47** |
| hands.holds | 1.67 | 6.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 3.44 | **3.41** |
| line_dist_max_m | 5.34 | 6.48 | **5.91** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 14 | 9.67 | **11.83** |
| parry_central_rest_pct | 5.59 | 0 | **2.80** |
| pct_outside_6yd | 0 | 0.15 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 15.33 | 15.67 | **15.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.16 | 7.25 | **6.70** |
| attacking.anchor_dist_m.forward | 14.24 | 14.04 | **14.14** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.18 | **1.19** |
| attacking.anchor_dist_m.midfielder | 14.12 | 14.46 | **14.29** |
| attacking.anchor_dist_shape_m.defender | 6.44 | 6.57 | **6.50** |
| attacking.anchor_dist_shape_m.forward | 9.55 | 10.02 | **9.78** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 8.72 | **8.72** |
| attacking.bbox_area_m2 | 347.0 | 315.6 | **331.3** |
| attacking.bbox_depth_m | 20.34 | 20.14 | **20.24** |
| attacking.bbox_width_m | 16.25 | 15.19 | **15.72** |
| attacking.length_m | 20.34 | 20.14 | **20.24** |
| attacking.nearest_mate_mean_m | 10.66 | 10.22 | **10.44** |
| attacking.nearest_mate_p10_m | 3.61 | 3.49 | **3.55** |
| attacking.pct_of_open_play | 48.29 | 51.71 | **50** |
| attacking.stretch_m | 9.65 | 9.37 | **9.51** |
| attacking.width_m | 16.25 | 15.19 | **15.72** |
| defending.anchor_dist_m.defender | 7.02 | 6.61 | **6.81** |
| defending.anchor_dist_m.forward | 16.83 | 16.28 | **16.56** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.50 | 12.42 | **12.96** |
| defending.anchor_dist_shape_m.defender | 9.14 | 8.98 | **9.06** |
| defending.anchor_dist_shape_m.forward | 9.73 | 9.45 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 8.08 | 6.92 | **7.50** |
| defending.bbox_area_m2 | 283.3 | 293.1 | **288.2** |
| defending.bbox_depth_m | 16.82 | 16.80 | **16.81** |
| defending.bbox_width_m | 16.40 | 16.70 | **16.55** |
| defending.length_m | 16.82 | 16.80 | **16.81** |
| defending.line_x_std_m | 5.06 | 4.98 | **5.02** |
| defending.line_x_variance_m2 | 45.74 | 45.61 | **45.67** |
| defending.nearest_mate_mean_m | 9.77 | 10.07 | **9.92** |
| defending.nearest_mate_p10_m | 3.74 | 4.15 | **3.95** |
| defending.pct_of_open_play | 51.71 | 48.29 | **50** |
| defending.pct_outfield_behind_ball | 67.90 | 70.61 | **69.25** |
| defending.stretch_m | 8.72 | 8.73 | **8.73** |
| defending.swarm2_pct | 0.88 | 0.61 | **0.75** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.40 | 16.70 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.32 | 16.32 | **19.32** |
| counterpress_pct | 22.14 | 40.60 | **31.37** |
| forward_recovery_speed_mps_0_5s | 6.57 | 6.64 | **6.60** |
| forward_sprint_share_0_5s | 64.00 | 64.40 | **64.20** |
| forward_sprint_share_0_5s_7mps | 49.05 | 50.26 | **49.66** |
| forwards_staying_high_mean | 0.73 | 0.51 | **0.62** |
| in_shape_at_turnover_pct | 67.17 | 59.28 | **63.23** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.41 | **6.43** |
| mid_sprint_share_0_5s | 61.35 | 61.21 | **61.28** |
| mid_sprint_share_0_5s_7mps | 49.53 | 48.83 | **49.18** |
| outfield_stamina_end_permille | 959.3 | 950.8 | **955.1** |
| pct_outfield_behind_ball_at_3s | 65.12 | 55.48 | **60.30** |
| pct_outfield_behind_ball_at_6s | 64.08 | 69.72 | **66.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.20 | 21.79 | **14.50** |
| time_to_shape_s | 0.72 | 1.21 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.03 | 43.16 | **34.60** |
| time_to_shape_static_s | 0.34 | 0.68 | **0.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.09 | 28.28 | **26.69** |
| cluster_pct | 3.74 | 5.25 | **4.49** |
| depth_m | 22.53 | 22.08 | **22.31** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.20 | 11.79 | **12.00** |
| open_options_mean | 1.35 | 1.31 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.39 | 69.85 | **71.12** |
| passes_completed_tracked | 99.67 | 104.7 | **102.2** |
| release_pass_completed_pct | 100 | 96.97 | **98.48** |
| releases_per_10min | 6.33 | 7.66 | **7.00** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 2.00 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 51.69 | 53.40 | **52.55** |
| width_m | 16.53 | 15.11 | **15.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.57 | 10.66 | **10.62** |
| accel_gt10_pct | 49.04 | 49.02 | **49.03** |
| accel_mean_mps2 | 10.56 | 10.65 | **10.60** |
| class_time_pct.0 | 11.01 | 11.86 | **11.43** |
| class_time_pct.1 | 8.69 | 7.41 | **8.05** |
| class_time_pct.2 | 63.96 | 64.56 | **64.26** |
| class_time_pct.3 | 16.35 | 16.17 | **16.26** |
| dspeed_max_mps_per_tick | 4.14 | 3.82 | **3.98** |
| heading_change_p95_deg_per_tick_gt3mps | 3.37 | 3.43 | **3.40** |
| heading_change_pct.0_10 | 99.49 | 99.44 | **99.46** |
| heading_change_pct.10_45 | 0.49 | 0.54 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.18 | 13.99 | **14.09** |
| lateral_accel_mean_mps2 | 8.09 | 8.10 | **8.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.92 | 90.16 | **93.54** |
| side_flips_by_class.0_share_pct | 33.04 | 34.48 | **33.76** |
| side_flips_by_class.1_per_player_min | 43.58 | 39.65 | **41.61** |
| side_flips_by_class.1_share_pct | 11.72 | 9.45 | **10.58** |
| side_flips_by_class.2_per_player_min | 22.63 | 22.03 | **22.33** |
| side_flips_by_class.2_share_pct | 44.84 | 45.87 | **45.36** |
| side_flips_by_class.3_per_player_min | 20.51 | 19.53 | **20.02** |
| side_flips_by_class.3_share_pct | 10.40 | 10.20 | **10.30** |
| side_flips_cause.desired_per_player_min | 11.38 | 11.38 | **11.38** |
| side_flips_cause.filter_per_player_min | 17.24 | 16.35 | **16.80** |
| side_flips_cause.limiter_per_player_min | 1.79 | 1.74 | **1.76** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.53 | **1.70** |
| side_flips_per_player_min | 32.28 | 31.00 | **31.64** |
| side_flips_schmitt_per_player_min | 37.36 | 36.15 | **36.75** |
| side_flips_speed_ge3_per_player_min | 43.57 | 41.33 | **42.45** |
| side_flips_speed_lt3_per_player_min | 8.95 | 9.28 | **9.12** |
| speed_oscillation_pct | 4.26 | 4.26 | **4.26** |
| turn_rate_mean_deg_per_s | 100.1 | 100.7 | **100.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.27 | 1.27 | **1.27** |
| any.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| any.stuck_pairs | 4 | 4 | **4** |
| any.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| any.ticks_per_min | 11.69 | 11.69 | **11.69** |
| correction_vel_corrected_p50_mps | 0.44 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| opponent.stuck_pairs | 4 | 4 | **4** |
| opponent.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| opponent.ticks_per_min | 11.66 | 11.66 | **11.66** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.17 | 11.17 | **11.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 587.4 | 587.4 | **587.4** |
| depth.max_cm | 1.81 | 1.81 | **1.81** |
| depth.mean_cm | 0.55 | 0.55 | **0.55** |
| depth.onset_closing_speed_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.onset_closing_speed_shallow_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.55 | 32.25 | **31.40** |
| dual_chaser_pct_of_loose | 19.46 | 18.41 | **18.93** |
| dual_chaser_ticks_per_min | 313.9 | 297.0 | **305.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.50 | 0.36 | **0.43** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1 | 1.67 | **1.33** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 0.67 | 0 | **0.33** |
| headers_shot | 0.33 | 0.67 | **0.50** |
| jumps_gk | 11 | 12.67 | **11.83** |
| jumps_outfield | 3.33 | 4.33 | **3.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.24 | 16.81 | 31-46 |
| width_m | 15.72 | 16.55 | 35-48 |
| stretch_m | 9.51 | 8.73 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.55 | 3.95 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `e4ed98233c5ec627` | |
| 2 | `8b0a1232b21941af` | |
| 3 | `2f5f9e975b1b1104` | |

Match meta (mean over seeds): goals_total = 12.33, open_play_minutes = 10, open_play_pct_of_ticks = 87.85, shots_total = 61.67, ticks_simulated = 41035.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 3.67 | 8.67 | **6.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 86.74 | 88.72 | **87.73** |
| possession_pct | 42.31 | 57.69 | **50** |
| shots | 24.33 | 37.33 | **30.83** |
| shots_on_target | 21.67 | 32 | **26.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24.33 | 37.33 | **30.83** |
| goals_per_shot | 0.14 | 0.23 | **0.19** |
| mean_distance_m | 13.28 | 12.65 | **12.97** |
| outside_box_pct | 68.67 | 50.99 | **59.83** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.33 | 37.33 | **30.83** |
| sot_pct | 89.92 | 85.87 | **87.89** |
| xg | 3.32 | 5.83 | **4.58** |
| xg_per_10min | 3.32 | 5.83 | **4.58** |
| xg_per_shot | 0.14 | 0.16 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147 | 106.3 | **126.7** |
| clearances_per_10min | 6.33 | 1.67 | **4** |
| completion.ground_pct | 94.77 | 92.20 | **93.48** |
| completion.lofted_pct | 33.06 | 42.96 | **38.01** |
| completion.switch_pct | 80.56 | 66.67 | **73.61** |
| completion.through_pct | 90.90 | NaN | **90.90** |
| completion_pct | 85.82 | 89.06 | **87.44** |
| forward_share_pct | 65.40 | 69.90 | **67.65** |
| ground_share_pct | 39.17 | 93.73 | **66.45** |
| intercepted_pct | 10.10 | 7.92 | **9.01** |
| lofted_share_pct | 11.39 | 6.27 | **8.83** |
| mean_length_m | 12.14 | 10.83 | **11.48** |
| restart_passes_per_10min | 19 | 18.67 | **18.83** |
| switch_share_pct | 3.96 | 0.95 | **2.45** |
| through_share_pct | 49.45 | 0 | **24.72** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 10 | 15.67 | **12.83** |
| interceptions_per_10min | 8.67 | 15 | **11.83** |
| tackle_attempts_per_10min | 10 | 1.67 | **5.83** |
| tackle_success_pct | 58.35 | 66.67 | **62.51** |
| tackles_won_per_10min | 5.67 | 1.33 | **3.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.57 | 0.45 | **0.51** |
| closing_down_median_s | 0.41 | 0.12 | **0.27** |
| closing_down_unpressed_pct | 47.97 | 56.29 | **52.13** |
| pressure_share_pct | 27.50 | 27.75 | **27.62** |
| receptions_per_10min | 139.7 | 172.3 | **156** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 20.56 | 20.83 | **20.69** |
| goals_within_10s_per_10min | 1.67 | 1 | **1.33** |
| high_turnovers_won_per_10min | 7.67 | 5 | **6.33** |
| shot_pct_of_high_turnovers | 67.22 | 76.39 | **71.81** |
| shots_within_10s_per_10min | 5.33 | 4.33 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.33 | 16 | **14.67** |
| controlled_player_episodes_per_10min | 59 | 52 | **55.50** |
| episodes_per_10min | 106 | 106 | **106** |
| initiated_per_10min | 50.67 | 55.33 | **53** |
| off_ball_episodes_per_10min | 76.67 | 76.67 | **76.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.46 | 52.63 | **31.54** |
| catches | 2.33 | 9.67 | **6** |
| claims_non_save | 1.33 | 1 | **1.17** |
| dive.count | 27 | 18.33 | **22.67** |
| dive.down_max_ticks | 37.67 | 33 | **35.33** |
| dive.down_mean_ticks | 18.53 | 21.40 | **19.97** |
| dive.duration_max_ticks | 48 | 44.67 | **46.33** |
| dive.duration_mean_ticks | 24.12 | 28.73 | **26.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.36 | 6.23 | **8.80** |
| dive.live_ball_down.airborne_ticks_per_10min | 361 | 209.7 | **285.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 382.3 | 217.7 | **300** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 126.7 | 31.67 | **79.17** |
| dive.live_ball_down_ticks | 509.3 | 249.3 | **379.3** |
| dive.live_ball_down_ticks_per_10min | 509.3 | 249.3 | **379.3** |
| dive.per_10min | 27 | 18.33 | **22.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.16 | 58.12 | **53.14** |
| excursion_mean_s | 0.46 | 0.82 | **0.64** |
| excursions_gt1s_per_10min | 0.33 | 0.33 | **0.33** |
| gathers | 3.67 | 10.67 | **7.17** |
| goals_conceded | 8.67 | 3.67 | **6.17** |
| goals_conceded_gk_gt3m_off_line | 4.33 | 3.33 | **3.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.46 | 2.07 | **1.77** |
| hands.hold_mean_s | 1.10 | 1.40 | **1.25** |
| hands.holds | 3 | 10.67 | **6.83** |
| line_dist_at_conceded_shot_mean_m | 2.81 | 3.26 | **3.03** |
| line_dist_max_m | 7.19 | 7.80 | **7.50** |
| line_dist_mean_m | 3.00 | 3.04 | **3.02** |
| parries | 21.67 | 8.67 | **15.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.15 | 0.18 | **0.17** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 24 | 18.33 | **21.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.08 | 8.92 | **8.00** |
| attacking.anchor_dist_m.forward | 16.42 | 15.40 | **15.91** |
| attacking.anchor_dist_m.goalkeeper | 1.33 | 1.27 | **1.30** |
| attacking.anchor_dist_m.midfielder | 16.58 | 16.09 | **16.34** |
| attacking.anchor_dist_shape_m.defender | 6.96 | 7.69 | **7.32** |
| attacking.anchor_dist_shape_m.forward | 10.47 | 10.47 | **10.47** |
| attacking.anchor_dist_shape_m.midfielder | 11.00 | 10.12 | **10.56** |
| attacking.bbox_area_m2 | 313.1 | 347.9 | **330.5** |
| attacking.bbox_depth_m | 18.67 | 19.92 | **19.29** |
| attacking.bbox_width_m | 15.89 | 16.54 | **16.21** |
| attacking.length_m | 18.67 | 19.92 | **19.29** |
| attacking.nearest_mate_mean_m | 9.98 | 10.49 | **10.24** |
| attacking.nearest_mate_p10_m | 3.44 | 3.69 | **3.56** |
| attacking.pct_of_open_play | 50.12 | 49.88 | **50** |
| attacking.stretch_m | 9.10 | 9.64 | **9.37** |
| attacking.width_m | 15.89 | 16.54 | **16.21** |
| defending.anchor_dist_m.defender | 8.19 | 7.51 | **7.85** |
| defending.anchor_dist_m.forward | 16.64 | 15.05 | **15.85** |
| defending.anchor_dist_m.goalkeeper | 1.51 | 1.36 | **1.43** |
| defending.anchor_dist_m.midfielder | 16.32 | 13.94 | **15.13** |
| defending.anchor_dist_shape_m.defender | 9.19 | 8.79 | **8.99** |
| defending.anchor_dist_shape_m.forward | 10.63 | 9.04 | **9.83** |
| defending.anchor_dist_shape_m.midfielder | 10.89 | 8.60 | **9.75** |
| defending.bbox_area_m2 | 313.6 | 352.4 | **333.0** |
| defending.bbox_depth_m | 18.98 | 19.64 | **19.31** |
| defending.bbox_width_m | 16.19 | 16.93 | **16.56** |
| defending.length_m | 18.98 | 19.64 | **19.31** |
| defending.line_x_std_m | 6.21 | 6.01 | **6.11** |
| defending.line_x_variance_m2 | 64.23 | 59.33 | **61.78** |
| defending.nearest_mate_mean_m | 10.09 | 10.78 | **10.43** |
| defending.nearest_mate_p10_m | 3.48 | 4.35 | **3.91** |
| defending.pct_of_open_play | 49.88 | 50.12 | **50** |
| defending.pct_outfield_behind_ball | 62.29 | 69.94 | **66.11** |
| defending.stretch_m | 9.30 | 9.58 | **9.44** |
| defending.swarm2_pct | 0.47 | 0.51 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.19 | 16.93 | **16.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26 | 24.33 | **25.17** |
| counterpress_pct | 43.19 | 41.90 | **42.54** |
| forward_recovery_speed_mps_0_5s | 6.69 | 6.59 | **6.64** |
| forward_sprint_share_0_5s | 65.78 | 64.02 | **64.90** |
| forward_sprint_share_0_5s_7mps | 52.14 | 48.64 | **50.39** |
| forwards_staying_high_mean | 0.89 | 0.75 | **0.82** |
| in_shape_at_turnover_pct | 67.25 | 64.68 | **65.97** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.46 | **6.49** |
| mid_sprint_share_0_5s | 65.34 | 62.83 | **64.08** |
| mid_sprint_share_0_5s_7mps | 52.42 | 51.50 | **51.96** |
| outfield_stamina_end_permille | 793.6 | 936.4 | **865** |
| pct_outfield_behind_ball_at_3s | 58.30 | 68.73 | **63.51** |
| pct_outfield_behind_ball_at_6s | 61.43 | 72.69 | **67.06** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.58 | 16.84 | **15.71** |
| time_to_shape_s | 0.77 | 0.90 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.20 | 33.03 | **28.61** |
| time_to_shape_static_s | 0.35 | 0.52 | **0.44** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.20 | 25.90 | **23.05** |
| cluster_pct | 6.52 | 7.10 | **6.81** |
| depth_m | 20.06 | 22.04 | **21.05** |
| forward_options_mean | 0.23 | 0.20 | **0.21** |
| nearest_option_dist_m | 11.93 | 12.35 | **12.14** |
| open_options_mean | 1.27 | 1.26 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.65 | 68.22 | **69.44** |
| passes_completed_tracked | 123.3 | 86.33 | **104.8** |
| release_pass_completed_pct | 57.11 | 93.33 | **75.22** |
| releases_per_10min | 13.67 | 7.67 | **10.67** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 2 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 57.55 | 57.72 | **57.63** |
| width_m | 14.93 | 16.59 | **15.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.43 | 10.71 | **10.57** |
| accel_gt10_pct | 48.30 | 49.23 | **48.77** |
| accel_mean_mps2 | 10.43 | 10.68 | **10.55** |
| class_time_pct.0 | 11.39 | 12.68 | **12.03** |
| class_time_pct.1 | 8.47 | 6.66 | **7.57** |
| class_time_pct.2 | 65.85 | 65.12 | **65.48** |
| class_time_pct.3 | 14.29 | 15.53 | **14.91** |
| dspeed_max_mps_per_tick | 4.09 | 4.10 | **4.09** |
| heading_change_p95_deg_per_tick_gt3mps | 3.36 | 3.39 | **3.38** |
| heading_change_pct.0_10 | 99.46 | 99.47 | **99.46** |
| heading_change_pct.10_45 | 0.53 | 0.51 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.70 | 14.45 | **15.07** |
| lateral_accel_mean_mps2 | 7.85 | 8.07 | **7.96** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 112.1 | 83.73 | **97.92** |
| side_flips_by_class.0_share_pct | 36.77 | 32.88 | **34.82** |
| side_flips_by_class.1_per_player_min | 42.92 | 51.03 | **46.97** |
| side_flips_by_class.1_share_pct | 10.46 | 10.40 | **10.43** |
| side_flips_by_class.2_per_player_min | 23.57 | 22.79 | **23.18** |
| side_flips_by_class.2_share_pct | 44.66 | 45.96 | **45.31** |
| side_flips_by_class.3_per_player_min | 19.67 | 22.34 | **21.00** |
| side_flips_by_class.3_share_pct | 8.11 | 10.76 | **9.44** |
| side_flips_cause.desired_per_player_min | 13.68 | 11.08 | **12.38** |
| side_flips_cause.filter_per_player_min | 16.91 | 17.44 | **17.18** |
| side_flips_cause.limiter_per_player_min | 2.20 | 2.32 | **2.26** |
| side_flips_cause.sampler_per_player_min | 1.95 | 1.46 | **1.71** |
| side_flips_per_player_min | 34.74 | 32.31 | **33.53** |
| side_flips_schmitt_per_player_min | 38.69 | 37.04 | **37.87** |
| side_flips_speed_ge3_per_player_min | 45.47 | 42.70 | **44.08** |
| side_flips_speed_lt3_per_player_min | 11.10 | 9.55 | **10.32** |
| speed_oscillation_pct | 4.36 | 4.24 | **4.30** |
| turn_rate_mean_deg_per_s | 97.45 | 97.50 | **97.48** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.87 | 2.87 | **2.87** |
| any.stuck_mean_ticks | 30.21 | 30.21 | **30.21** |
| any.stuck_pairs | 11 | 11 | **11** |
| any.ticks_gt1cm_per_min | 12.67 | 12.67 | **12.67** |
| any.ticks_per_min | 39.37 | 39.37 | **39.37** |
| correction_vel_corrected_p50_mps | 0.59 | 0.60 | **0.60** |
| correction_vel_corrected_p99_mps | 4.64 | 12.05 | **8.34** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 9.22 | 13.19 | **11.20** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.09 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.87 | 2.87 | **2.87** |
| opponent.stuck_mean_ticks | 30.21 | 30.21 | **30.21** |
| opponent.stuck_pairs | 11 | 11 | **11** |
| opponent.ticks_gt1cm_per_min | 12.67 | 12.67 | **12.67** |
| opponent.ticks_per_min | 39.37 | 39.37 | **39.37** |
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
| depth.carrier_episode_mean_ticks | 15.46 | 15.46 | **15.46** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1153.7 | 1153.7 | **1153.7** |
| depth.max_cm | 2.14 | 2.14 | **2.14** |
| depth.mean_cm | 0.66 | 0.66 | **0.66** |
| depth.onset_closing_speed_mean_mps | 1.17 | 1.17 | **1.17** |
| depth.onset_closing_speed_shallow_mean_mps | 1.17 | 1.17 | **1.17** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.95 | 36.58 | **35.26** |
| dual_chaser_pct_of_loose | 20.99 | 17.23 | **19.11** |
| dual_chaser_ticks_per_min | 383.2 | 315.2 | **349.2** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.01 | **0.03** |
| engagers3_ticks_per_min | 0.63 | 0.03 | **0.33** |
| mark_steal_per_defender_min | 0.65 | 0.41 | **0.53** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 2.33 | **4.17** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 4 | 1 | **2.50** |
| headers_shot | 1.33 | 0.33 | **0.83** |
| jumps_gk | 17.33 | 15 | **16.17** |
| jumps_outfield | 15.33 | 7.67 | **11.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.29 | 19.31 | 31-46 |
| width_m | 16.21 | 16.56 | 35-48 |
| stretch_m | 9.37 | 9.44 | 7-16 |
| nearest_mate_mean_m | 10.24 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.56 | 3.91 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5a80e59288097b45` | |
| 2 | `17f8682a608166ad` | |
| 3 | `691791855f89f5f4` | |

Match meta (mean over seeds): goals_total = 14.33, open_play_minutes = 10, open_play_pct_of_ticks = 86.72, shots_total = 65, ticks_simulated = 41516

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 10 | 4.33 | **7.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 90.74 | 91.09 | **90.92** |
| possession_pct | 59.69 | 40.31 | **50** |
| shots | 35 | 30 | **32.50** |
| shots_on_target | 29.33 | 25.67 | **27.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 35 | 30 | **32.50** |
| goals_per_shot | 0.29 | 0.14 | **0.22** |
| mean_distance_m | 12.30 | 13.54 | **12.92** |
| outside_box_pct | 41.89 | 66.82 | **54.35** |
| penalties | 0 | 0 | **0** |
| per_10min | 35 | 30 | **32.50** |
| sot_pct | 84.04 | 85.56 | **84.80** |
| xg | 5.70 | 3.98 | **4.84** |
| xg_per_10min | 5.70 | 3.98 | **4.84** |
| xg_per_shot | 0.16 | 0.13 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 114.7 | 145.7 | **130.2** |
| clearances_per_10min | 0.67 | 3.33 | **2** |
| completion.ground_pct | 92.98 | 94.10 | **93.54** |
| completion.lofted_pct | 27.78 | 40.42 | **34.10** |
| completion.switch_pct | 100 | 69.84 | **84.92** |
| completion.through_pct | NaN | 94.95 | **94.95** |
| completion_pct | 90.92 | 88.37 | **89.64** |
| forward_share_pct | 71.90 | 67.03 | **69.47** |
| ground_share_pct | 96.46 | 38.40 | **67.43** |
| intercepted_pct | 7.36 | 8.90 | **8.13** |
| lofted_share_pct | 3.54 | 11.65 | **7.59** |
| mean_length_m | 10.73 | 12.02 | **11.37** |
| restart_passes_per_10min | 15.33 | 19.67 | **17.50** |
| switch_share_pct | 0.61 | 2.94 | **1.78** |
| through_share_pct | 0 | 49.95 | **24.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7.67 | 9 | **8.33** |
| interceptions_per_10min | 13 | 8.33 | **10.67** |
| tackle_attempts_per_10min | 2.67 | 11.33 | **7** |
| tackle_success_pct | 58.33 | 65.34 | **61.84** |
| tackles_won_per_10min | 1.67 | 7.33 | **4.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.63 | **0.54** |
| closing_down_median_s | 0.11 | 0.41 | **0.26** |
| closing_down_unpressed_pct | 58.17 | 44.63 | **51.40** |
| pressure_share_pct | 24.84 | 29.64 | **27.24** |
| receptions_per_10min | 170.3 | 143.3 | **156.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 29.17 | 10.19 | **19.68** |
| goals_within_10s_per_10min | 1 | 1 | **1** |
| high_turnovers_won_per_10min | 3.33 | 8.33 | **5.83** |
| shot_pct_of_high_turnovers | 79.17 | 76.85 | **78.01** |
| shots_within_10s_per_10min | 3 | 7.33 | **5.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0.33 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.33 | **0.33** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.67 | 13.33 | **16** |
| controlled_player_episodes_per_10min | 53.67 | 48.67 | **51.17** |
| episodes_per_10min | 95.33 | 95.33 | **95.33** |
| initiated_per_10min | 45.33 | 50 | **47.67** |
| off_ball_episodes_per_10min | 63.33 | 63.33 | **63.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 51.46 | 22.62 | **37.04** |
| catches | 11 | 4.67 | **7.83** |
| claims_non_save | 2.67 | 0.67 | **1.67** |
| dive.count | 21 | 23.67 | **22.33** |
| dive.down_max_ticks | 36.67 | 34.33 | **35.50** |
| dive.down_mean_ticks | 21.99 | 18.54 | **20.26** |
| dive.duration_max_ticks | 50 | 45 | **47.50** |
| dive.duration_mean_ticks | 29.22 | 23.56 | **26.39** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.58 | 14.23 | **10.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 247.3 | 297 | **272.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 257.7 | 313 | **285.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 49.33 | 100.3 | **74.83** |
| dive.live_ball_down_ticks | 307 | 413.3 | **360.2** |
| dive.live_ball_down_ticks_per_10min | 307 | 413.3 | **360.2** |
| dive.per_10min | 21 | 23.67 | **22.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.96 | 48.96 | **53.96** |
| excursion_mean_s | 1.11 | 0.56 | **0.84** |
| excursions_gt1s_per_10min | 0.67 | 0.33 | **0.50** |
| gathers | 13.67 | 5.33 | **9.50** |
| goals_conceded | 4.33 | 10 | **7.17** |
| goals_conceded_gk_gt3m_off_line | 4 | 7.33 | **5.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 1.62 | **1.76** |
| hands.hold_mean_s | 1.26 | 1.30 | **1.28** |
| hands.holds | 12.67 | 4.67 | **8.67** |
| line_dist_at_conceded_shot_mean_m | 3.33 | 3.24 | **3.29** |
| line_dist_max_m | 8.98 | 6.55 | **7.76** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 10.67 | 16 | **13.33** |
| parry_central_rest_pct | 0 | 4.44 | **2.22** |
| pct_outside_6yd | 0.26 | 0.14 | **0.20** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 1.67 | 1.33 | **1.50** |
| rush_per_10min | 1.67 | 1.33 | **1.50** |
| saves | 21.67 | 20.67 | **21.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.55 | 6.72 | **7.14** |
| attacking.anchor_dist_m.forward | 15.06 | 15.06 | **15.06** |
| attacking.anchor_dist_m.goalkeeper | 1.26 | 1.26 | **1.26** |
| attacking.anchor_dist_m.midfielder | 16.13 | 15.08 | **15.61** |
| attacking.anchor_dist_shape_m.defender | 6.91 | 6.49 | **6.70** |
| attacking.anchor_dist_shape_m.forward | 9.68 | 9.96 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 10.33 | 9.65 | **9.99** |
| attacking.bbox_area_m2 | 351.0 | 326.5 | **338.7** |
| attacking.bbox_depth_m | 20.38 | 19.32 | **19.85** |
| attacking.bbox_width_m | 16.56 | 15.95 | **16.26** |
| attacking.length_m | 20.38 | 19.32 | **19.85** |
| attacking.nearest_mate_mean_m | 10.72 | 10.22 | **10.47** |
| attacking.nearest_mate_p10_m | 4.02 | 3.58 | **3.80** |
| attacking.pct_of_open_play | 51.26 | 48.74 | **50** |
| attacking.stretch_m | 9.74 | 9.29 | **9.51** |
| attacking.width_m | 16.56 | 15.95 | **16.26** |
| defending.anchor_dist_m.defender | 6.65 | 7.50 | **7.07** |
| defending.anchor_dist_m.forward | 15.08 | 15.86 | **15.47** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.39 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.89 | 14.69 | **14.29** |
| defending.anchor_dist_shape_m.defender | 8.41 | 8.64 | **8.52** |
| defending.anchor_dist_shape_m.forward | 8.80 | 9.51 | **9.16** |
| defending.anchor_dist_shape_m.midfielder | 8.91 | 9.35 | **9.13** |
| defending.bbox_area_m2 | 327.1 | 330.1 | **328.6** |
| defending.bbox_depth_m | 18.65 | 19.40 | **19.02** |
| defending.bbox_width_m | 16.70 | 16.66 | **16.68** |
| defending.length_m | 18.65 | 19.40 | **19.02** |
| defending.line_x_std_m | 5.59 | 6.01 | **5.80** |
| defending.line_x_variance_m2 | 53.13 | 59.15 | **56.14** |
| defending.nearest_mate_mean_m | 10.55 | 10.49 | **10.52** |
| defending.nearest_mate_p10_m | 4.32 | 3.97 | **4.15** |
| defending.pct_of_open_play | 48.74 | 51.26 | **50** |
| defending.pct_outfield_behind_ball | 69.02 | 67.03 | **68.02** |
| defending.stretch_m | 9.24 | 9.54 | **9.39** |
| defending.swarm2_pct | 0.24 | 1.04 | **0.64** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.70 | 16.66 | **16.68** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26 | 22.67 | **24.33** |
| counterpress_pct | 34.68 | 26.94 | **30.81** |
| forward_recovery_speed_mps_0_5s | 6.54 | 6.78 | **6.66** |
| forward_sprint_share_0_5s | 62.47 | 67.86 | **65.17** |
| forward_sprint_share_0_5s_7mps | 48.08 | 53.83 | **50.95** |
| forwards_staying_high_mean | 0.73 | 0.77 | **0.75** |
| in_shape_at_turnover_pct | 64.95 | 85.05 | **75.00** |
| mid_recovery_speed_mps_0_5s | 6.25 | 6.35 | **6.30** |
| mid_sprint_share_0_5s | 58.33 | 60.86 | **59.60** |
| mid_sprint_share_0_5s_7mps | 46.05 | 50.00 | **48.02** |
| outfield_stamina_end_permille | 951.2 | 885 | **918.1** |
| pct_outfield_behind_ball_at_3s | 68.78 | 64.34 | **66.56** |
| pct_outfield_behind_ball_at_6s | 67.69 | 72.16 | **69.93** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.87 | 10.02 | **11.44** |
| time_to_shape_s | 0.80 | 0.55 | **0.67** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.11 | 21.82 | **24.96** |
| time_to_shape_static_s | 0.43 | 0.52 | **0.48** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 27.72 | 19.47 | **23.60** |
| cluster_pct | 3.15 | 5.88 | **4.51** |
| depth_m | 22.51 | 20.80 | **21.66** |
| forward_options_mean | 0.26 | 0.21 | **0.23** |
| nearest_option_dist_m | 12.19 | 11.57 | **11.88** |
| open_options_mean | 1.36 | 1.35 | **1.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.76 | 71.09 | **69.93** |
| passes_completed_tracked | 92.67 | 122.7 | **107.7** |
| release_pass_completed_pct | 90.56 | 74.25 | **82.40** |
| releases_per_10min | 9 | 13 | **11** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3 | 1 | **2** |
| ticks_with_le1_option_pct | 51.35 | 52.08 | **51.72** |
| width_m | 17.11 | 14.55 | **15.83** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.66 | 10.46 | **10.56** |
| accel_gt10_pct | 49.13 | 48.73 | **48.93** |
| accel_mean_mps2 | 10.62 | 10.45 | **10.54** |
| class_time_pct.0 | 12.74 | 10.74 | **11.74** |
| class_time_pct.1 | 6.85 | 8.81 | **7.83** |
| class_time_pct.2 | 64.24 | 65.19 | **64.72** |
| class_time_pct.3 | 16.17 | 15.26 | **15.72** |
| dspeed_max_mps_per_tick | 4.67 | 3.53 | **4.10** |
| heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.40 | **3.39** |
| heading_change_pct.0_10 | 99.44 | 99.47 | **99.45** |
| heading_change_pct.10_45 | 0.54 | 0.51 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.86 | 15.93 | **15.40** |
| lateral_accel_mean_mps2 | 7.98 | 8.05 | **8.01** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 86.67 | 119.0 | **102.8** |
| side_flips_by_class.0_share_pct | 33.36 | 37.42 | **35.39** |
| side_flips_by_class.1_per_player_min | 48.79 | 35.54 | **42.17** |
| side_flips_by_class.1_share_pct | 10.10 | 9.19 | **9.64** |
| side_flips_by_class.2_per_player_min | 23.39 | 23.31 | **23.35** |
| side_flips_by_class.2_share_pct | 45.36 | 44.57 | **44.96** |
| side_flips_by_class.3_per_player_min | 22.94 | 19.74 | **21.34** |
| side_flips_by_class.3_share_pct | 11.19 | 8.83 | **10.01** |
| side_flips_cause.desired_per_player_min | 11.96 | 13.81 | **12.89** |
| side_flips_cause.filter_per_player_min | 17.10 | 16.34 | **16.72** |
| side_flips_cause.limiter_per_player_min | 2.33 | 1.88 | **2.10** |
| side_flips_cause.sampler_per_player_min | 1.70 | 2.10 | **1.90** |
| side_flips_per_player_min | 33.10 | 34.13 | **33.61** |
| side_flips_schmitt_per_player_min | 37.54 | 38.54 | **38.04** |
| side_flips_speed_ge3_per_player_min | 43.45 | 44.94 | **44.19** |
| side_flips_speed_lt3_per_player_min | 11.03 | 10.98 | **11.01** |
| speed_oscillation_pct | 4.10 | 4.34 | **4.22** |
| turn_rate_mean_deg_per_s | 99.12 | 99.92 | **99.52** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.93 | 1.93 | **1.93** |
| any.stuck_mean_ticks | 32.47 | 32.47 | **32.47** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 10.50 | 10.50 | **10.50** |
| any.ticks_per_min | 30.30 | 30.30 | **30.30** |
| correction_vel_corrected_p50_mps | 0.73 | 0.77 | **0.75** |
| correction_vel_corrected_p99_mps | 12.87 | 4.76 | **8.81** |
| correction_vel_corrected_pct | 0.11 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.50 | 9.52 | **11.51** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.08** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.90 | 1.90 | **1.90** |
| opponent.stuck_mean_ticks | 32.47 | 32.47 | **32.47** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 10.50 | 10.50 | **10.50** |
| opponent.ticks_per_min | 30.27 | 30.27 | **30.27** |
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
| depth.carrier_episode_mean_ticks | 11.31 | 11.31 | **11.31** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 788.7 | 788.7 | **788.7** |
| depth.max_cm | 2.89 | 2.89 | **2.89** |
| depth.mean_cm | 0.78 | 0.78 | **0.78** |
| depth.onset_closing_speed_mean_mps | 1.70 | 1.70 | **1.70** |
| depth.onset_closing_speed_shallow_mean_mps | 1.70 | 1.70 | **1.70** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.15 | 32.33 | **33.24** |
| dual_chaser_pct_of_loose | 17.44 | 19.36 | **18.40** |
| dual_chaser_ticks_per_min | 308.3 | 341.7 | **325** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0 | **0.08** |
| engagers3_ticks_per_min | 1.10 | 0 | **0.55** |
| mark_steal_per_defender_min | 0.33 | 0.36 | **0.34** |
| max_simultaneous_chasers | 4 | 5 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.33 | 11 | **6.67** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 0.67 | 6.67 | **3.67** |
| headers_shot | 1 | 3 | **2** |
| jumps_gk | 17.67 | 14.67 | **16.17** |
| jumps_outfield | 10 | 15 | **12.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.85 | 19.02 | 31-46 |
| width_m | 16.26 | 16.68 | 35-48 |
| stretch_m | 9.51 | 9.39 | 7-16 |
| nearest_mate_mean_m | 10.47 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.80 | 4.15 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d3d45e739d4554b2` | |
| 2 | `6edd52275d56725a` | |
| 3 | `a8220e90470645c6` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.99, shots_total = 50.67, ticks_simulated = 37506

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 90.72 | 89.46 | **90.09** |
| possession_pct | 49.58 | 50.42 | **50** |
| shots | 27.67 | 23 | **25.33** |
| shots_on_target | 23.33 | 21 | **22.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 27.67 | 23 | **25.33** |
| goals_per_shot | 0.05 | 0.04 | **0.05** |
| mean_distance_m | 13.33 | 13.47 | **13.40** |
| outside_box_pct | 65.17 | 68.46 | **66.82** |
| penalties | 0 | 0 | **0** |
| per_10min | 27.67 | 23 | **25.33** |
| sot_pct | 82.83 | 91.23 | **87.03** |
| xg | 3.88 | 2.95 | **3.41** |
| xg_per_10min | 3.88 | 2.95 | **3.41** |
| xg_per_shot | 0.14 | 0.13 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 173.7 | 134.7 | **154.2** |
| clearances_per_10min | 3.67 | 4.33 | **4** |
| completion.ground_pct | 95.73 | 95.78 | **95.75** |
| completion.lofted_pct | 44.58 | 33.27 | **38.93** |
| completion.switch_pct | 51.11 | 61.11 | **56.11** |
| completion.through_pct | 93.34 | 95.11 | **94.23** |
| completion_pct | 88.78 | 87.23 | **88.00** |
| forward_share_pct | 60.89 | 66.40 | **63.65** |
| ground_share_pct | 45.43 | 41.20 | **43.32** |
| intercepted_pct | 7.88 | 9.78 | **8.83** |
| lofted_share_pct | 11.58 | 13.05 | **12.32** |
| mean_length_m | 13.56 | 13.30 | **13.43** |
| restart_passes_per_10min | 10.67 | 10 | **10.33** |
| switch_share_pct | 4.38 | 4.71 | **4.55** |
| through_share_pct | 42.99 | 45.75 | **44.37** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 10.33 | 9.67 | **10** |
| interceptions_per_10min | 13 | 13.67 | **13.33** |
| tackle_attempts_per_10min | 7.67 | 7 | **7.33** |
| tackle_success_pct | 56.03 | 52.22 | **54.13** |
| tackles_won_per_10min | 4 | 4 | **4** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.51 | 0.41 | **0.46** |
| closing_down_median_s | 0.32 | 0.10 | **0.21** |
| closing_down_unpressed_pct | 58.26 | 61.17 | **59.72** |
| pressure_share_pct | 21.11 | 21.21 | **21.16** |
| receptions_per_10min | 149.7 | 188.3 | **169** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.72 | 0 | **4.86** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 6 | 3.67 | **4.83** |
| shot_pct_of_high_turnovers | 95.83 | 100 | **97.92** |
| shots_within_10s_per_10min | 6.67 | 4 | **5.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.33 | 10 | **13.67** |
| controlled_player_episodes_per_10min | 56.33 | 49 | **52.67** |
| episodes_per_10min | 103.7 | 103.7 | **103.7** |
| initiated_per_10min | 50.67 | 53 | **51.83** |
| off_ball_episodes_per_10min | 76.33 | 76.33 | **76.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 60.25 | 66.99 | **63.62** |
| catches | 12 | 14 | **13** |
| claims_non_save | 1.33 | 2 | **1.67** |
| dive.count | 18.33 | 21.33 | **19.83** |
| dive.down_max_ticks | 43 | 44 | **43.50** |
| dive.down_mean_ticks | 23.78 | 25.85 | **24.82** |
| dive.duration_max_ticks | 62.33 | 66.33 | **64.33** |
| dive.duration_mean_ticks | 31.57 | 35.95 | **33.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 1.45 | 1.33 | **1.39** |
| dive.live_ball_down.airborne_ticks_per_10min | 219.3 | 263.7 | **241.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 226 | 270.3 | **248.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 41.67 | 38 | **39.83** |
| dive.live_ball_down_ticks | 267.7 | 308.3 | **288** |
| dive.live_ball_down_ticks_per_10min | 267.7 | 308.3 | **288** |
| dive.per_10min | 18.33 | 21.33 | **19.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.00 | 70.13 | **66.56** |
| excursion_mean_s | 0.54 | 0.34 | **0.44** |
| excursions_gt1s_per_10min | 0.33 | 0.67 | **0.50** |
| gathers | 13.33 | 16 | **14.67** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.33 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.26 | 2.53 | **2.40** |
| hands.hold_mean_s | 1.34 | 1.46 | **1.40** |
| hands.holds | 13.33 | 15.33 | **14.33** |
| line_dist_at_conceded_shot_mean_m | 3.92 | 2.85 | **3.39** |
| line_dist_max_m | 6.90 | 5.71 | **6.31** |
| line_dist_mean_m | 3.06 | 3.04 | **3.05** |
| parries | 8 | 8 | **8** |
| parry_central_rest_pct | 3.03 | 3.03 | **3.03** |
| pct_outside_6yd | 0.09 | 0.11 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 20 | 22 | **21** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.43 | 7.61 | **7.52** |
| attacking.anchor_dist_m.forward | 14.31 | 15.26 | **14.78** |
| attacking.anchor_dist_m.goalkeeper | 1.24 | 1.25 | **1.24** |
| attacking.anchor_dist_m.midfielder | 16.60 | 17.38 | **16.99** |
| attacking.anchor_dist_shape_m.defender | 6.59 | 6.58 | **6.59** |
| attacking.anchor_dist_shape_m.forward | 9.85 | 10.13 | **9.99** |
| attacking.anchor_dist_shape_m.midfielder | 11.80 | 12.79 | **12.30** |
| attacking.bbox_area_m2 | 366.2 | 340.2 | **353.2** |
| attacking.bbox_depth_m | 20.05 | 19.46 | **19.76** |
| attacking.bbox_width_m | 17.47 | 16.69 | **17.08** |
| attacking.length_m | 20.05 | 19.46 | **19.76** |
| attacking.nearest_mate_mean_m | 10.91 | 10.49 | **10.70** |
| attacking.nearest_mate_p10_m | 4.16 | 4.02 | **4.09** |
| attacking.pct_of_open_play | 51.86 | 48.14 | **50** |
| attacking.stretch_m | 9.85 | 9.52 | **9.69** |
| attacking.width_m | 17.47 | 16.69 | **17.08** |
| defending.anchor_dist_m.defender | 7.54 | 7.48 | **7.51** |
| defending.anchor_dist_m.forward | 14.33 | 14.88 | **14.60** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.37 | **1.35** |
| defending.anchor_dist_m.midfielder | 16.28 | 16.18 | **16.23** |
| defending.anchor_dist_shape_m.defender | 8.27 | 8.34 | **8.31** |
| defending.anchor_dist_shape_m.forward | 9.53 | 9.73 | **9.63** |
| defending.anchor_dist_shape_m.midfielder | 11.60 | 12.05 | **11.82** |
| defending.bbox_area_m2 | 339.2 | 319.6 | **329.4** |
| defending.bbox_depth_m | 20.72 | 19.46 | **20.09** |
| defending.bbox_width_m | 16.14 | 16.16 | **16.15** |
| defending.length_m | 20.72 | 19.46 | **20.09** |
| defending.line_x_std_m | 6.56 | 6.01 | **6.29** |
| defending.line_x_variance_m2 | 67.57 | 57.35 | **62.46** |
| defending.nearest_mate_mean_m | 10.75 | 10.32 | **10.53** |
| defending.nearest_mate_p10_m | 4.15 | 3.93 | **4.04** |
| defending.pct_of_open_play | 48.14 | 51.86 | **50** |
| defending.pct_outfield_behind_ball | 65.46 | 66.44 | **65.95** |
| defending.stretch_m | 9.75 | 9.46 | **9.61** |
| defending.swarm2_pct | 0.25 | 0.72 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.14 | 16.16 | **16.15** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29 | 27.33 | **28.17** |
| counterpress_pct | 33.18 | 28.61 | **30.90** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.56 | **6.55** |
| forward_sprint_share_0_5s | 64.09 | 64.71 | **64.40** |
| forward_sprint_share_0_5s_7mps | 49.94 | 49.90 | **49.92** |
| forwards_staying_high_mean | 0.74 | 0.76 | **0.75** |
| in_shape_at_turnover_pct | 75.86 | 78.55 | **77.21** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.18 | **6.25** |
| mid_sprint_share_0_5s | 62.13 | 58.09 | **60.11** |
| mid_sprint_share_0_5s_7mps | 50.58 | 46.12 | **48.35** |
| outfield_stamina_end_permille | 725.2 | 863.8 | **794.5** |
| pct_outfield_behind_ball_at_3s | 60.71 | 61.31 | **61.01** |
| pct_outfield_behind_ball_at_6s | 68.51 | 67.07 | **67.79** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.45 | 8.37 | **9.41** |
| time_to_shape_s | 0.79 | 0.54 | **0.66** |
| time_to_shape_static_capped_pct | 1.45 | 0 | **0.72** |
| time_to_shape_static_excluded_pct | 18.42 | 19.17 | **18.79** |
| time_to_shape_static_s | 0.64 | 0.36 | **0.50** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.30 | 18.83 | **19.07** |
| cluster_pct | 4.90 | 5.73 | **5.31** |
| depth_m | 21.27 | 20.45 | **20.86** |
| forward_options_mean | 0.32 | 0.27 | **0.29** |
| nearest_option_dist_m | 12.58 | 12.40 | **12.49** |
| open_options_mean | 1.43 | 1.39 | **1.41** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.77 | 73.64 | **73.21** |
| passes_completed_tracked | 141 | 103.3 | **122.2** |
| release_pass_completed_pct | 84.29 | 78.82 | **81.56** |
| releases_per_10min | 16.67 | 8 | **12.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.67 | 0.67 | **1.67** |
| ticks_with_le1_option_pct | 51.71 | 52.00 | **51.86** |
| width_m | 17.08 | 15.77 | **16.43** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.66 | 10.80 | **10.73** |
| accel_gt10_pct | 49.62 | 50.24 | **49.93** |
| accel_mean_mps2 | 10.64 | 10.77 | **10.71** |
| class_time_pct.0 | 12.40 | 12.04 | **12.22** |
| class_time_pct.1 | 7.35 | 7.81 | **7.58** |
| class_time_pct.2 | 65.64 | 65.35 | **65.50** |
| class_time_pct.3 | 14.61 | 14.80 | **14.71** |
| dspeed_max_mps_per_tick | 3.54 | 3.96 | **3.75** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.39 | **3.40** |
| heading_change_pct.0_10 | 99.43 | 99.43 | **99.43** |
| heading_change_pct.10_45 | 0.55 | 0.54 | **0.54** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.80 | 15.94 | **16.37** |
| lateral_accel_mean_mps2 | 8.02 | 8.10 | **8.06** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 112.1 | 99.72 | **105.9** |
| side_flips_by_class.0_share_pct | 38.33 | 33.99 | **36.16** |
| side_flips_by_class.1_per_player_min | 44.61 | 49.64 | **47.13** |
| side_flips_by_class.1_share_pct | 9.07 | 11.03 | **10.05** |
| side_flips_by_class.2_per_player_min | 23.64 | 24.43 | **24.03** |
| side_flips_by_class.2_share_pct | 42.87 | 45.17 | **44.02** |
| side_flips_by_class.3_per_player_min | 24.15 | 23.41 | **23.78** |
| side_flips_by_class.3_share_pct | 9.73 | 9.81 | **9.77** |
| side_flips_cause.desired_per_player_min | 15.42 | 13.26 | **14.34** |
| side_flips_cause.filter_per_player_min | 16.98 | 18.08 | **17.53** |
| side_flips_cause.limiter_per_player_min | 2.03 | 2.15 | **2.09** |
| side_flips_cause.sampler_per_player_min | 1.79 | 1.85 | **1.82** |
| side_flips_per_player_min | 36.23 | 35.34 | **35.78** |
| side_flips_schmitt_per_player_min | 39.74 | 39.56 | **39.65** |
| side_flips_speed_ge3_per_player_min | 47.46 | 46.23 | **46.84** |
| side_flips_speed_lt3_per_player_min | 11.46 | 10.96 | **11.21** |
| speed_oscillation_pct | 4.35 | 4.41 | **4.38** |
| turn_rate_mean_deg_per_s | 100.2 | 100.0 | **100.1** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.40 | 2.40 | **2.40** |
| any.stuck_mean_ticks | 23.77 | 23.77 | **23.77** |
| any.stuck_pairs | 10.67 | 10.67 | **10.67** |
| any.ticks_gt1cm_per_min | 9.37 | 9.37 | **9.37** |
| any.ticks_per_min | 29.47 | 29.47 | **29.47** |
| correction_vel_corrected_p50_mps | 0.56 | 0.54 | **0.55** |
| correction_vel_corrected_p99_mps | 9.54 | 12.00 | **10.77** |
| correction_vel_corrected_pct | 0.10 | 0.11 | **0.10** |
| correction_vel_max_mps | 13.13 | 13.32 | **13.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.37 | 2.37 | **2.37** |
| opponent.stuck_mean_ticks | 23.77 | 23.77 | **23.77** |
| opponent.stuck_pairs | 10.67 | 10.67 | **10.67** |
| opponent.ticks_gt1cm_per_min | 9.37 | 9.37 | **9.37** |
| opponent.ticks_per_min | 29.43 | 29.43 | **29.43** |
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
| depth.carrier_episode_mean_ticks | 10.89 | 10.89 | **10.89** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 887 | 887 | **887** |
| depth.max_cm | 1.78 | 1.78 | **1.78** |
| depth.mean_cm | 0.74 | 0.74 | **0.74** |
| depth.onset_closing_speed_mean_mps | 1.55 | 1.55 | **1.55** |
| depth.onset_closing_speed_shallow_mean_mps | 1.55 | 1.55 | **1.55** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.98 | 37.17 | **37.58** |
| dual_chaser_pct_of_loose | 16.00 | 16.34 | **16.17** |
| dual_chaser_ticks_per_min | 318.0 | 324.5 | **321.2** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0 | **0.06** |
| engagers3_ticks_per_min | 0.90 | 0 | **0.45** |
| mark_steal_per_defender_min | 0.30 | 0.41 | **0.35** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 7 | **8.67** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 6.67 | 5 | **5.83** |
| headers_shot | 3.33 | 1.33 | **2.33** |
| jumps_gk | 17 | 21.67 | **19.33** |
| jumps_outfield | 17.33 | 17 | **17.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.76 | 20.09 | 31-46 |
| width_m | 17.08 | 16.15 | 35-48 |
| stretch_m | 9.69 | 9.61 | 7-16 |
| nearest_mate_mean_m | 10.70 | 10.53 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.09 | 4.04 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `678a19c1e3e164ed` | |
| 2 | `372bea9d98173eec` | |
| 3 | `5d939102aaa65373` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.98, shots_total = 58.33, ticks_simulated = 38782.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 2 | 3.33 | **2.67** |
| offsides | 2 | 1 | **1.50** |
| passes_completed_pct | 89.41 | 90.19 | **89.80** |
| possession_pct | 49.89 | 50.11 | **50** |
| shots | 29 | 29.33 | **29.17** |
| shots_on_target | 25.33 | 24.33 | **24.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 29 | 29.33 | **29.17** |
| goals_per_shot | 0.07 | 0.11 | **0.09** |
| mean_distance_m | 13.80 | 13.76 | **13.78** |
| outside_box_pct | 71.26 | 74.42 | **72.84** |
| penalties | 0 | 0 | **0** |
| per_10min | 28.96 | 29.29 | **29.13** |
| sot_pct | 87.36 | 82.95 | **85.15** |
| xg | 3.79 | 3.68 | **3.73** |
| xg_per_10min | 3.78 | 3.67 | **3.73** |
| xg_per_shot | 0.13 | 0.13 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 128.1 | 170.4 | **149.3** |
| clearances_per_10min | 5.66 | 4.33 | **4.99** |
| completion.ground_pct | 94.00 | 95.53 | **94.77** |
| completion.lofted_pct | 23.79 | 48.33 | **36.06** |
| completion.switch_pct | 74.60 | 43.92 | **59.26** |
| completion.through_pct | 93.20 | 93.50 | **93.35** |
| completion_pct | 88.25 | 89.45 | **88.85** |
| forward_share_pct | 66.72 | 65.01 | **65.87** |
| ground_share_pct | 42.92 | 47.12 | **45.02** |
| intercepted_pct | 6.48 | 6.64 | **6.56** |
| lofted_share_pct | 7.54 | 11.33 | **9.43** |
| mean_length_m | 13.35 | 13.07 | **13.21** |
| restart_passes_per_10min | 12.98 | 16.98 | **14.98** |
| switch_share_pct | 5.20 | 3.69 | **4.44** |
| through_share_pct | 49.54 | 41.55 | **45.55** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.32 | 7.65 | **9.49** |
| interceptions_per_10min | 11.32 | 8.32 | **9.82** |
| tackle_attempts_per_10min | 5.66 | 7.33 | **6.50** |
| tackle_success_pct | 53.70 | 27.71 | **40.70** |
| tackles_won_per_10min | 2.00 | 2.67 | **2.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.52 | 0.52 | **0.52** |
| closing_down_median_s | 0.24 | 0.36 | **0.30** |
| closing_down_unpressed_pct | 65.80 | 63.72 | **64.76** |
| pressure_share_pct | 18.93 | 15.26 | **17.09** |
| receptions_per_10min | 186.7 | 148.8 | **167.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 18.10 | 6.67 | **12.38** |
| goals_within_10s_per_10min | 1.00 | 0.33 | **0.67** |
| high_turnovers_won_per_10min | 5.33 | 4.99 | **5.16** |
| shot_pct_of_high_turnovers | 76.67 | 80 | **78.33** |
| shots_within_10s_per_10min | 4.66 | 4.66 | **4.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 7.66 | 11.33 | **9.49** |
| controlled_player_episodes_per_10min | 36.29 | 38.63 | **37.46** |
| episodes_per_10min | 87.56 | 87.56 | **87.56** |
| initiated_per_10min | 42.95 | 44.62 | **43.78** |
| off_ball_episodes_per_10min | 68.58 | 68.58 | **68.58** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 65.58 | 61.81 | **63.70** |
| catches | 13.67 | 14.33 | **14** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 22 | 20 | **21** |
| dive.down_max_ticks | 45 | 36.67 | **40.83** |
| dive.down_mean_ticks | 25.67 | 22.37 | **24.02** |
| dive.duration_max_ticks | 67 | 57.67 | **62.33** |
| dive.duration_mean_ticks | 33.88 | 31.61 | **32.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 7.34 | 0 | **3.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 260.6 | 228.0 | **244.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 267.6 | 236.0 | **251.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 32.31 | 41.94 | **37.12** |
| dive.live_ball_down_ticks | 300.3 | 278.3 | **289.3** |
| dive.live_ball_down_ticks_per_10min | 299.9 | 277.9 | **288.9** |
| dive.per_10min | 21.97 | 19.97 | **20.97** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.05 | 61.17 | **64.11** |
| excursion_mean_s | 0.44 | 0.25 | **0.35** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 14.67 | 15.67 | **15.17** |
| goals_conceded | 3.33 | 2 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.17 | 1.98 | **2.07** |
| hands.hold_mean_s | 1.41 | 1.26 | **1.34** |
| hands.holds | 14.33 | 15.67 | **15** |
| line_dist_at_conceded_shot_mean_m | 3.45 | 1.98 | **2.72** |
| line_dist_max_m | 6.31 | 5.24 | **5.77** |
| line_dist_mean_m | 3.03 | 3.05 | **3.04** |
| parries | 7.33 | 9 | **8.17** |
| parry_central_rest_pct | 0 | 14.81 | **7.41** |
| pct_outside_6yd | 0.07 | 0.04 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 21 | 23.33 | **22.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.69 | 7.63 | **7.66** |
| attacking.anchor_dist_m.forward | 14.80 | 14.49 | **14.64** |
| attacking.anchor_dist_m.goalkeeper | 1.25 | 1.24 | **1.25** |
| attacking.anchor_dist_m.midfielder | 14.85 | 16.67 | **15.76** |
| attacking.anchor_dist_shape_m.defender | 6.64 | 6.86 | **6.75** |
| attacking.anchor_dist_shape_m.forward | 9.57 | 9.95 | **9.76** |
| attacking.anchor_dist_shape_m.midfielder | 9.58 | 11.51 | **10.55** |
| attacking.bbox_area_m2 | 341.0 | 345.6 | **343.3** |
| attacking.bbox_depth_m | 19.72 | 20.01 | **19.87** |
| attacking.bbox_width_m | 16.32 | 16.44 | **16.38** |
| attacking.length_m | 19.72 | 20.01 | **19.87** |
| attacking.nearest_mate_mean_m | 10.50 | 10.53 | **10.51** |
| attacking.nearest_mate_p10_m | 3.92 | 3.73 | **3.82** |
| attacking.pct_of_open_play | 47.00 | 53.00 | **50** |
| attacking.stretch_m | 9.47 | 9.58 | **9.53** |
| attacking.width_m | 16.32 | 16.44 | **16.38** |
| defending.anchor_dist_m.defender | 7.42 | 7.32 | **7.37** |
| defending.anchor_dist_m.forward | 15.08 | 14.42 | **14.75** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.35 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.42 | 15.24 | **14.33** |
| defending.anchor_dist_shape_m.defender | 8.53 | 8.22 | **8.38** |
| defending.anchor_dist_shape_m.forward | 9.48 | 9.29 | **9.39** |
| defending.anchor_dist_shape_m.midfielder | 8.57 | 10.61 | **9.59** |
| defending.bbox_area_m2 | 334.4 | 337.0 | **335.7** |
| defending.bbox_depth_m | 19.69 | 20.87 | **20.28** |
| defending.bbox_width_m | 16.50 | 15.97 | **16.24** |
| defending.length_m | 19.69 | 20.87 | **20.28** |
| defending.line_x_std_m | 5.99 | 6.34 | **6.17** |
| defending.line_x_variance_m2 | 58.94 | 64.02 | **61.48** |
| defending.nearest_mate_mean_m | 10.54 | 10.62 | **10.58** |
| defending.nearest_mate_p10_m | 4.15 | 3.88 | **4.02** |
| defending.pct_of_open_play | 53.00 | 47.00 | **50** |
| defending.pct_outfield_behind_ball | 68.78 | 66.59 | **67.69** |
| defending.stretch_m | 9.59 | 9.81 | **9.70** |
| defending.swarm2_pct | 0.26 | 0.06 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.50 | 15.97 | **16.24** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.96 | 28.30 | **27.63** |
| counterpress_pct | 32.15 | 30.77 | **31.46** |
| forward_recovery_speed_mps_0_5s | 6.67 | 6.55 | **6.61** |
| forward_sprint_share_0_5s | 65.81 | 65.13 | **65.47** |
| forward_sprint_share_0_5s_7mps | 52.65 | 50.36 | **51.51** |
| forwards_staying_high_mean | 0.77 | 0.78 | **0.78** |
| in_shape_at_turnover_pct | 74.93 | 78.84 | **76.88** |
| mid_recovery_speed_mps_0_5s | 6.33 | 6.42 | **6.38** |
| mid_sprint_share_0_5s | 61.62 | 62.84 | **62.23** |
| mid_sprint_share_0_5s_7mps | 50.29 | 52.32 | **51.30** |
| outfield_stamina_end_permille | 900.5 | 823.8 | **862.2** |
| pct_outfield_behind_ball_at_3s | 65.74 | 69.65 | **67.70** |
| pct_outfield_behind_ball_at_6s | 70.83 | 71.72 | **71.28** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.20 | 16.30 | **12.25** |
| time_to_shape_s | 0.50 | 0.59 | **0.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.89 | 22.23 | **19.56** |
| time_to_shape_static_s | 0.33 | 0.11 | **0.22** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.87 | 20.13 | **20.00** |
| cluster_pct | 5.94 | 8.09 | **7.02** |
| depth_m | 21.21 | 20.84 | **21.03** |
| forward_options_mean | 0.30 | 0.27 | **0.28** |
| nearest_option_dist_m | 12.15 | 12.23 | **12.19** |
| open_options_mean | 1.50 | 1.43 | **1.47** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.24 | 74.65 | **74.45** |
| passes_completed_tracked | 101 | 138.7 | **119.8** |
| release_pass_completed_pct | 77.65 | 79.63 | **78.64** |
| releases_per_10min | 12.65 | 15.65 | **14.15** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.00 | 2.33 | **2.66** |
| ticks_with_le1_option_pct | 47.27 | 50.35 | **48.81** |
| width_m | 15.57 | 15.89 | **15.73** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.80 | 10.83 | **10.82** |
| accel_gt10_pct | 50.67 | 50.47 | **50.57** |
| accel_mean_mps2 | 10.79 | 10.82 | **10.81** |
| class_time_pct.0 | 11.61 | 12.08 | **11.84** |
| class_time_pct.1 | 8.27 | 7.50 | **7.89** |
| class_time_pct.2 | 65.22 | 65.49 | **65.35** |
| class_time_pct.3 | 14.91 | 14.93 | **14.92** |
| dspeed_max_mps_per_tick | 3.84 | 3.74 | **3.79** |
| heading_change_p95_deg_per_tick_gt3mps | 3.36 | 3.44 | **3.40** |
| heading_change_pct.0_10 | 99.47 | 99.39 | **99.43** |
| heading_change_pct.10_45 | 0.51 | 0.59 | **0.55** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.00 | 16.96 | **16.48** |
| lateral_accel_mean_mps2 | 8.12 | 8.15 | **8.13** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.96 | 112.1 | **105.0** |
| side_flips_by_class.0_share_pct | 33.63 | 37.81 | **35.72** |
| side_flips_by_class.1_per_player_min | 42.17 | 44.69 | **43.43** |
| side_flips_by_class.1_share_pct | 10.36 | 9.43 | **9.90** |
| side_flips_by_class.2_per_player_min | 23.64 | 23.42 | **23.53** |
| side_flips_by_class.2_share_pct | 45.76 | 42.80 | **44.28** |
| side_flips_by_class.3_per_player_min | 23.19 | 23.90 | **23.54** |
| side_flips_by_class.3_share_pct | 10.25 | 9.96 | **10.11** |
| side_flips_cause.desired_per_player_min | 12.99 | 15.06 | **14.02** |
| side_flips_cause.filter_per_player_min | 17.38 | 17.21 | **17.29** |
| side_flips_cause.limiter_per_player_min | 1.86 | 1.78 | **1.82** |
| side_flips_cause.sampler_per_player_min | 1.49 | 1.77 | **1.63** |
| side_flips_per_player_min | 33.71 | 35.81 | **34.76** |
| side_flips_schmitt_per_player_min | 39.49 | 39.83 | **39.66** |
| side_flips_speed_ge3_per_player_min | 43.40 | 46.37 | **44.89** |
| side_flips_speed_lt3_per_player_min | 12.12 | 12.55 | **12.33** |
| speed_oscillation_pct | 4.28 | 4.36 | **4.32** |
| turn_rate_mean_deg_per_s | 99.81 | 101.5 | **100.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.01 | 0.01 | **0.01** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.43 | 1.43 | **1.43** |
| any.stuck_mean_ticks | 17.28 | 17.28 | **17.28** |
| any.stuck_pairs | 5 | 5 | **5** |
| any.ticks_gt1cm_per_min | 3.37 | 3.37 | **3.37** |
| any.ticks_per_min | 13.79 | 13.79 | **13.79** |
| correction_vel_corrected_p50_mps | 0.74 | 0.69 | **0.71** |
| correction_vel_corrected_p99_mps | 7.02 | 9.77 | **8.39** |
| correction_vel_corrected_pct | 0.07 | 0.06 | **0.06** |
| correction_vel_max_mps | 9.17 | 9.95 | **9.56** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.43 | 1.43 | **1.43** |
| opponent.stuck_mean_ticks | 17.28 | 17.28 | **17.28** |
| opponent.stuck_pairs | 5 | 5 | **5** |
| opponent.ticks_gt1cm_per_min | 3.37 | 3.37 | **3.37** |
| opponent.ticks_per_min | 13.79 | 13.79 | **13.79** |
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
| depth.carrier_episode_mean_ticks | 6.51 | 6.51 | **6.51** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 603.4 | 603.4 | **603.4** |
| depth.max_cm | 1.48 | 1.48 | **1.48** |
| depth.mean_cm | 0.62 | 0.62 | **0.62** |
| depth.onset_closing_speed_mean_mps | 1.61 | 1.61 | **1.61** |
| depth.onset_closing_speed_shallow_mean_mps | 1.61 | 1.61 | **1.61** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.37 | 36.13 | **36.25** |
| dual_chaser_pct_of_loose | 17.35 | 17.77 | **17.56** |
| dual_chaser_ticks_per_min | 333.3 | 341.5 | **337.4** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.10 | 0 | **0.05** |
| mark_steal_per_defender_min | 0.21 | 0.11 | **0.16** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 8.33 | **6.33** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 2.33 | 5.33 | **3.83** |
| headers_shot | 1.33 | 2.67 | **2** |
| jumps_gk | 19.67 | 21 | **20.33** |
| jumps_outfield | 15.33 | 16.67 | **16** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.87 | 20.28 | 31-46 |
| width_m | 16.38 | 16.24 | 35-48 |
| stretch_m | 9.53 | 9.70 | 7-16 |
| nearest_mate_mean_m | 10.51 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.82 | 4.02 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f309f71113345a72` | |
| 2 | `d1b504d0370dd76a` | |
| 3 | `ba390afa363878ef` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.45, shots_total = 51, ticks_simulated = 38124.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 3.33 | **1.83** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 90.59 | 89.54 | **90.06** |
| possession_pct | 47.78 | 52.22 | **50** |
| shots | 24 | 27 | **25.50** |
| shots_on_target | 20.33 | 22.33 | **21.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24 | 27 | **25.50** |
| goals_per_shot | 0.01 | 0.13 | **0.07** |
| mean_distance_m | 13.75 | 13.40 | **13.57** |
| outside_box_pct | 71.99 | 62.55 | **67.27** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.00 | 26.99 | **25.49** |
| sot_pct | 84.93 | 82.79 | **83.86** |
| xg | 3.02 | 3.73 | **3.38** |
| xg_per_10min | 3.02 | 3.73 | **3.37** |
| xg_per_shot | 0.13 | 0.14 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.6 | 161.0 | **161.8** |
| clearances_per_10min | 3.33 | 1.67 | **2.50** |
| completion.ground_pct | 93.10 | 95.21 | **94.15** |
| completion.lofted_pct | 52.22 | 31.97 | **42.10** |
| completion.switch_pct | 75.36 | 64.50 | **69.93** |
| completion.through_pct | 91.90 | 95.11 | **93.50** |
| completion_pct | 88.65 | 86.96 | **87.81** |
| forward_share_pct | 63.46 | 66.06 | **64.76** |
| ground_share_pct | 46.65 | 44.32 | **45.48** |
| intercepted_pct | 7.10 | 7.66 | **7.38** |
| lofted_share_pct | 9.50 | 13.04 | **11.27** |
| mean_length_m | 13.62 | 13.78 | **13.70** |
| restart_passes_per_10min | 13.33 | 13.33 | **13.33** |
| switch_share_pct | 5.50 | 6.00 | **5.75** |
| through_share_pct | 43.85 | 42.65 | **43.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 7.00 | **7.66** |
| interceptions_per_10min | 12.33 | 11.33 | **11.83** |
| tackle_attempts_per_10min | 6.00 | 10.00 | **8.00** |
| tackle_success_pct | 65.40 | 68.89 | **67.15** |
| tackles_won_per_10min | 3.67 | 6.67 | **5.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.37** |
| closing_down_median_s | 0.26 | 0.09 | **0.18** |
| closing_down_unpressed_pct | 62.18 | 64.85 | **63.52** |
| pressure_share_pct | 17.73 | 18.85 | **18.29** |
| receptions_per_10min | 175.0 | 178.0 | **176.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 33.33 | **16.67** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 4.00 | 5.00 | **4.50** |
| shot_pct_of_high_turnovers | 80.56 | 83.33 | **81.94** |
| shots_within_10s_per_10min | 3.00 | 4.33 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.66 | 10.33 | **11.00** |
| controlled_player_episodes_per_10min | 46.99 | 49.32 | **48.16** |
| episodes_per_10min | 97.31 | 97.31 | **97.31** |
| initiated_per_10min | 47.99 | 49.32 | **48.66** |
| off_ball_episodes_per_10min | 75.32 | 75.32 | **75.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.25 | 60.32 | **56.78** |
| catches | 10.67 | 12.67 | **11.67** |
| claims_non_save | 2.33 | 1 | **1.67** |
| dive.count | 18.33 | 18.33 | **18.33** |
| dive.down_max_ticks | 37 | 34.33 | **35.67** |
| dive.down_mean_ticks | 22.22 | 23.80 | **23.01** |
| dive.duration_max_ticks | 50.33 | 45 | **47.67** |
| dive.duration_mean_ticks | 31.03 | 31.91 | **31.47** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.26 | 0 | **2.63** |
| dive.live_ball_down.airborne_ticks_per_10min | 238.9 | 219.6 | **229.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 252.9 | 227.3 | **240.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 50.99 | 37.99 | **44.49** |
| dive.live_ball_down_ticks | 304 | 265.3 | **284.7** |
| dive.live_ball_down_ticks_per_10min | 303.9 | 265.3 | **284.6** |
| dive.per_10min | 18.33 | 18.33 | **18.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.38 | 61.96 | **61.17** |
| excursion_mean_s | 0.26 | 0.54 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 13 | 13.67 | **13.33** |
| goals_conceded | 3.33 | 0.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.92 | 1.84 | **1.88** |
| hands.hold_mean_s | 1.12 | 1.23 | **1.18** |
| hands.holds | 12.33 | 13 | **12.67** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 1.08 | **1.98** |
| line_dist_max_m | 5.64 | 6.01 | **5.83** |
| line_dist_mean_m | 3.01 | 3.04 | **3.03** |
| parries | 9.33 | 8.33 | **8.83** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.04 | 0.09 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 20 | 21 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.11 | 8.55 | **7.83** |
| attacking.anchor_dist_m.forward | 14.79 | 15.24 | **15.01** |
| attacking.anchor_dist_m.goalkeeper | 1.28 | 1.25 | **1.26** |
| attacking.anchor_dist_m.midfielder | 14.69 | 17.68 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 6.56 | 7.20 | **6.88** |
| attacking.anchor_dist_shape_m.forward | 9.87 | 10.62 | **10.24** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 12.92 | **11.22** |
| attacking.bbox_area_m2 | 341.6 | 343.9 | **342.7** |
| attacking.bbox_depth_m | 19.37 | 19.00 | **19.19** |
| attacking.bbox_width_m | 16.84 | 17.21 | **17.03** |
| attacking.length_m | 19.37 | 19.00 | **19.19** |
| attacking.nearest_mate_mean_m | 10.58 | 10.54 | **10.56** |
| attacking.nearest_mate_p10_m | 4.01 | 3.91 | **3.96** |
| attacking.pct_of_open_play | 49.32 | 50.68 | **50** |
| attacking.stretch_m | 9.51 | 9.51 | **9.51** |
| attacking.width_m | 16.84 | 17.21 | **17.03** |
| defending.anchor_dist_m.defender | 7.27 | 7.25 | **7.26** |
| defending.anchor_dist_m.forward | 14.89 | 14.21 | **14.55** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.58 | 15.90 | **15.24** |
| defending.anchor_dist_shape_m.defender | 8.05 | 8.07 | **8.06** |
| defending.anchor_dist_shape_m.forward | 9.72 | 9.11 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 11.78 | **10.83** |
| defending.bbox_area_m2 | 335.0 | 334.2 | **334.6** |
| defending.bbox_depth_m | 20.54 | 19.86 | **20.20** |
| defending.bbox_width_m | 15.98 | 16.40 | **16.19** |
| defending.length_m | 20.54 | 19.86 | **20.20** |
| defending.line_x_std_m | 6.46 | 6.04 | **6.25** |
| defending.line_x_variance_m2 | 64.07 | 56.68 | **60.38** |
| defending.nearest_mate_mean_m | 10.53 | 10.68 | **10.60** |
| defending.nearest_mate_p10_m | 4.05 | 4.61 | **4.33** |
| defending.pct_of_open_play | 50.68 | 49.32 | **50** |
| defending.pct_outfield_behind_ball | 64.60 | 68.52 | **66.56** |
| defending.stretch_m | 9.66 | 9.55 | **9.61** |
| defending.swarm2_pct | 0.12 | 0.11 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.98 | 16.40 | **16.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.99 | 25.33 | **26.16** |
| counterpress_pct | 23.26 | 36.79 | **30.02** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.26 | **6.39** |
| forward_sprint_share_0_5s | 66.17 | 58.86 | **62.52** |
| forward_sprint_share_0_5s_7mps | 50.48 | 44.28 | **47.38** |
| forwards_staying_high_mean | 0.79 | 0.77 | **0.78** |
| in_shape_at_turnover_pct | 78.56 | 77.20 | **77.88** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.36 | **6.33** |
| mid_sprint_share_0_5s | 62.04 | 62.32 | **62.18** |
| mid_sprint_share_0_5s_7mps | 51.15 | 50.48 | **50.82** |
| outfield_stamina_end_permille | 764.8 | 750.8 | **757.8** |
| pct_outfield_behind_ball_at_3s | 63.56 | 69.82 | **66.69** |
| pct_outfield_behind_ball_at_6s | 61.97 | 68.97 | **65.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.05 | 8.12 | **11.59** |
| time_to_shape_s | 0.60 | 0.49 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.07 | 14.55 | **19.81** |
| time_to_shape_static_s | 0.14 | 0.24 | **0.19** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.11 | 19.55 | **18.83** |
| cluster_pct | 2.41 | 6.91 | **4.66** |
| depth_m | 21.20 | 19.93 | **20.56** |
| forward_options_mean | 0.31 | 0.30 | **0.30** |
| nearest_option_dist_m | 12.27 | 12.18 | **12.23** |
| open_options_mean | 1.52 | 1.47 | **1.49** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.06 | 74.58 | **74.82** |
| passes_completed_tracked | 132.3 | 127.3 | **129.8** |
| release_pass_completed_pct | 74.33 | 81.64 | **77.99** |
| releases_per_10min | 15.33 | 16.33 | **15.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 1.00 | **2.33** |
| ticks_with_le1_option_pct | 46.30 | 48.32 | **47.31** |
| width_m | 16.48 | 16.49 | **16.49** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.75 | 10.98 | **10.86** |
| accel_gt10_pct | 50.22 | 51.29 | **50.76** |
| accel_mean_mps2 | 10.72 | 10.96 | **10.84** |
| class_time_pct.0 | 11.87 | 12.26 | **12.07** |
| class_time_pct.1 | 7.76 | 7.30 | **7.53** |
| class_time_pct.2 | 65.97 | 66.17 | **66.07** |
| class_time_pct.3 | 14.40 | 14.28 | **14.34** |
| dspeed_max_mps_per_tick | 4.04 | 3.67 | **3.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.41 | **3.41** |
| heading_change_pct.0_10 | 99.46 | 99.44 | **99.45** |
| heading_change_pct.10_45 | 0.52 | 0.54 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.53 | 16.88 | **16.71** |
| lateral_accel_mean_mps2 | 8.07 | 8.23 | **8.15** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 113.0 | 107.0 | **110.0** |
| side_flips_by_class.0_share_pct | 37.17 | 36.39 | **36.78** |
| side_flips_by_class.1_per_player_min | 45.20 | 46.19 | **45.69** |
| side_flips_by_class.1_share_pct | 9.71 | 9.35 | **9.53** |
| side_flips_by_class.2_per_player_min | 23.97 | 24.34 | **24.16** |
| side_flips_by_class.2_share_pct | 43.76 | 44.71 | **44.24** |
| side_flips_by_class.3_per_player_min | 23.52 | 24.12 | **23.82** |
| side_flips_by_class.3_share_pct | 9.36 | 9.55 | **9.45** |
| side_flips_cause.desired_per_player_min | 15.20 | 14.38 | **14.79** |
| side_flips_cause.filter_per_player_min | 17.39 | 17.73 | **17.56** |
| side_flips_cause.limiter_per_player_min | 1.85 | 2.33 | **2.09** |
| side_flips_cause.sampler_per_player_min | 1.68 | 1.59 | **1.63** |
| side_flips_per_player_min | 36.13 | 36.03 | **36.08** |
| side_flips_schmitt_per_player_min | 40.23 | 39.83 | **40.03** |
| side_flips_speed_ge3_per_player_min | 46.70 | 46.81 | **46.75** |
| side_flips_speed_lt3_per_player_min | 12.70 | 11.09 | **11.89** |
| speed_oscillation_pct | 4.48 | 4.43 | **4.45** |
| turn_rate_mean_deg_per_s | 100.4 | 100.1 | **100.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.63 | 1.63 | **1.63** |
| any.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| any.ticks_per_min | 19.30 | 19.30 | **19.30** |
| correction_vel_corrected_p50_mps | 0.56 | 0.52 | **0.54** |
| correction_vel_corrected_p99_mps | 13.29 | 12.39 | **12.84** |
| correction_vel_corrected_pct | 0.08 | 0.07 | **0.08** |
| correction_vel_max_mps | 13.51 | 12.82 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.60 | 1.60 | **1.60** |
| opponent.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| opponent.ticks_per_min | 19.10 | 19.10 | **19.10** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.70 | 11.70 | **11.70** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 733.9 | 733.9 | **733.9** |
| depth.max_cm | 1.51 | 1.51 | **1.51** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.onset_closing_speed_shallow_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.22 | 38.45 | **37.84** |
| dual_chaser_pct_of_loose | 16.52 | 15.77 | **16.15** |
| dual_chaser_ticks_per_min | 340.6 | 325.7 | **333.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.38 | 0.16 | **0.27** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 6.33 | **8** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 6 | 3 | **4.50** |
| headers_shot | 2.67 | 2.67 | **2.67** |
| jumps_gk | 17 | 17.67 | **17.33** |
| jumps_outfield | 19.67 | 15.67 | **17.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.19 | 20.20 | 31-46 |
| width_m | 17.03 | 16.19 | 35-48 |
| stretch_m | 9.51 | 9.61 | 7-16 |
| nearest_mate_mean_m | 10.56 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f309f71113345a72` | |
| 2 | `d1b504d0370dd76a` | |
| 3 | `ba390afa363878ef` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.45, shots_total = 51, ticks_simulated = 38124.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 3.33 | **1.83** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 90.59 | 89.54 | **90.06** |
| possession_pct | 47.78 | 52.22 | **50** |
| shots | 24 | 27 | **25.50** |
| shots_on_target | 20.33 | 22.33 | **21.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24 | 27 | **25.50** |
| goals_per_shot | 0.01 | 0.13 | **0.07** |
| mean_distance_m | 13.75 | 13.40 | **13.57** |
| outside_box_pct | 71.99 | 62.55 | **67.27** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.00 | 26.99 | **25.49** |
| sot_pct | 84.93 | 82.79 | **83.86** |
| xg | 3.02 | 3.73 | **3.38** |
| xg_per_10min | 3.02 | 3.73 | **3.37** |
| xg_per_shot | 0.13 | 0.14 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.6 | 161.0 | **161.8** |
| clearances_per_10min | 3.33 | 1.67 | **2.50** |
| completion.ground_pct | 93.10 | 95.21 | **94.15** |
| completion.lofted_pct | 52.22 | 31.97 | **42.10** |
| completion.switch_pct | 75.36 | 64.50 | **69.93** |
| completion.through_pct | 91.90 | 95.11 | **93.50** |
| completion_pct | 88.65 | 86.96 | **87.81** |
| forward_share_pct | 63.46 | 66.06 | **64.76** |
| ground_share_pct | 46.65 | 44.32 | **45.48** |
| intercepted_pct | 7.10 | 7.66 | **7.38** |
| lofted_share_pct | 9.50 | 13.04 | **11.27** |
| mean_length_m | 13.62 | 13.78 | **13.70** |
| restart_passes_per_10min | 13.33 | 13.33 | **13.33** |
| switch_share_pct | 5.50 | 6.00 | **5.75** |
| through_share_pct | 43.85 | 42.65 | **43.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 7.00 | **7.66** |
| interceptions_per_10min | 12.33 | 11.33 | **11.83** |
| tackle_attempts_per_10min | 6.00 | 10.00 | **8.00** |
| tackle_success_pct | 65.40 | 68.89 | **67.15** |
| tackles_won_per_10min | 3.67 | 6.67 | **5.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.37** |
| closing_down_median_s | 0.26 | 0.09 | **0.18** |
| closing_down_unpressed_pct | 62.18 | 64.85 | **63.52** |
| pressure_share_pct | 17.73 | 18.85 | **18.29** |
| receptions_per_10min | 175.0 | 178.0 | **176.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 33.33 | **16.67** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 4.00 | 5.00 | **4.50** |
| shot_pct_of_high_turnovers | 80.56 | 83.33 | **81.94** |
| shots_within_10s_per_10min | 3.00 | 4.33 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.66 | 10.33 | **11.00** |
| controlled_player_episodes_per_10min | 46.99 | 49.32 | **48.16** |
| episodes_per_10min | 97.31 | 97.31 | **97.31** |
| initiated_per_10min | 47.99 | 49.32 | **48.66** |
| off_ball_episodes_per_10min | 75.32 | 75.32 | **75.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.25 | 60.32 | **56.78** |
| catches | 10.67 | 12.67 | **11.67** |
| claims_non_save | 2.33 | 1 | **1.67** |
| dive.count | 18.33 | 18.33 | **18.33** |
| dive.down_max_ticks | 37 | 34.33 | **35.67** |
| dive.down_mean_ticks | 22.22 | 23.80 | **23.01** |
| dive.duration_max_ticks | 50.33 | 45 | **47.67** |
| dive.duration_mean_ticks | 31.03 | 31.91 | **31.47** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.26 | 0 | **2.63** |
| dive.live_ball_down.airborne_ticks_per_10min | 238.9 | 219.6 | **229.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 252.9 | 227.3 | **240.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 50.99 | 37.99 | **44.49** |
| dive.live_ball_down_ticks | 304 | 265.3 | **284.7** |
| dive.live_ball_down_ticks_per_10min | 303.9 | 265.3 | **284.6** |
| dive.per_10min | 18.33 | 18.33 | **18.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.38 | 61.96 | **61.17** |
| excursion_mean_s | 0.26 | 0.54 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 13 | 13.67 | **13.33** |
| goals_conceded | 3.33 | 0.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.92 | 1.84 | **1.88** |
| hands.hold_mean_s | 1.12 | 1.23 | **1.18** |
| hands.holds | 12.33 | 13 | **12.67** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 1.08 | **1.98** |
| line_dist_max_m | 5.64 | 6.01 | **5.83** |
| line_dist_mean_m | 3.01 | 3.04 | **3.03** |
| parries | 9.33 | 8.33 | **8.83** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.04 | 0.09 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 20 | 21 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.11 | 8.55 | **7.83** |
| attacking.anchor_dist_m.forward | 14.79 | 15.24 | **15.01** |
| attacking.anchor_dist_m.goalkeeper | 1.28 | 1.25 | **1.26** |
| attacking.anchor_dist_m.midfielder | 14.69 | 17.68 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 6.56 | 7.20 | **6.88** |
| attacking.anchor_dist_shape_m.forward | 9.87 | 10.62 | **10.24** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 12.92 | **11.22** |
| attacking.bbox_area_m2 | 341.6 | 343.9 | **342.7** |
| attacking.bbox_depth_m | 19.37 | 19.00 | **19.19** |
| attacking.bbox_width_m | 16.84 | 17.21 | **17.03** |
| attacking.length_m | 19.37 | 19.00 | **19.19** |
| attacking.nearest_mate_mean_m | 10.58 | 10.54 | **10.56** |
| attacking.nearest_mate_p10_m | 4.01 | 3.91 | **3.96** |
| attacking.pct_of_open_play | 49.32 | 50.68 | **50** |
| attacking.stretch_m | 9.51 | 9.51 | **9.51** |
| attacking.width_m | 16.84 | 17.21 | **17.03** |
| defending.anchor_dist_m.defender | 7.27 | 7.25 | **7.26** |
| defending.anchor_dist_m.forward | 14.89 | 14.21 | **14.55** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.58 | 15.90 | **15.24** |
| defending.anchor_dist_shape_m.defender | 8.05 | 8.07 | **8.06** |
| defending.anchor_dist_shape_m.forward | 9.72 | 9.11 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 11.78 | **10.83** |
| defending.bbox_area_m2 | 335.0 | 334.2 | **334.6** |
| defending.bbox_depth_m | 20.54 | 19.86 | **20.20** |
| defending.bbox_width_m | 15.98 | 16.40 | **16.19** |
| defending.length_m | 20.54 | 19.86 | **20.20** |
| defending.line_x_std_m | 6.46 | 6.04 | **6.25** |
| defending.line_x_variance_m2 | 64.07 | 56.68 | **60.38** |
| defending.nearest_mate_mean_m | 10.53 | 10.68 | **10.60** |
| defending.nearest_mate_p10_m | 4.05 | 4.61 | **4.33** |
| defending.pct_of_open_play | 50.68 | 49.32 | **50** |
| defending.pct_outfield_behind_ball | 64.60 | 68.52 | **66.56** |
| defending.stretch_m | 9.66 | 9.55 | **9.61** |
| defending.swarm2_pct | 0.12 | 0.11 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.98 | 16.40 | **16.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.99 | 25.33 | **26.16** |
| counterpress_pct | 23.26 | 36.79 | **30.02** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.26 | **6.39** |
| forward_sprint_share_0_5s | 66.17 | 58.86 | **62.52** |
| forward_sprint_share_0_5s_7mps | 50.48 | 44.28 | **47.38** |
| forwards_staying_high_mean | 0.79 | 0.77 | **0.78** |
| in_shape_at_turnover_pct | 78.56 | 77.20 | **77.88** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.36 | **6.33** |
| mid_sprint_share_0_5s | 62.04 | 62.32 | **62.18** |
| mid_sprint_share_0_5s_7mps | 51.15 | 50.48 | **50.82** |
| outfield_stamina_end_permille | 764.8 | 750.8 | **757.8** |
| pct_outfield_behind_ball_at_3s | 63.56 | 69.82 | **66.69** |
| pct_outfield_behind_ball_at_6s | 61.97 | 68.97 | **65.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.05 | 8.12 | **11.59** |
| time_to_shape_s | 0.60 | 0.49 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.07 | 14.55 | **19.81** |
| time_to_shape_static_s | 0.14 | 0.24 | **0.19** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.11 | 19.55 | **18.83** |
| cluster_pct | 2.41 | 6.91 | **4.66** |
| depth_m | 21.20 | 19.93 | **20.56** |
| forward_options_mean | 0.31 | 0.30 | **0.30** |
| nearest_option_dist_m | 12.27 | 12.18 | **12.23** |
| open_options_mean | 1.52 | 1.47 | **1.49** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.06 | 74.58 | **74.82** |
| passes_completed_tracked | 132.3 | 127.3 | **129.8** |
| release_pass_completed_pct | 74.33 | 81.64 | **77.99** |
| releases_per_10min | 15.33 | 16.33 | **15.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 1.00 | **2.33** |
| ticks_with_le1_option_pct | 46.30 | 48.32 | **47.31** |
| width_m | 16.48 | 16.49 | **16.49** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.75 | 10.98 | **10.86** |
| accel_gt10_pct | 50.22 | 51.29 | **50.76** |
| accel_mean_mps2 | 10.72 | 10.96 | **10.84** |
| class_time_pct.0 | 11.87 | 12.26 | **12.07** |
| class_time_pct.1 | 7.76 | 7.30 | **7.53** |
| class_time_pct.2 | 65.97 | 66.17 | **66.07** |
| class_time_pct.3 | 14.40 | 14.28 | **14.34** |
| dspeed_max_mps_per_tick | 4.04 | 3.67 | **3.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.41 | **3.41** |
| heading_change_pct.0_10 | 99.46 | 99.44 | **99.45** |
| heading_change_pct.10_45 | 0.52 | 0.54 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.53 | 16.88 | **16.71** |
| lateral_accel_mean_mps2 | 8.07 | 8.23 | **8.15** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 113.0 | 107.0 | **110.0** |
| side_flips_by_class.0_share_pct | 37.17 | 36.39 | **36.78** |
| side_flips_by_class.1_per_player_min | 45.20 | 46.19 | **45.69** |
| side_flips_by_class.1_share_pct | 9.71 | 9.35 | **9.53** |
| side_flips_by_class.2_per_player_min | 23.97 | 24.34 | **24.16** |
| side_flips_by_class.2_share_pct | 43.76 | 44.71 | **44.24** |
| side_flips_by_class.3_per_player_min | 23.52 | 24.12 | **23.82** |
| side_flips_by_class.3_share_pct | 9.36 | 9.55 | **9.45** |
| side_flips_cause.desired_per_player_min | 15.20 | 14.38 | **14.79** |
| side_flips_cause.filter_per_player_min | 17.39 | 17.73 | **17.56** |
| side_flips_cause.limiter_per_player_min | 1.85 | 2.33 | **2.09** |
| side_flips_cause.sampler_per_player_min | 1.68 | 1.59 | **1.63** |
| side_flips_per_player_min | 36.13 | 36.03 | **36.08** |
| side_flips_schmitt_per_player_min | 40.23 | 39.83 | **40.03** |
| side_flips_speed_ge3_per_player_min | 46.70 | 46.81 | **46.75** |
| side_flips_speed_lt3_per_player_min | 12.70 | 11.09 | **11.89** |
| speed_oscillation_pct | 4.48 | 4.43 | **4.45** |
| turn_rate_mean_deg_per_s | 100.4 | 100.1 | **100.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.63 | 1.63 | **1.63** |
| any.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| any.ticks_per_min | 19.30 | 19.30 | **19.30** |
| correction_vel_corrected_p50_mps | 0.56 | 0.52 | **0.54** |
| correction_vel_corrected_p99_mps | 13.29 | 12.39 | **12.84** |
| correction_vel_corrected_pct | 0.08 | 0.07 | **0.08** |
| correction_vel_max_mps | 13.51 | 12.82 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.60 | 1.60 | **1.60** |
| opponent.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| opponent.ticks_per_min | 19.10 | 19.10 | **19.10** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.70 | 11.70 | **11.70** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 733.9 | 733.9 | **733.9** |
| depth.max_cm | 1.51 | 1.51 | **1.51** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.onset_closing_speed_shallow_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.22 | 38.45 | **37.84** |
| dual_chaser_pct_of_loose | 16.52 | 15.77 | **16.15** |
| dual_chaser_ticks_per_min | 340.6 | 325.7 | **333.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.38 | 0.16 | **0.27** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 6.33 | **8** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 6 | 3 | **4.50** |
| headers_shot | 2.67 | 2.67 | **2.67** |
| jumps_gk | 17 | 17.67 | **17.33** |
| jumps_outfield | 19.67 | 15.67 | **17.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.19 | 20.20 | 31-46 |
| width_m | 17.03 | 16.19 | 35-48 |
| stretch_m | 9.51 | 9.61 | 7-16 |
| nearest_mate_mean_m | 10.56 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0d3716b2a06f668c` | |
| 2 | `bbdb06637e8a9ac9` | |
| 3 | `3d28bcf9ccf27700` | |

Match meta (mean over seeds): goals_total = 13.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 87.28, shots_total = 60, ticks_simulated = 41279

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 3.67 | 9.67 | **6.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 88.71 | 90.92 | **89.81** |
| possession_pct | 39.81 | 60.19 | **50** |
| shots | 23.67 | 36.33 | **30** |
| shots_on_target | 18 | 29.33 | **23.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23.67 | 36.33 | **30** |
| goals_per_shot | 0.16 | 0.27 | **0.21** |
| mean_distance_m | 14.21 | 12.44 | **13.32** |
| outside_box_pct | 80.41 | 47.10 | **63.75** |
| penalties | 0 | 0 | **0** |
| per_10min | 23.66 | 36.32 | **29.99** |
| sot_pct | 75.94 | 80.94 | **78.44** |
| xg | 2.84 | 5.78 | **4.31** |
| xg_per_10min | 2.84 | 5.78 | **4.31** |
| xg_per_shot | 0.12 | 0.16 | **0.14** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 168.3 | 102.0 | **135.1** |
| clearances_per_10min | 5.33 | 1.67 | **3.50** |
| completion.ground_pct | 93.20 | 91.99 | **92.60** |
| completion.lofted_pct | 35.71 | 61.11 | **48.41** |
| completion.switch_pct | 56.94 | 100 | **78.47** |
| completion.through_pct | 91.73 | NaN | **91.73** |
| completion_pct | 87.92 | 91.05 | **89.48** |
| forward_share_pct | 61.47 | 65.70 | **63.58** |
| ground_share_pct | 48.82 | 97.01 | **72.92** |
| intercepted_pct | 8.66 | 7.49 | **8.08** |
| lofted_share_pct | 7.93 | 2.99 | **5.46** |
| mean_length_m | 12.00 | 11.12 | **11.56** |
| restart_passes_per_10min | 17.99 | 18.33 | **18.16** |
| switch_share_pct | 2.82 | 0.26 | **1.54** |
| through_share_pct | 43.24 | 0 | **21.62** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 11.66 | **10.00** |
| interceptions_per_10min | 7.33 | 14.66 | **11.00** |
| tackle_attempts_per_10min | 18.32 | 2.33 | **10.33** |
| tackle_success_pct | 60.24 | 72.22 | **66.23** |
| tackles_won_per_10min | 11.99 | 1.67 | **6.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.66 | 0.41 | **0.53** |
| closing_down_median_s | 0.45 | 0.18 | **0.32** |
| closing_down_unpressed_pct | 41.36 | 62.02 | **51.69** |
| pressure_share_pct | 26.68 | 23.20 | **24.94** |
| receptions_per_10min | 138.0 | 193.6 | **165.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.86 | 25.71 | **21.79** |
| goals_within_10s_per_10min | 1.33 | 1.67 | **1.50** |
| high_turnovers_won_per_10min | 7.33 | 5.33 | **6.33** |
| shot_pct_of_high_turnovers | 68.45 | 81.90 | **75.18** |
| shots_within_10s_per_10min | 6.00 | 4.67 | **5.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.33 | 18.66 | **14.49** |
| controlled_player_episodes_per_10min | 46.98 | 44.65 | **45.81** |
| episodes_per_10min | 93.30 | 93.30 | **93.30** |
| initiated_per_10min | 46.98 | 46.31 | **46.65** |
| off_ball_episodes_per_10min | 64.31 | 64.31 | **64.31** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 6.43 | 72.66 | **39.54** |
| catches | 1.33 | 10.33 | **5.83** |
| claims_non_save | 2.67 | 1 | **1.83** |
| dive.count | 24.33 | 17 | **20.67** |
| dive.down_max_ticks | 32 | 50 | **41** |
| dive.down_mean_ticks | 17.74 | 25.13 | **21.43** |
| dive.duration_max_ticks | 42 | 60.67 | **51.33** |
| dive.duration_mean_ticks | 23.23 | 32.23 | **27.73** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 18.72 | 12.73 | **15.73** |
| dive.live_ball_down.airborne_ticks_per_10min | 328.6 | 174.9 | **251.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 346.5 | 180.6 | **263.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 101.0 | 23.99 | **62.47** |
| dive.live_ball_down_ticks | 447.7 | 204.7 | **326.2** |
| dive.live_ball_down_ticks_per_10min | 447.5 | 204.6 | **326.0** |
| dive.per_10min | 24.33 | 16.99 | **20.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 47.72 | 63.39 | **55.56** |
| excursion_mean_s | 0.26 | 0.12 | **0.19** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4 | 11.33 | **7.67** |
| goals_conceded | 9.67 | 3.67 | **6.67** |
| goals_conceded_gk_gt3m_off_line | 7 | 2.67 | **4.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.39 | 1.81 | **1.60** |
| hands.hold_mean_s | 0.83 | 1.26 | **1.05** |
| hands.holds | 2.33 | 11.33 | **6.83** |
| line_dist_at_conceded_shot_mean_m | 3.19 | 3.00 | **3.09** |
| line_dist_max_m | 5.81 | 5.39 | **5.60** |
| line_dist_mean_m | 2.99 | 3.06 | **3.02** |
| parries | 18.67 | 4 | **11.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.04 | 0.02 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 20 | 14.33 | **17.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.74 | 8.60 | **7.67** |
| attacking.anchor_dist_m.forward | 15.56 | 14.78 | **15.17** |
| attacking.anchor_dist_m.goalkeeper | 1.29 | 1.22 | **1.26** |
| attacking.anchor_dist_m.midfielder | 15.92 | 17.11 | **16.51** |
| attacking.anchor_dist_shape_m.defender | 6.65 | 7.41 | **7.03** |
| attacking.anchor_dist_shape_m.forward | 9.78 | 10.29 | **10.04** |
| attacking.anchor_dist_shape_m.midfielder | 10.94 | 11.49 | **11.22** |
| attacking.bbox_area_m2 | 307.6 | 350.4 | **329.0** |
| attacking.bbox_depth_m | 18.75 | 20.46 | **19.60** |
| attacking.bbox_width_m | 15.60 | 16.40 | **16.00** |
| attacking.length_m | 18.75 | 20.46 | **19.60** |
| attacking.nearest_mate_mean_m | 9.96 | 10.67 | **10.31** |
| attacking.nearest_mate_p10_m | 3.49 | 3.82 | **3.65** |
| attacking.pct_of_open_play | 50.58 | 49.42 | **50** |
| attacking.stretch_m | 9.03 | 9.74 | **9.39** |
| attacking.width_m | 15.60 | 16.40 | **16.00** |
| defending.anchor_dist_m.defender | 7.99 | 7.11 | **7.55** |
| defending.anchor_dist_m.forward | 17.33 | 14.18 | **15.76** |
| defending.anchor_dist_m.goalkeeper | 1.52 | 1.27 | **1.39** |
| defending.anchor_dist_m.midfielder | 15.55 | 14.39 | **14.97** |
| defending.anchor_dist_shape_m.defender | 9.15 | 8.71 | **8.93** |
| defending.anchor_dist_shape_m.forward | 10.56 | 9.02 | **9.79** |
| defending.anchor_dist_shape_m.midfielder | 10.64 | 9.69 | **10.16** |
| defending.bbox_area_m2 | 317.5 | 334.3 | **325.9** |
| defending.bbox_depth_m | 18.36 | 19.31 | **18.84** |
| defending.bbox_width_m | 16.61 | 16.50 | **16.56** |
| defending.length_m | 18.36 | 19.31 | **18.84** |
| defending.line_x_std_m | 5.38 | 5.97 | **5.68** |
| defending.line_x_variance_m2 | 47.75 | 59.43 | **53.59** |
| defending.nearest_mate_mean_m | 10.14 | 10.61 | **10.37** |
| defending.nearest_mate_p10_m | 3.60 | 4.52 | **4.06** |
| defending.pct_of_open_play | 49.42 | 50.58 | **50** |
| defending.pct_outfield_behind_ball | 62.26 | 72.70 | **67.48** |
| defending.stretch_m | 9.19 | 9.36 | **9.27** |
| defending.swarm2_pct | 0.40 | 0.41 | **0.41** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.61 | 16.50 | **16.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.32 | 24.99 | **26.16** |
| counterpress_pct | 33.33 | 40.21 | **36.77** |
| forward_recovery_speed_mps_0_5s | 6.81 | 6.54 | **6.68** |
| forward_sprint_share_0_5s | 69.05 | 62.89 | **65.97** |
| forward_sprint_share_0_5s_7mps | 55.71 | 48.46 | **52.09** |
| forwards_staying_high_mean | 0.80 | 0.70 | **0.75** |
| in_shape_at_turnover_pct | 77.43 | 55.88 | **66.65** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.36 | **6.37** |
| mid_sprint_share_0_5s | 62.47 | 60.47 | **61.47** |
| mid_sprint_share_0_5s_7mps | 50.15 | 48.65 | **49.40** |
| outfield_stamina_end_permille | 818 | 964 | **891** |
| pct_outfield_behind_ball_at_3s | 60.47 | 75.79 | **68.13** |
| pct_outfield_behind_ball_at_6s | 68.68 | 70.37 | **69.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.29 | 23.97 | **19.13** |
| time_to_shape_s | 0.78 | 0.68 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.04 | 30.54 | **27.79** |
| time_to_shape_static_s | 0.36 | 0.87 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.42 | 27.67 | **23.54** |
| cluster_pct | 5.94 | 6.56 | **6.25** |
| depth_m | 20.44 | 22.33 | **21.38** |
| forward_options_mean | 0.34 | 0.22 | **0.28** |
| nearest_option_dist_m | 11.79 | 12.34 | **12.07** |
| open_options_mean | 1.46 | 1.27 | **1.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.11 | 61.30 | **67.20** |
| passes_completed_tracked | 146.3 | 83.33 | **114.8** |
| release_pass_completed_pct | 71.57 | 94.44 | **83.01** |
| releases_per_10min | 12.33 | 9.33 | **10.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 3.67 | **3.50** |
| ticks_with_le1_option_pct | 49.08 | 56.04 | **52.56** |
| width_m | 14.70 | 16.39 | **15.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.76 | 10.93 | **10.85** |
| accel_gt10_pct | 50.13 | 50.22 | **50.18** |
| accel_mean_mps2 | 10.75 | 10.88 | **10.82** |
| class_time_pct.0 | 10.88 | 12.33 | **11.60** |
| class_time_pct.1 | 8.90 | 7.05 | **7.97** |
| class_time_pct.2 | 66.07 | 64.88 | **65.48** |
| class_time_pct.3 | 14.15 | 15.74 | **14.94** |
| dspeed_max_mps_per_tick | 3.84 | 3.98 | **3.91** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.39 | **3.40** |
| heading_change_pct.0_10 | 99.44 | 99.44 | **99.44** |
| heading_change_pct.10_45 | 0.53 | 0.54 | **0.54** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 18.02 | 15.15 | **16.58** |
| lateral_accel_mean_mps2 | 8.10 | 8.19 | **8.15** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 123.0 | 85.16 | **104.1** |
| side_flips_by_class.0_share_pct | 36.26 | 31.97 | **34.11** |
| side_flips_by_class.1_per_player_min | 40.15 | 49.67 | **44.91** |
| side_flips_by_class.1_share_pct | 9.70 | 10.74 | **10.22** |
| side_flips_by_class.2_per_player_min | 25.36 | 23.16 | **24.26** |
| side_flips_by_class.2_share_pct | 45.55 | 45.89 | **45.72** |
| side_flips_by_class.3_per_player_min | 22.10 | 23.82 | **22.96** |
| side_flips_by_class.3_share_pct | 8.50 | 11.40 | **9.95** |
| side_flips_cause.desired_per_player_min | 15.20 | 11.39 | **13.30** |
| side_flips_cause.filter_per_player_min | 17.77 | 17.60 | **17.68** |
| side_flips_cause.limiter_per_player_min | 2.14 | 2.19 | **2.16** |
| side_flips_cause.sampler_per_player_min | 1.77 | 1.63 | **1.70** |
| side_flips_per_player_min | 36.88 | 32.81 | **34.84** |
| side_flips_schmitt_per_player_min | 39.15 | 38.31 | **38.73** |
| side_flips_speed_ge3_per_player_min | 48.08 | 43.27 | **45.67** |
| side_flips_speed_lt3_per_player_min | 12.02 | 10.58 | **11.30** |
| speed_oscillation_pct | 4.47 | 4.21 | **4.34** |
| turn_rate_mean_deg_per_s | 101.6 | 99.90 | **100.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.01 | 0.01 | **0.01** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.90 | 1.90 | **1.90** |
| any.stuck_mean_ticks | 17.97 | 17.97 | **17.97** |
| any.stuck_pairs | 7.33 | 7.33 | **7.33** |
| any.ticks_gt1cm_per_min | 7.56 | 7.56 | **7.56** |
| any.ticks_per_min | 24.52 | 24.52 | **24.52** |
| correction_vel_corrected_p50_mps | 0.67 | 0.66 | **0.66** |
| correction_vel_corrected_p99_mps | 7.68 | 13.44 | **10.56** |
| correction_vel_corrected_pct | 0.10 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.22 | 13.52 | **13.37** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.90 | 1.90 | **1.90** |
| opponent.stuck_mean_ticks | 17.97 | 17.97 | **17.97** |
| opponent.stuck_pairs | 7.33 | 7.33 | **7.33** |
| opponent.ticks_gt1cm_per_min | 7.56 | 7.56 | **7.56** |
| opponent.ticks_per_min | 24.52 | 24.52 | **24.52** |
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
| depth.carrier_episode_mean_ticks | 11.07 | 11.07 | **11.07** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 815.0 | 815.0 | **815.0** |
| depth.max_cm | 1.47 | 1.47 | **1.47** |
| depth.mean_cm | 0.57 | 0.57 | **0.57** |
| depth.onset_closing_speed_mean_mps | 1.40 | 1.40 | **1.40** |
| depth.onset_closing_speed_shallow_mean_mps | 1.40 | 1.40 | **1.40** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.53 | 34.59 | **34.06** |
| dual_chaser_pct_of_loose | 18.84 | 14.29 | **16.57** |
| dual_chaser_ticks_per_min | 340.3 | 258.1 | **299.2** |
| engagers3_pct_of_carrier_ticks | 0.00 | 0.04 | **0.02** |
| engagers3_ticks_per_min | 0.03 | 0.30 | **0.17** |
| mark_steal_per_defender_min | 0.53 | 0.54 | **0.53** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 2 | **3.33** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 3 | 1.33 | **2.17** |
| headers_shot | 1.33 | 0.67 | **1** |
| jumps_gk | 16.33 | 16 | **16.17** |
| jumps_outfield | 10 | 7.33 | **8.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.60 | 18.84 | 31-46 |
| width_m | 16.00 | 16.56 | 35-48 |
| stretch_m | 9.39 | 9.27 | 7-16 |
| nearest_mate_mean_m | 10.31 | 10.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.65 | 4.06 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `190dea49172a1b1b` | |
| 2 | `a8fa365fe19aca0f` | |
| 3 | `587e1dfea5e44dca` | |

Match meta (mean over seeds): goals_total = 15.33, open_play_minutes = 10.02, open_play_pct_of_ticks = 86.08, shots_total = 67, ticks_simulated = 41897.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 10.67 | 4.67 | **7.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 92.27 | 90.20 | **91.24** |
| possession_pct | 57.36 | 42.64 | **50** |
| shots | 34.67 | 32.33 | **33.50** |
| shots_on_target | 28.33 | 25 | **26.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 34.67 | 32.33 | **33.50** |
| goals_per_shot | 0.31 | 0.14 | **0.23** |
| mean_distance_m | 12.38 | 13.75 | **13.06** |
| outside_box_pct | 51.07 | 75.52 | **63.29** |
| penalties | 0 | 0 | **0** |
| per_10min | 34.61 | 32.27 | **33.44** |
| sot_pct | 81.83 | 78.08 | **79.95** |
| xg | 5.88 | 4.25 | **5.07** |
| xg_per_10min | 5.88 | 4.25 | **5.06** |
| xg_per_shot | 0.17 | 0.13 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 107.1 | 165.0 | **136.1** |
| clearances_per_10min | 0.67 | 2.67 | **1.67** |
| completion.ground_pct | 93.40 | 93.52 | **93.46** |
| completion.lofted_pct | 55.56 | 44.44 | **50.00** |
| completion.switch_pct | 50 | 59.05 | **54.52** |
| completion.through_pct | NaN | 94.57 | **94.57** |
| completion_pct | 92.90 | 89.89 | **91.39** |
| forward_share_pct | 71.56 | 61.01 | **66.28** |
| ground_share_pct | 98.46 | 48.31 | **73.39** |
| intercepted_pct | 6.20 | 5.24 | **5.72** |
| lofted_share_pct | 1.54 | 8.51 | **5.02** |
| mean_length_m | 11.54 | 12.06 | **11.80** |
| restart_passes_per_10min | 15.64 | 19.96 | **17.80** |
| switch_share_pct | 0.60 | 2.60 | **1.60** |
| through_share_pct | 0 | 43.18 | **21.59** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.99 | 7.32 | **8.15** |
| interceptions_per_10min | 8.65 | 6.65 | **7.65** |
| tackle_attempts_per_10min | 2.33 | 15.64 | **8.99** |
| tackle_success_pct | 72.22 | 64.85 | **68.54** |
| tackles_won_per_10min | 1.66 | 10.32 | **5.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.65 | **0.55** |
| closing_down_median_s | 0.16 | 0.46 | **0.31** |
| closing_down_unpressed_pct | 61.97 | 50.46 | **56.22** |
| pressure_share_pct | 22.32 | 23.88 | **23.10** |
| receptions_per_10min | 194.0 | 137.8 | **165.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 57.78 | 17.22 | **37.50** |
| goals_within_10s_per_10min | 2.33 | 1.33 | **1.83** |
| high_turnovers_won_per_10min | 3.99 | 7.99 | **5.99** |
| shot_pct_of_high_turnovers | 88.89 | 86.94 | **87.92** |
| shots_within_10s_per_10min | 4.32 | 7.32 | **5.82** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0.33 | 0.33 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.33 | **0.33** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12.98 | 14.64 | **13.81** |
| controlled_player_episodes_per_10min | 46.25 | 44.59 | **45.42** |
| episodes_per_10min | 81.86 | 81.86 | **81.86** |
| initiated_per_10min | 48.25 | 33.61 | **40.93** |
| off_ball_episodes_per_10min | 54.24 | 54.24 | **54.24** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 60.32 | 22.77 | **41.54** |
| catches | 12.67 | 4 | **8.33** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 21 | 25.67 | **23.33** |
| dive.down_max_ticks | 34 | 32.33 | **33.17** |
| dive.down_mean_ticks | 23.33 | 20.36 | **21.84** |
| dive.duration_max_ticks | 44.67 | 52 | **48.33** |
| dive.duration_mean_ticks | 30.30 | 26.68 | **28.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.05 | 17.77 | **12.91** |
| dive.live_ball_down.airborne_ticks_per_10min | 239.6 | 313.1 | **276.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 247.9 | 328.4 | **288.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 7.67 | **3.83** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 4.33 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 35.93 | 99.84 | **67.88** |
| dive.live_ball_down_ticks | 284.3 | 441 | **362.7** |
| dive.live_ball_down_ticks_per_10min | 283.8 | 440.2 | **362.0** |
| dive.per_10min | 20.96 | 25.62 | **23.29** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.25 | 52.52 | **56.38** |
| excursion_mean_s | 0 | 0.17 | **0.08** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 13 | 5 | **9** |
| goals_conceded | 4.67 | 10.67 | **7.67** |
| goals_conceded_gk_gt3m_off_line | 3.67 | 5.33 | **4.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 1.55 | **1.66** |
| hands.hold_mean_s | 1.35 | 1.39 | **1.37** |
| hands.holds | 12.67 | 4.67 | **8.67** |
| line_dist_at_conceded_shot_mean_m | 3.47 | 2.93 | **3.20** |
| line_dist_max_m | 5.38 | 5.41 | **5.40** |
| line_dist_mean_m | 3.04 | 3.07 | **3.05** |
| parries | 8.33 | 13.67 | **11** |
| parry_central_rest_pct | 0 | 2.78 | **1.39** |
| pct_outside_6yd | 0 | 0.03 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 21 | 17.67 | **19.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.66 | 6.54 | **7.10** |
| attacking.anchor_dist_m.forward | 14.67 | 14.18 | **14.42** |
| attacking.anchor_dist_m.goalkeeper | 1.19 | 1.22 | **1.21** |
| attacking.anchor_dist_m.midfielder | 15.44 | 14.76 | **15.10** |
| attacking.anchor_dist_shape_m.defender | 7.18 | 6.45 | **6.82** |
| attacking.anchor_dist_shape_m.forward | 9.30 | 9.80 | **9.55** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 9.65 | **9.58** |
| attacking.bbox_area_m2 | 370.5 | 344.0 | **357.2** |
| attacking.bbox_depth_m | 20.58 | 19.74 | **20.16** |
| attacking.bbox_width_m | 16.99 | 16.63 | **16.81** |
| attacking.length_m | 20.58 | 19.74 | **20.16** |
| attacking.nearest_mate_mean_m | 10.99 | 10.47 | **10.73** |
| attacking.nearest_mate_p10_m | 4.28 | 3.64 | **3.96** |
| attacking.pct_of_open_play | 49.11 | 50.89 | **50** |
| attacking.stretch_m | 9.89 | 9.60 | **9.74** |
| attacking.width_m | 16.99 | 16.63 | **16.81** |
| defending.anchor_dist_m.defender | 6.95 | 7.65 | **7.30** |
| defending.anchor_dist_m.forward | 15.43 | 15.93 | **15.68** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.39 | **1.35** |
| defending.anchor_dist_m.midfielder | 12.96 | 14.89 | **13.93** |
| defending.anchor_dist_shape_m.defender | 8.75 | 8.56 | **8.65** |
| defending.anchor_dist_shape_m.forward | 9.13 | 9.78 | **9.45** |
| defending.anchor_dist_shape_m.midfielder | 7.95 | 9.74 | **8.84** |
| defending.bbox_area_m2 | 304.7 | 330.8 | **317.8** |
| defending.bbox_depth_m | 17.57 | 19.75 | **18.66** |
| defending.bbox_width_m | 16.53 | 16.27 | **16.40** |
| defending.length_m | 17.57 | 19.75 | **18.66** |
| defending.line_x_std_m | 5.23 | 5.77 | **5.50** |
| defending.line_x_variance_m2 | 48.61 | 56.07 | **52.34** |
| defending.nearest_mate_mean_m | 10.12 | 10.53 | **10.33** |
| defending.nearest_mate_p10_m | 4.47 | 4.01 | **4.24** |
| defending.pct_of_open_play | 50.89 | 49.11 | **50** |
| defending.pct_outfield_behind_ball | 70.27 | 66.08 | **68.17** |
| defending.stretch_m | 8.95 | 9.52 | **9.23** |
| defending.swarm2_pct | 0.22 | 0.39 | **0.31** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.53 | 16.27 | **16.40** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.62 | 24.96 | **25.29** |
| counterpress_pct | 35.01 | 30.46 | **32.73** |
| forward_recovery_speed_mps_0_5s | 6.58 | 6.70 | **6.64** |
| forward_sprint_share_0_5s | 62.85 | 66.79 | **64.82** |
| forward_sprint_share_0_5s_7mps | 50.55 | 53.27 | **51.91** |
| forwards_staying_high_mean | 0.77 | 0.72 | **0.75** |
| in_shape_at_turnover_pct | 62.77 | 78.27 | **70.52** |
| mid_recovery_speed_mps_0_5s | 6.54 | 6.36 | **6.45** |
| mid_sprint_share_0_5s | 63.67 | 61.08 | **62.38** |
| mid_sprint_share_0_5s_7mps | 51.50 | 50.84 | **51.17** |
| outfield_stamina_end_permille | 962.8 | 834.4 | **898.6** |
| pct_outfield_behind_ball_at_3s | 59.98 | 67.81 | **63.90** |
| pct_outfield_behind_ball_at_6s | 66.81 | 72.24 | **69.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.39 | 10.93 | **10.66** |
| time_to_shape_s | 0.72 | 0.74 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.79 | 20.32 | **21.06** |
| time_to_shape_static_s | 0.37 | 0.42 | **0.40** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.38 | 19.97 | **22.67** |
| cluster_pct | 3.86 | 4.64 | **4.25** |
| depth_m | 23.11 | 21.00 | **22.06** |
| forward_options_mean | 0.29 | 0.23 | **0.26** |
| nearest_option_dist_m | 12.16 | 12.20 | **12.18** |
| open_options_mean | 1.43 | 1.39 | **1.41** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.86 | 72.57 | **71.72** |
| passes_completed_tracked | 87 | 144.7 | **115.8** |
| release_pass_completed_pct | 100 | 79.90 | **89.95** |
| releases_per_10min | 10.32 | 16.97 | **13.64** |
| run_abandon_per_10min | 1.00 | 0 | **0.50** |
| runs_in_behind_per_10min | 1.33 | 2.66 | **2.00** |
| ticks_with_le1_option_pct | 49.74 | 52.48 | **51.11** |
| width_m | 17.54 | 16.04 | **16.79** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.90 | 10.67 | **10.78** |
| accel_gt10_pct | 50.34 | 49.97 | **50.16** |
| accel_mean_mps2 | 10.85 | 10.66 | **10.75** |
| class_time_pct.0 | 12.07 | 11.12 | **11.59** |
| class_time_pct.1 | 7.60 | 8.46 | **8.03** |
| class_time_pct.2 | 64.28 | 64.75 | **64.52** |
| class_time_pct.3 | 16.05 | 15.67 | **15.86** |
| dspeed_max_mps_per_tick | 4.18 | 3.93 | **4.06** |
| heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.42 | **3.40** |
| heading_change_pct.0_10 | 99.48 | 99.45 | **99.46** |
| heading_change_pct.10_45 | 0.50 | 0.53 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.44 | 16.23 | **15.34** |
| lateral_accel_mean_mps2 | 8.14 | 8.23 | **8.19** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 82.01 | 123.8 | **102.9** |
| side_flips_by_class.0_share_pct | 31.13 | 39.52 | **35.32** |
| side_flips_by_class.1_per_player_min | 44.73 | 35.14 | **39.94** |
| side_flips_by_class.1_share_pct | 10.56 | 8.56 | **9.56** |
| side_flips_by_class.2_per_player_min | 22.89 | 23.13 | **23.01** |
| side_flips_by_class.2_share_pct | 46.32 | 42.99 | **44.66** |
| side_flips_by_class.3_per_player_min | 23.70 | 19.82 | **21.76** |
| side_flips_by_class.3_share_pct | 11.99 | 8.93 | **10.46** |
| side_flips_cause.desired_per_player_min | 11.16 | 15.27 | **13.21** |
| side_flips_cause.filter_per_player_min | 17.21 | 16.39 | **16.80** |
| side_flips_cause.limiter_per_player_min | 1.75 | 1.51 | **1.63** |
| side_flips_cause.sampler_per_player_min | 1.65 | 1.67 | **1.66** |
| side_flips_per_player_min | 31.77 | 34.84 | **33.30** |
| side_flips_schmitt_per_player_min | 38.16 | 38.93 | **38.55** |
| side_flips_speed_ge3_per_player_min | 41.50 | 46.13 | **43.82** |
| side_flips_speed_lt3_per_player_min | 10.44 | 10.65 | **10.54** |
| speed_oscillation_pct | 4.22 | 4.36 | **4.29** |
| turn_rate_mean_deg_per_s | 99.87 | 102.0 | **100.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.33 | 1.33 | **1.33** |
| any.stuck_mean_ticks | 28.97 | 28.97 | **28.97** |
| any.stuck_pairs | 7 | 7 | **7** |
| any.ticks_gt1cm_per_min | 7.19 | 7.19 | **7.19** |
| any.ticks_per_min | 23.99 | 23.99 | **23.99** |
| correction_vel_corrected_p50_mps | 0.64 | 0.56 | **0.60** |
| correction_vel_corrected_p99_mps | 12.90 | 7.81 | **10.36** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.38 | 12.08 | **12.73** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.06 | **0.07** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.33 | 1.33 | **1.33** |
| opponent.stuck_mean_ticks | 28.97 | 28.97 | **28.97** |
| opponent.stuck_pairs | 7 | 7 | **7** |
| opponent.ticks_gt1cm_per_min | 7.19 | 7.19 | **7.19** |
| opponent.ticks_per_min | 23.99 | 23.99 | **23.99** |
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
| depth.carrier_episode_mean_ticks | 13.33 | 13.33 | **13.33** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 632.8 | 632.8 | **632.8** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 2.19 | 2.19 | **2.19** |
| depth.onset_closing_speed_shallow_mean_mps | 2.19 | 2.19 | **2.19** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.09 | 34.20 | **35.14** |
| dual_chaser_pct_of_loose | 16.61 | 17.68 | **17.14** |
| dual_chaser_ticks_per_min | 304.0 | 323.2 | **313.6** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.03 | **0.05** |
| engagers3_ticks_per_min | 0.50 | 0.30 | **0.40** |
| mark_steal_per_defender_min | 0.41 | 0.21 | **0.31** |
| max_simultaneous_chasers | 4.67 | 4.33 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3 | 5.67 | **4.33** |
| headers_clear | 1.67 | 0.67 | **1.17** |
| headers_pass | 1 | 3.33 | **2.17** |
| headers_shot | 0.33 | 1.67 | **1** |
| jumps_gk | 18 | 17.67 | **17.83** |
| jumps_outfield | 9 | 12.33 | **10.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.16 | 18.66 | 31-46 |
| width_m | 16.81 | 16.40 | 35-48 |
| stretch_m | 9.74 | 9.23 | 7-16 |
| nearest_mate_mean_m | 10.73 | 10.33 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.24 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5c1729b2ee227af2` | |
| 2 | `66dbd38acd184e8d` | |
| 3 | `20ba2cf190e831ad` | |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.02, shots_total = 45.67, ticks_simulated = 39618.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6 | 3.67 | **4.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 93.24 | 90.43 | **91.84** |
| possession_pct | 53.30 | 46.70 | **50** |
| shots | 25.33 | 20.33 | **22.83** |
| shots_on_target | 19 | 17 | **18** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 25.33 | 20.33 | **22.83** |
| goals_per_shot | 0.22 | 0.18 | **0.20** |
| mean_distance_m | 14.96 | 15.62 | **15.29** |
| outside_box_pct | 25.31 | 28.93 | **27.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 25.30 | 20.31 | **22.80** |
| sot_pct | 74.14 | 82.76 | **78.45** |
| xg | 2.97 | 2.33 | **2.65** |
| xg_per_10min | 2.96 | 2.33 | **2.64** |
| xg_per_shot | 0.12 | 0.11 | **0.12** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.5 | 120.2 | **119.3** |
| clearances_per_10min | 1.00 | 0.33 | **0.66** |
| completion.ground_pct | 93.01 | 89.99 | **91.50** |
| completion.lofted_pct | NaN | 0 | **0** |
| completion_pct | 93.01 | 89.25 | **91.13** |
| forward_share_pct | 72.24 | 68.54 | **70.39** |
| ground_share_pct | 100 | 99.17 | **99.58** |
| intercepted_pct | 6.99 | 10.17 | **8.58** |
| lofted_share_pct | 0 | 0.83 | **0.42** |
| mean_length_m | 12.72 | 12.55 | **12.63** |
| restart_passes_per_10min | 8.65 | 10.32 | **9.49** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.98 | 8.32 | **10.15** |
| interceptions_per_10min | 11.98 | 8.32 | **10.15** |
| tackle_attempts_per_10min | 4.66 | 8.98 | **6.82** |
| tackle_success_pct | 75 | 59.26 | **67.13** |
| tackles_won_per_10min | 3.33 | 5.33 | **4.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.57 | 0.57 | **0.57** |
| closing_down_median_s | 0.32 | 0.27 | **0.29** |
| closing_down_unpressed_pct | 52.58 | 50.08 | **51.33** |
| pressure_share_pct | 34.47 | 36.91 | **35.69** |
| receptions_per_10min | 137.5 | 145.8 | **141.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25.76 | 20.63 | **23.20** |
| goals_within_10s_per_10min | 2.33 | 1.33 | **1.83** |
| high_turnovers_won_per_10min | 8.65 | 6.33 | **7.49** |
| shot_pct_of_high_turnovers | 87.27 | 73.81 | **80.54** |
| shots_within_10s_per_10min | 9.32 | 4.99 | **7.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 25.63 | 17.31 | **21.47** |
| controlled_player_episodes_per_10min | 52.26 | 50.93 | **51.60** |
| episodes_per_10min | 101.9 | 101.9 | **101.9** |
| initiated_per_10min | 48.93 | 52.93 | **50.93** |
| off_ball_episodes_per_10min | 58.93 | 58.93 | **58.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.62 | 41.27 | **25.95** |
| catches | 1.67 | 5 | **3.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 13.67 | 17 | **15.33** |
| dive.down_max_ticks | 38 | 34 | **36** |
| dive.down_mean_ticks | 18.48 | 22.63 | **20.55** |
| dive.duration_max_ticks | 46.67 | 44.67 | **45.67** |
| dive.duration_mean_ticks | 25.74 | 28.37 | **27.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.02 | 23.32 | **17.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 192.4 | 182.4 | **187.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 203.1 | 190.0 | **196.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 51.60 | 43.24 | **47.42** |
| dive.live_ball_down_ticks | 255.3 | 233.7 | **244.5** |
| dive.live_ball_down_ticks_per_10min | 255.0 | 233.3 | **244.1** |
| dive.per_10min | 13.65 | 16.97 | **15.31** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.59 | 57.46 | **53.53** |
| excursion_mean_s | 0.90 | 1.13 | **1.02** |
| excursions_gt1s_per_10min | 2.00 | 3.99 | **3.00** |
| gathers | 2.67 | 6.33 | **4.50** |
| goals_conceded | 3.67 | 6 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 4.67 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.66 | **1.38** |
| hands.hold_mean_s | 0.97 | 1.28 | **1.12** |
| hands.holds | 1.67 | 5.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.99 | 4.87 | **4.43** |
| line_dist_max_m | 7.50 | 7.81 | **7.65** |
| line_dist_mean_m | 4.50 | 4.54 | **4.52** |
| parries | 11 | 7.67 | **9.33** |
| parry_central_rest_pct | 3.03 | 0 | **1.52** |
| pct_outside_6yd | 0.79 | 1.42 | **1.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 7.67 | **6.33** |
| rush_per_10min | 5.00 | 7.65 | **6.33** |
| saves | 12.67 | 12.67 | **12.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.03 | 22.33 | **21.68** |
| attacking.anchor_dist_m.forward | 24.72 | 25.26 | **24.99** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | **2.21** |
| attacking.anchor_dist_m.midfielder | 18.94 | 17.83 | **18.39** |
| attacking.anchor_dist_shape_m.defender | 16.56 | 17.06 | **16.81** |
| attacking.anchor_dist_shape_m.forward | 17.14 | 19.40 | **18.27** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 9.55 | **9.93** |
| attacking.bbox_area_m2 | 1951.6 | 2011.6 | **1981.6** |
| attacking.bbox_depth_m | 42.83 | 42.76 | **42.79** |
| attacking.bbox_width_m | 44.19 | 45.55 | **44.87** |
| attacking.length_m | 42.83 | 42.76 | **42.79** |
| attacking.nearest_mate_mean_m | 11.97 | 12.06 | **12.02** |
| attacking.nearest_mate_p10_m | 5.49 | 5.40 | **5.44** |
| attacking.pct_of_open_play | 52.84 | 47.16 | **50** |
| attacking.stretch_m | 19.17 | 19.27 | **19.22** |
| attacking.width_m | 44.19 | 45.55 | **44.87** |
| defending.anchor_dist_m.defender | 17.67 | 19.94 | **18.80** |
| defending.anchor_dist_m.forward | 29.43 | 29.60 | **29.52** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.51 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.42 | 18.42 | **18.42** |
| defending.anchor_dist_shape_m.defender | 16.48 | 16.78 | **16.63** |
| defending.anchor_dist_shape_m.forward | 19.49 | 20.05 | **19.77** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 8.96 | **9.26** |
| defending.bbox_area_m2 | 1377.9 | 1351.1 | **1364.5** |
| defending.bbox_depth_m | 36.49 | 35.13 | **35.81** |
| defending.bbox_width_m | 36.02 | 36.22 | **36.12** |
| defending.length_m | 36.49 | 35.13 | **35.81** |
| defending.line_x_std_m | 4.58 | 4.57 | **4.57** |
| defending.line_x_variance_m2 | 49.10 | 47.16 | **48.13** |
| defending.nearest_mate_mean_m | 10.08 | 9.94 | **10.01** |
| defending.nearest_mate_p10_m | 5.24 | 4.77 | **5.00** |
| defending.pct_of_open_play | 47.16 | 52.84 | **50** |
| defending.pct_outfield_behind_ball | 78.64 | 74.88 | **76.76** |
| defending.stretch_m | 15.93 | 15.84 | **15.88** |
| defending.swarm2_pct | 0.43 | 1.57 | **1.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.02 | 36.22 | **36.12** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.97 | 23.30 | **23.13** |
| counterpress_pct | 40.57 | 33.07 | **36.82** |
| forward_recovery_speed_mps_0_5s | 7.41 | 7.32 | **7.36** |
| forward_sprint_share_0_5s | 74.80 | 73.15 | **73.97** |
| forward_sprint_share_0_5s_7mps | 64.29 | 63.30 | **63.80** |
| forwards_staying_high_mean | 1.22 | 1.52 | **1.37** |
| in_shape_at_turnover_pct | 70.60 | 57.21 | **63.91** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.54 | **6.49** |
| mid_sprint_share_0_5s | 60.32 | 61.26 | **60.79** |
| mid_sprint_share_0_5s_7mps | 48.40 | 48.55 | **48.48** |
| outfield_stamina_end_permille | 942.1 | 940.2 | **941.1** |
| pct_outfield_behind_ball_at_3s | 72.17 | 64.32 | **68.25** |
| pct_outfield_behind_ball_at_6s | 79.05 | 70.61 | **74.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.80 | 20.02 | **15.91** |
| time_to_shape_s | 0.88 | 1.44 | **1.16** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.80 | 37.21 | **31.00** |
| time_to_shape_static_s | 0.33 | 0.79 | **0.56** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 27.59 | 24.78 | **26.19** |
| cluster_pct | 4.93 | 6.46 | **5.69** |
| depth_m | 44.20 | 43.44 | **43.82** |
| forward_options_mean | 0.71 | 0.71 | **0.71** |
| nearest_option_dist_m | 13.42 | 13.16 | **13.29** |
| open_options_mean | 2.97 | 3.25 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.08 | 72.08 | **70.08** |
| passes_completed_tracked | 108.3 | 101.3 | **104.8** |
| release_pass_completed_pct | 75 | 100 | **87.50** |
| releases_per_10min | 1.00 | 1.00 | **1.00** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.33 | 2.67 | **3.50** |
| ticks_with_le1_option_pct | 31.77 | 28.38 | **30.07** |
| width_m | 45.38 | 47.52 | **46.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.58 | 9.59 | **9.59** |
| accel_gt10_pct | 46.26 | 46.62 | **46.44** |
| accel_mean_mps2 | 9.56 | 9.58 | **9.57** |
| class_time_pct.0 | 5.41 | 4.88 | **5.14** |
| class_time_pct.1 | 3.59 | 4.02 | **3.81** |
| class_time_pct.2 | 69.19 | 70.61 | **69.90** |
| class_time_pct.3 | 21.81 | 20.49 | **21.15** |
| dspeed_max_mps_per_tick | 4.79 | 3.97 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.19 | 3.20 | **3.20** |
| heading_change_pct.0_10 | 99.70 | 99.67 | **99.68** |
| heading_change_pct.10_45 | 0.29 | 0.32 | **0.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.39 | 9.50 | **9.44** |
| lateral_accel_mean_mps2 | 7.30 | 7.38 | **7.34** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 77.75 | 82.69 | **80.22** |
| side_flips_by_class.0_share_pct | 20.34 | 19.17 | **19.76** |
| side_flips_by_class.1_per_player_min | 39.54 | 42.49 | **41.01** |
| side_flips_by_class.1_share_pct | 6.84 | 8.10 | **7.47** |
| side_flips_by_class.2_per_player_min | 16.17 | 16.67 | **16.42** |
| side_flips_by_class.2_share_pct | 54.17 | 55.90 | **55.03** |
| side_flips_by_class.3_per_player_min | 17.61 | 17.30 | **17.46** |
| side_flips_by_class.3_share_pct | 18.65 | 16.83 | **17.74** |
| side_flips_cause.desired_per_player_min | 4.90 | 5.12 | **5.01** |
| side_flips_cause.filter_per_player_min | 13.85 | 14.03 | **13.94** |
| side_flips_cause.limiter_per_player_min | 1.07 | 1.05 | **1.06** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.84 | **0.84** |
| side_flips_per_player_min | 20.64 | 21.05 | **20.84** |
| side_flips_schmitt_per_player_min | 33.11 | 34.08 | **33.59** |
| side_flips_speed_ge3_per_player_min | 24.32 | 24.27 | **24.30** |
| side_flips_speed_lt3_per_player_min | 10.10 | 11.36 | **10.73** |
| speed_oscillation_pct | 3.18 | 3.23 | **3.20** |
| turn_rate_mean_deg_per_s | 88.20 | 89.32 | **88.76** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.20 | 1.20 | **1.20** |
| any.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| any.stuck_pairs | 4.67 | 4.67 | **4.67** |
| any.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| any.ticks_per_min | 13.87 | 13.87 | **13.87** |
| correction_vel_corrected_p50_mps | 1.39 | 0.50 | **0.94** |
| correction_vel_corrected_p99_mps | 11.42 | 13.41 | **12.42** |
| correction_vel_corrected_pct | 0.19 | 0.03 | **0.11** |
| correction_vel_max_mps | 13.83 | 13.47 | **13.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.18 | 0.02 | **0.10** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| opponent.stuck_pairs | 4.67 | 4.67 | **4.67** |
| opponent.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| opponent.ticks_per_min | 13.87 | 13.87 | **13.87** |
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
| depth.carrier_episode_mean_ticks | 5.83 | 5.83 | **5.83** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 665.9 | 665.9 | **665.9** |
| depth.max_cm | 1.69 | 1.69 | **1.69** |
| depth.mean_cm | 0.62 | 0.62 | **0.62** |
| depth.onset_closing_speed_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.onset_closing_speed_shallow_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.90 | 36.70 | **36.80** |
| dual_chaser_pct_of_loose | 15.55 | 14.43 | **14.99** |
| dual_chaser_ticks_per_min | 247.2 | 229.4 | **238.3** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0.44 | **0.31** |
| engagers3_ticks_per_min | 2.07 | 4.46 | **3.26** |
| mark_steal_per_defender_min | 0.24 | 0.23 | **0.23** |
| max_simultaneous_chasers | 5 | 4.33 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 1.67 | **1.83** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 0 | 0.33 | **0.17** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 12 | 11 | **11.50** |
| jumps_outfield | 3.33 | 3.33 | **3.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.79 | 35.81 | 31-46 |
| width_m | 44.87 | 36.12 | 35-48 |
| stretch_m | 19.22 (outside) | 15.88 | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.44 | 5.00 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5c1729b2ee227af2` | |
| 2 | `66dbd38acd184e8d` | |
| 3 | `20ba2cf190e831ad` | |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.02, shots_total = 45.67, ticks_simulated = 39618.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6 | 3.67 | **4.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 93.24 | 90.43 | **91.84** |
| possession_pct | 53.30 | 46.70 | **50** |
| shots | 25.33 | 20.33 | **22.83** |
| shots_on_target | 19 | 17 | **18** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 25.33 | 20.33 | **22.83** |
| goals_per_shot | 0.22 | 0.18 | **0.20** |
| mean_distance_m | 14.96 | 15.62 | **15.29** |
| outside_box_pct | 25.31 | 28.93 | **27.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 25.30 | 20.31 | **22.80** |
| sot_pct | 74.14 | 82.76 | **78.45** |
| xg | 2.97 | 2.33 | **2.65** |
| xg_per_10min | 2.96 | 2.33 | **2.64** |
| xg_per_shot | 0.12 | 0.11 | **0.12** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.5 | 120.2 | **119.3** |
| clearances_per_10min | 1.00 | 0.33 | **0.66** |
| completion.ground_pct | 93.01 | 89.99 | **91.50** |
| completion.lofted_pct | NaN | 0 | **0** |
| completion_pct | 93.01 | 89.25 | **91.13** |
| forward_share_pct | 72.24 | 68.54 | **70.39** |
| ground_share_pct | 100 | 99.17 | **99.58** |
| intercepted_pct | 6.99 | 10.17 | **8.58** |
| lofted_share_pct | 0 | 0.83 | **0.42** |
| mean_length_m | 12.72 | 12.55 | **12.63** |
| restart_passes_per_10min | 8.65 | 10.32 | **9.49** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.98 | 8.32 | **10.15** |
| interceptions_per_10min | 11.98 | 8.32 | **10.15** |
| tackle_attempts_per_10min | 4.66 | 8.98 | **6.82** |
| tackle_success_pct | 75 | 59.26 | **67.13** |
| tackles_won_per_10min | 3.33 | 5.33 | **4.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.57 | 0.57 | **0.57** |
| closing_down_median_s | 0.32 | 0.27 | **0.29** |
| closing_down_unpressed_pct | 52.58 | 50.08 | **51.33** |
| pressure_share_pct | 34.47 | 36.91 | **35.69** |
| receptions_per_10min | 137.5 | 145.8 | **141.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25.76 | 20.63 | **23.20** |
| goals_within_10s_per_10min | 2.33 | 1.33 | **1.83** |
| high_turnovers_won_per_10min | 8.65 | 6.33 | **7.49** |
| shot_pct_of_high_turnovers | 87.27 | 73.81 | **80.54** |
| shots_within_10s_per_10min | 9.32 | 4.99 | **7.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 25.63 | 17.31 | **21.47** |
| controlled_player_episodes_per_10min | 52.26 | 50.93 | **51.60** |
| episodes_per_10min | 101.9 | 101.9 | **101.9** |
| initiated_per_10min | 48.93 | 52.93 | **50.93** |
| off_ball_episodes_per_10min | 58.93 | 58.93 | **58.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.62 | 41.27 | **25.95** |
| catches | 1.67 | 5 | **3.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 13.67 | 17 | **15.33** |
| dive.down_max_ticks | 38 | 34 | **36** |
| dive.down_mean_ticks | 18.48 | 22.63 | **20.55** |
| dive.duration_max_ticks | 46.67 | 44.67 | **45.67** |
| dive.duration_mean_ticks | 25.74 | 28.37 | **27.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.02 | 23.32 | **17.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 192.4 | 182.4 | **187.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 203.1 | 190.0 | **196.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 51.60 | 43.24 | **47.42** |
| dive.live_ball_down_ticks | 255.3 | 233.7 | **244.5** |
| dive.live_ball_down_ticks_per_10min | 255.0 | 233.3 | **244.1** |
| dive.per_10min | 13.65 | 16.97 | **15.31** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.59 | 57.46 | **53.53** |
| excursion_mean_s | 0.90 | 1.13 | **1.02** |
| excursions_gt1s_per_10min | 2.00 | 3.99 | **3.00** |
| gathers | 2.67 | 6.33 | **4.50** |
| goals_conceded | 3.67 | 6 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 4.67 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.66 | **1.38** |
| hands.hold_mean_s | 0.97 | 1.28 | **1.12** |
| hands.holds | 1.67 | 5.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.99 | 4.87 | **4.43** |
| line_dist_max_m | 7.50 | 7.81 | **7.65** |
| line_dist_mean_m | 4.50 | 4.54 | **4.52** |
| parries | 11 | 7.67 | **9.33** |
| parry_central_rest_pct | 3.03 | 0 | **1.52** |
| pct_outside_6yd | 0.79 | 1.42 | **1.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 7.67 | **6.33** |
| rush_per_10min | 5.00 | 7.65 | **6.33** |
| saves | 12.67 | 12.67 | **12.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.03 | 22.33 | **21.68** |
| attacking.anchor_dist_m.forward | 24.72 | 25.26 | **24.99** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | **2.21** |
| attacking.anchor_dist_m.midfielder | 18.94 | 17.83 | **18.39** |
| attacking.anchor_dist_shape_m.defender | 16.56 | 17.06 | **16.81** |
| attacking.anchor_dist_shape_m.forward | 17.14 | 19.40 | **18.27** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 9.55 | **9.93** |
| attacking.bbox_area_m2 | 1951.6 | 2011.6 | **1981.6** |
| attacking.bbox_depth_m | 42.83 | 42.76 | **42.79** |
| attacking.bbox_width_m | 44.19 | 45.55 | **44.87** |
| attacking.length_m | 42.83 | 42.76 | **42.79** |
| attacking.nearest_mate_mean_m | 11.97 | 12.06 | **12.02** |
| attacking.nearest_mate_p10_m | 5.49 | 5.40 | **5.44** |
| attacking.pct_of_open_play | 52.84 | 47.16 | **50** |
| attacking.stretch_m | 19.17 | 19.27 | **19.22** |
| attacking.width_m | 44.19 | 45.55 | **44.87** |
| defending.anchor_dist_m.defender | 17.67 | 19.94 | **18.80** |
| defending.anchor_dist_m.forward | 29.43 | 29.60 | **29.52** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.51 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.42 | 18.42 | **18.42** |
| defending.anchor_dist_shape_m.defender | 16.48 | 16.78 | **16.63** |
| defending.anchor_dist_shape_m.forward | 19.49 | 20.05 | **19.77** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 8.96 | **9.26** |
| defending.bbox_area_m2 | 1377.9 | 1351.1 | **1364.5** |
| defending.bbox_depth_m | 36.49 | 35.13 | **35.81** |
| defending.bbox_width_m | 36.02 | 36.22 | **36.12** |
| defending.length_m | 36.49 | 35.13 | **35.81** |
| defending.line_x_std_m | 4.58 | 4.57 | **4.57** |
| defending.line_x_variance_m2 | 49.10 | 47.16 | **48.13** |
| defending.nearest_mate_mean_m | 10.08 | 9.94 | **10.01** |
| defending.nearest_mate_p10_m | 5.24 | 4.77 | **5.00** |
| defending.pct_of_open_play | 47.16 | 52.84 | **50** |
| defending.pct_outfield_behind_ball | 78.64 | 74.88 | **76.76** |
| defending.stretch_m | 15.93 | 15.84 | **15.88** |
| defending.swarm2_pct | 0.43 | 1.57 | **1.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.02 | 36.22 | **36.12** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.97 | 23.30 | **23.13** |
| counterpress_pct | 40.57 | 33.07 | **36.82** |
| forward_recovery_speed_mps_0_5s | 7.41 | 7.32 | **7.36** |
| forward_sprint_share_0_5s | 74.80 | 73.15 | **73.97** |
| forward_sprint_share_0_5s_7mps | 64.29 | 63.30 | **63.80** |
| forwards_staying_high_mean | 1.22 | 1.52 | **1.37** |
| in_shape_at_turnover_pct | 70.60 | 57.21 | **63.91** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.54 | **6.49** |
| mid_sprint_share_0_5s | 60.32 | 61.26 | **60.79** |
| mid_sprint_share_0_5s_7mps | 48.40 | 48.55 | **48.48** |
| outfield_stamina_end_permille | 942.1 | 940.2 | **941.1** |
| pct_outfield_behind_ball_at_3s | 72.17 | 64.32 | **68.25** |
| pct_outfield_behind_ball_at_6s | 79.05 | 70.61 | **74.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.80 | 20.02 | **15.91** |
| time_to_shape_s | 0.88 | 1.44 | **1.16** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.80 | 37.21 | **31.00** |
| time_to_shape_static_s | 0.33 | 0.79 | **0.56** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 27.59 | 24.78 | **26.19** |
| cluster_pct | 4.93 | 6.46 | **5.69** |
| depth_m | 44.20 | 43.44 | **43.82** |
| forward_options_mean | 0.71 | 0.71 | **0.71** |
| nearest_option_dist_m | 13.42 | 13.16 | **13.29** |
| open_options_mean | 2.97 | 3.25 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.08 | 72.08 | **70.08** |
| passes_completed_tracked | 108.3 | 101.3 | **104.8** |
| release_pass_completed_pct | 75 | 100 | **87.50** |
| releases_per_10min | 1.00 | 1.00 | **1.00** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.33 | 2.67 | **3.50** |
| ticks_with_le1_option_pct | 31.77 | 28.38 | **30.07** |
| width_m | 45.38 | 47.52 | **46.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.58 | 9.59 | **9.59** |
| accel_gt10_pct | 46.26 | 46.62 | **46.44** |
| accel_mean_mps2 | 9.56 | 9.58 | **9.57** |
| class_time_pct.0 | 5.41 | 4.88 | **5.14** |
| class_time_pct.1 | 3.59 | 4.02 | **3.81** |
| class_time_pct.2 | 69.19 | 70.61 | **69.90** |
| class_time_pct.3 | 21.81 | 20.49 | **21.15** |
| dspeed_max_mps_per_tick | 4.79 | 3.97 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.19 | 3.20 | **3.20** |
| heading_change_pct.0_10 | 99.70 | 99.67 | **99.68** |
| heading_change_pct.10_45 | 0.29 | 0.32 | **0.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.39 | 9.50 | **9.44** |
| lateral_accel_mean_mps2 | 7.30 | 7.38 | **7.34** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 77.75 | 82.69 | **80.22** |
| side_flips_by_class.0_share_pct | 20.34 | 19.17 | **19.76** |
| side_flips_by_class.1_per_player_min | 39.54 | 42.49 | **41.01** |
| side_flips_by_class.1_share_pct | 6.84 | 8.10 | **7.47** |
| side_flips_by_class.2_per_player_min | 16.17 | 16.67 | **16.42** |
| side_flips_by_class.2_share_pct | 54.17 | 55.90 | **55.03** |
| side_flips_by_class.3_per_player_min | 17.61 | 17.30 | **17.46** |
| side_flips_by_class.3_share_pct | 18.65 | 16.83 | **17.74** |
| side_flips_cause.desired_per_player_min | 4.90 | 5.12 | **5.01** |
| side_flips_cause.filter_per_player_min | 13.85 | 14.03 | **13.94** |
| side_flips_cause.limiter_per_player_min | 1.07 | 1.05 | **1.06** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.84 | **0.84** |
| side_flips_per_player_min | 20.64 | 21.05 | **20.84** |
| side_flips_schmitt_per_player_min | 33.11 | 34.08 | **33.59** |
| side_flips_speed_ge3_per_player_min | 24.32 | 24.27 | **24.30** |
| side_flips_speed_lt3_per_player_min | 10.10 | 11.36 | **10.73** |
| speed_oscillation_pct | 3.18 | 3.23 | **3.20** |
| turn_rate_mean_deg_per_s | 88.20 | 89.32 | **88.76** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.20 | 1.20 | **1.20** |
| any.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| any.stuck_pairs | 4.67 | 4.67 | **4.67** |
| any.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| any.ticks_per_min | 13.87 | 13.87 | **13.87** |
| correction_vel_corrected_p50_mps | 1.39 | 0.50 | **0.94** |
| correction_vel_corrected_p99_mps | 11.42 | 13.41 | **12.42** |
| correction_vel_corrected_pct | 0.19 | 0.03 | **0.11** |
| correction_vel_max_mps | 13.83 | 13.47 | **13.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.18 | 0.02 | **0.10** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| opponent.stuck_pairs | 4.67 | 4.67 | **4.67** |
| opponent.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| opponent.ticks_per_min | 13.87 | 13.87 | **13.87** |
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
| depth.carrier_episode_mean_ticks | 5.83 | 5.83 | **5.83** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 665.9 | 665.9 | **665.9** |
| depth.max_cm | 1.69 | 1.69 | **1.69** |
| depth.mean_cm | 0.62 | 0.62 | **0.62** |
| depth.onset_closing_speed_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.onset_closing_speed_shallow_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.90 | 36.70 | **36.80** |
| dual_chaser_pct_of_loose | 15.55 | 14.43 | **14.99** |
| dual_chaser_ticks_per_min | 247.2 | 229.4 | **238.3** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0.44 | **0.31** |
| engagers3_ticks_per_min | 2.07 | 4.46 | **3.26** |
| mark_steal_per_defender_min | 0.24 | 0.23 | **0.23** |
| max_simultaneous_chasers | 5 | 4.33 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 1.67 | **1.83** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 0 | 0.33 | **0.17** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 12 | 11 | **11.50** |
| jumps_outfield | 3.33 | 3.33 | **3.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.79 | 35.81 | 31-46 |
| width_m | 44.87 | 36.12 | 35-48 |
| stretch_m | 19.22 (outside) | 15.88 | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.44 | 5.00 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `1a14094e91ebdf4f` | |
| 2 | `d730e098f9c20238` | |
| 3 | `73142731b9e6e1e4` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.15, shots_total = 33.67, ticks_simulated = 37838.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 3 | **1.83** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 82.44 | 91.97 | **87.20** |
| possession_pct | 32.86 | 67.14 | **50** |
| shots | 4.67 | 29 | **16.83** |
| shots_on_target | 3.67 | 22.67 | **13.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 29 | **16.83** |
| goals_per_shot | 0.07 | 0.10 | **0.09** |
| mean_distance_m | 17.78 | 17.17 | **17.48** |
| outside_box_pct | 59.26 | 49.43 | **54.34** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.67 | 29 | **16.83** |
| sot_pct | 88.89 | 78.09 | **83.49** |
| xg | 0.40 | 2.49 | **1.45** |
| xg_per_10min | 0.40 | 2.49 | **1.45** |
| xg_per_shot | 0.08 | 0.09 | **0.08** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 133 | 112.7 | **122.8** |
| clearances_per_10min | 10.67 | 0.33 | **5.50** |
| completion.ground_pct | 92.81 | 91.41 | **92.11** |
| completion.lofted_pct | 37.20 | NaN | **37.20** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 91.12 | NaN | **91.12** |
| completion_pct | 77.63 | 91.41 | **84.52** |
| forward_share_pct | 67.36 | 68.06 | **67.71** |
| ground_share_pct | 34.96 | 100 | **67.48** |
| intercepted_pct | 17.53 | 7.71 | **12.62** |
| lofted_share_pct | 25.26 | 0 | **12.63** |
| mean_length_m | 17.15 | 11.72 | **14.44** |
| restart_passes_per_10min | 7.33 | 11.67 | **9.50** |
| switch_share_pct | 0.50 | 0 | **0.25** |
| through_share_pct | 39.78 | 0 | **19.89** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 17.67 | **13** |
| interceptions_per_10min | 8.67 | 23.33 | **16** |
| tackle_attempts_per_10min | 9 | 2.67 | **5.83** |
| tackle_success_pct | 88.14 | 50 | **69.07** |
| tackles_won_per_10min | 7.67 | 1.33 | **4.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.65 | 0.36 | **0.50** |
| closing_down_median_s | 0.36 | 0.12 | **0.24** |
| closing_down_unpressed_pct | 50.44 | 67.74 | **59.09** |
| pressure_share_pct | 25.04 | 21.59 | **23.31** |
| receptions_per_10min | 143.7 | 142 | **142.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 11.67 | **8.21** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 4 | 6.67 | **5.33** |
| shot_pct_of_high_turnovers | 30.16 | 76.67 | **53.41** |
| shots_within_10s_per_10min | 1.67 | 6 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.33 | 15 | **12.67** |
| controlled_player_episodes_per_10min | 45.33 | 47.67 | **46.50** |
| episodes_per_10min | 99.33 | 99.33 | **99.33** |
| initiated_per_10min | 49 | 50.33 | **49.67** |
| off_ball_episodes_per_10min | 74 | 74 | **74** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 20.25 | 86.67 | **53.46** |
| catches | 4.33 | 3.33 | **3.83** |
| claims_non_save | 1.67 | 0 | **0.83** |
| dive.count | 24 | 3 | **13.50** |
| dive.down_max_ticks | 48 | 33 | **40.50** |
| dive.down_mean_ticks | 23.31 | 25.67 | **24.49** |
| dive.duration_max_ticks | 73.33 | 46.33 | **59.83** |
| dive.duration_mean_ticks | 32.97 | 35.62 | **34.30** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 5.65 | 0 | **2.82** |
| dive.live_ball_down.airborne_ticks_per_10min | 298.7 | 29.67 | **164.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 313.7 | 30.67 | **172.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 101.7 | 3 | **52.33** |
| dive.live_ball_down_ticks | 415.3 | 33.67 | **224.5** |
| dive.live_ball_down_ticks_per_10min | 415.3 | 33.67 | **224.5** |
| dive.per_10min | 24 | 3 | **13.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.06 | 70.91 | **66.49** |
| excursion_mean_s | 1.38 | 1.17 | **1.28** |
| excursions_gt1s_per_10min | 5 | 1 | **3** |
| gathers | 6 | 3.33 | **4.67** |
| goals_conceded | 3 | 0.67 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.09 | 1.70 | **1.90** |
| hands.hold_mean_s | 1.27 | 0.96 | **1.11** |
| hands.holds | 4.67 | 3.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.13 | 0.93 | **2.03** |
| line_dist_max_m | 7.61 | 8.21 | **7.91** |
| line_dist_mean_m | 4.35 | 4.62 | **4.49** |
| parries | 15.67 | 0.67 | **8.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.64 | 0.36 | **1** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 7.67 | 2 | **4.83** |
| rush_per_10min | 7.67 | 2 | **4.83** |
| saves | 20 | 4 | **12** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.41 | 21.96 | **20.68** |
| attacking.anchor_dist_m.forward | 27.29 | 19.21 | **23.25** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.20 | **2.21** |
| attacking.anchor_dist_m.midfielder | 18.29 | 18.49 | **18.39** |
| attacking.anchor_dist_shape_m.defender | 17.95 | 14.83 | **16.39** |
| attacking.anchor_dist_shape_m.forward | 18.78 | 15.11 | **16.94** |
| attacking.anchor_dist_shape_m.midfielder | 10.02 | 11.82 | **10.92** |
| attacking.bbox_area_m2 | 1790.5 | 1997.6 | **1894.0** |
| attacking.bbox_depth_m | 40.40 | 41.90 | **41.15** |
| attacking.bbox_width_m | 42.89 | 46.70 | **44.80** |
| attacking.length_m | 40.40 | 41.90 | **41.15** |
| attacking.nearest_mate_mean_m | 11.49 | 11.95 | **11.72** |
| attacking.nearest_mate_p10_m | 5.19 | 5.71 | **5.45** |
| attacking.pct_of_open_play | 50.13 | 49.87 | **50** |
| attacking.stretch_m | 18.43 | 19.74 | **19.09** |
| attacking.width_m | 42.89 | 46.70 | **44.80** |
| defending.anchor_dist_m.defender | 19.71 | 21.21 | **20.46** |
| defending.anchor_dist_m.forward | 29.90 | 22.15 | **26.03** |
| defending.anchor_dist_m.goalkeeper | 2.59 | 2.45 | **2.52** |
| defending.anchor_dist_m.midfielder | 19.05 | 17.87 | **18.46** |
| defending.anchor_dist_shape_m.defender | 19.60 | 15.39 | **17.49** |
| defending.anchor_dist_shape_m.forward | 21.03 | 15.56 | **18.30** |
| defending.anchor_dist_shape_m.midfielder | 11.01 | 10.65 | **10.83** |
| defending.bbox_area_m2 | 1354.0 | 1512.5 | **1433.2** |
| defending.bbox_depth_m | 35.52 | 37.40 | **36.46** |
| defending.bbox_width_m | 36.61 | 38.38 | **37.50** |
| defending.length_m | 35.52 | 37.40 | **36.46** |
| defending.line_x_std_m | 5.23 | 5.66 | **5.44** |
| defending.line_x_variance_m2 | 51.06 | 60.44 | **55.75** |
| defending.nearest_mate_mean_m | 9.79 | 10.69 | **10.24** |
| defending.nearest_mate_p10_m | 4.55 | 5.83 | **5.19** |
| defending.pct_of_open_play | 49.87 | 50.13 | **50** |
| defending.pct_outfield_behind_ball | 67.56 | 79.88 | **73.72** |
| defending.stretch_m | 15.86 | 17.01 | **16.44** |
| defending.swarm2_pct | 0.59 | 0.08 | **0.34** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.61 | 38.38 | **37.50** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 16.33 | 28.67 | **22.50** |
| counterpress_pct | 37.98 | 35.43 | **36.70** |
| forward_recovery_speed_mps_0_5s | 7.06 | 7.50 | **7.28** |
| forward_sprint_share_0_5s | 67.74 | 76.16 | **71.95** |
| forward_sprint_share_0_5s_7mps | 58.16 | 66.00 | **62.08** |
| forwards_staying_high_mean | 1.63 | 1.43 | **1.53** |
| in_shape_at_turnover_pct | 60.68 | 67.68 | **64.18** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.73 | **6.48** |
| mid_sprint_share_0_5s | 56.66 | 64.48 | **60.57** |
| mid_sprint_share_0_5s_7mps | 44.48 | 53.25 | **48.86** |
| outfield_stamina_end_permille | 904 | 907.2 | **905.6** |
| pct_outfield_behind_ball_at_3s | 75.25 | 77.91 | **76.58** |
| pct_outfield_behind_ball_at_6s | 73.26 | 80.46 | **76.86** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.03 | 7.21 | **7.12** |
| time_to_shape_s | 1.23 | 0.93 | **1.08** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.88 | 12.19 | **19.54** |
| time_to_shape_static_s | 0.36 | 0.64 | **0.50** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.93 | 30.24 | **22.08** |
| cluster_pct | 6.33 | 7.13 | **6.73** |
| depth_m | 39.89 | 41.69 | **40.79** |
| forward_options_mean | 1.04 | 0.49 | **0.76** |
| nearest_option_dist_m | 12.22 | 13.05 | **12.64** |
| open_options_mean | 3.94 | 3.08 | **3.51** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 80.25 | 68.48 | **74.36** |
| passes_completed_tracked | 102.3 | 100.3 | **101.3** |
| release_pass_completed_pct | 38.89 | 100 | **69.44** |
| releases_per_10min | 4 | 1 | **2.50** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 2 | 3.67 | **2.83** |
| ticks_with_le1_option_pct | 16.58 | 25.20 | **20.89** |
| width_m | 42.97 | 47.63 | **45.30** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.37 | 9.39 | **9.38** |
| accel_gt10_pct | 44.98 | 45.06 | **45.02** |
| accel_mean_mps2 | 9.37 | 9.38 | **9.37** |
| class_time_pct.0 | 5.02 | 6.02 | **5.52** |
| class_time_pct.1 | 4.07 | 2.75 | **3.41** |
| class_time_pct.2 | 72.67 | 70.37 | **71.52** |
| class_time_pct.3 | 18.24 | 20.86 | **19.55** |
| dspeed_max_mps_per_tick | 3.74 | 4.02 | **3.88** |
| heading_change_p95_deg_per_tick_gt3mps | 3.11 | 3.11 | **3.11** |
| heading_change_pct.0_10 | 99.72 | 99.73 | **99.73** |
| heading_change_pct.10_45 | 0.27 | 0.26 | **0.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.12 | 8.76 | **8.94** |
| lateral_accel_mean_mps2 | 6.80 | 7.12 | **6.96** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 103.2 | 76.50 | **89.86** |
| side_flips_by_class.0_share_pct | 24.29 | 22.97 | **23.63** |
| side_flips_by_class.1_per_player_min | 37.11 | 45.73 | **41.42** |
| side_flips_by_class.1_share_pct | 7.10 | 6.26 | **6.68** |
| side_flips_by_class.2_per_player_min | 15.83 | 15.28 | **15.55** |
| side_flips_by_class.2_share_pct | 54.05 | 53.51 | **53.78** |
| side_flips_by_class.3_per_player_min | 17.01 | 16.58 | **16.79** |
| side_flips_by_class.3_share_pct | 14.56 | 17.25 | **15.91** |
| side_flips_cause.desired_per_player_min | 6.07 | 5.23 | **5.65** |
| side_flips_cause.filter_per_player_min | 13.30 | 13.05 | **13.17** |
| side_flips_cause.limiter_per_player_min | 0.95 | 0.97 | **0.96** |
| side_flips_cause.sampler_per_player_min | 0.97 | 0.82 | **0.89** |
| side_flips_per_player_min | 21.29 | 20.07 | **20.68** |
| side_flips_schmitt_per_player_min | 33.06 | 33.67 | **33.36** |
| side_flips_speed_ge3_per_player_min | 24.14 | 22.77 | **23.45** |
| side_flips_speed_lt3_per_player_min | 11.22 | 10.22 | **10.72** |
| speed_oscillation_pct | 3.14 | 3.06 | **3.10** |
| turn_rate_mean_deg_per_s | 81.34 | 82.22 | **81.78** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.53 | 1.53 | **1.53** |
| any.stuck_mean_ticks | 22.33 | 22.33 | **22.33** |
| any.stuck_pairs | 4.33 | 4.33 | **4.33** |
| any.ticks_gt1cm_per_min | 1.77 | 1.77 | **1.77** |
| any.ticks_per_min | 14.40 | 14.40 | **14.40** |
| correction_vel_corrected_p50_mps | 0.54 | 0.74 | **0.64** |
| correction_vel_corrected_p99_mps | 10.66 | 12.94 | **11.80** |
| correction_vel_corrected_pct | 0.02 | 0.03 | **0.03** |
| correction_vel_max_mps | 10.68 | 13.56 | **12.12** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.02 | **0.02** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.53 | 1.53 | **1.53** |
| opponent.stuck_mean_ticks | 22.33 | 22.33 | **22.33** |
| opponent.stuck_pairs | 4.33 | 4.33 | **4.33** |
| opponent.ticks_gt1cm_per_min | 1.77 | 1.77 | **1.77** |
| opponent.ticks_per_min | 14.40 | 14.40 | **14.40** |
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
| depth.carrier_episode_mean_ticks | 8.08 | 8.08 | **8.08** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 663 | 663 | **663** |
| depth.max_cm | 1.68 | 1.68 | **1.68** |
| depth.mean_cm | 0.54 | 0.54 | **0.54** |
| depth.onset_closing_speed_mean_mps | 1.61 | 1.61 | **1.61** |
| depth.onset_closing_speed_shallow_mean_mps | 1.61 | 1.61 | **1.61** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.81 | 41.36 | **41.59** |
| dual_chaser_pct_of_loose | 15.29 | 11.66 | **13.47** |
| dual_chaser_ticks_per_min | 298.2 | 226.7 | **262.5** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.00** |
| engagers3_ticks_per_min | 0.10 | 0 | **0.05** |
| mark_steal_per_defender_min | 0.25 | 0.08 | **0.17** |
| max_simultaneous_chasers | 5 | 4 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 5.33 | **7.50** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 9.33 | 3 | **6.17** |
| headers_shot | 0.33 | 2.33 | **1.33** |
| jumps_gk | 22.33 | 3 | **12.67** |
| jumps_outfield | 22.33 | 12 | **17.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.15 | 36.46 | 31-46 |
| width_m | 44.80 | 37.50 | 35-48 |
| stretch_m | 19.09 (outside) | 16.44 (outside) | 7-16 |
| nearest_mate_mean_m | 11.72 | 10.24 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.45 | 5.19 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6e28b8dc1caee949` | |
| 2 | `cbf89865345d55a6` | |
| 3 | `afc5b289902ec9f5` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.41, shots_total = 31.67, ticks_simulated = 37733.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 3.67 | 0 | **1.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 87.76 | 82.16 | **84.96** |
| possession_pct | 66.91 | 33.09 | **50** |
| shots | 24.67 | 7 | **15.83** |
| shots_on_target | 21 | 5.33 | **13.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24.67 | 7 | **15.83** |
| goals_per_shot | 0.15 | 0 | **0.07** |
| mean_distance_m | 16.92 | 17.52 | **17.22** |
| outside_box_pct | 44.89 | 55.68 | **50.29** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.67 | 7 | **15.83** |
| sot_pct | 85.59 | 67.80 | **76.70** |
| xg | 2.47 | 0.67 | **1.57** |
| xg_per_10min | 2.47 | 0.67 | **1.57** |
| xg_per_shot | 0.10 | 0.10 | **0.10** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 114 | 135.7 | **124.8** |
| clearances_per_10min | 1 | 10.33 | **5.67** |
| completion.ground_pct | 88.21 | 96.39 | **92.30** |
| completion.lofted_pct | NaN | 33.17 | **33.17** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | NaN | 93.37 | **93.37** |
| completion_pct | 88.21 | 78.19 | **83.20** |
| forward_share_pct | 69.13 | 68.38 | **68.75** |
| ground_share_pct | 100 | 38.83 | **69.41** |
| intercepted_pct | 11.25 | 17.83 | **14.54** |
| lofted_share_pct | 0 | 27.42 | **13.71** |
| mean_length_m | 12.22 | 17.03 | **14.63** |
| restart_passes_per_10min | 7.67 | 9 | **8.33** |
| switch_share_pct | 0 | 0.74 | **0.37** |
| through_share_pct | 0 | 33.76 | **16.88** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.67 | 12.33 | **15.50** |
| interceptions_per_10min | 24.33 | 12.67 | **18.50** |
| tackle_attempts_per_10min | 1.67 | 8.33 | **5** |
| tackle_success_pct | 83.33 | 86.11 | **84.72** |
| tackles_won_per_10min | 1.33 | 7 | **4.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.58 | **0.43** |
| closing_down_median_s | 0.02 | 0.33 | **0.17** |
| closing_down_unpressed_pct | 68.58 | 46.21 | **57.40** |
| pressure_share_pct | 19.95 | 28.40 | **24.17** |
| receptions_per_10min | 145.7 | 142 | **143.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.22 | 0 | **6.11** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 5 | 8.67 | **6.83** |
| shot_pct_of_high_turnovers | 76.67 | 33.71 | **55.19** |
| shots_within_10s_per_10min | 4 | 4 | **4** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.33 | 11.67 | **13.50** |
| controlled_player_episodes_per_10min | 45 | 49.33 | **47.17** |
| episodes_per_10min | 99.33 | 99.33 | **99.33** |
| initiated_per_10min | 51.33 | 48 | **49.67** |
| off_ball_episodes_per_10min | 72.33 | 72.33 | **72.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.33 | 35.76 | **44.55** |
| catches | 3.33 | 6.33 | **4.83** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 3.33 | 19 | **11.17** |
| dive.down_max_ticks | 23.33 | 45.33 | **34.33** |
| dive.down_mean_ticks | 24.31 | 24.01 | **24.16** |
| dive.duration_max_ticks | 32 | 67.33 | **49.67** |
| dive.duration_mean_ticks | 34.21 | 32.59 | **33.40** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 10.32 | **5.16** |
| dive.live_ball_down.airborne_ticks_per_10min | 40 | 237.7 | **138.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 41.33 | 248 | **144.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 3.33 | **1.67** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.33 | 69.33 | **37.83** |
| dive.live_ball_down_ticks | 47.67 | 320.7 | **184.2** |
| dive.live_ball_down_ticks_per_10min | 47.67 | 320.7 | **184.2** |
| dive.per_10min | 3.33 | 19 | **11.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.40 | 62.36 | **63.88** |
| excursion_mean_s | 0.82 | 1.31 | **1.06** |
| excursions_gt1s_per_10min | 0.67 | 7.33 | **4** |
| gathers | 3.33 | 7 | **5.17** |
| goals_conceded | 0 | 3.67 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 2 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 2.26 | **1.82** |
| hands.hold_mean_s | 1.08 | 1.51 | **1.29** |
| hands.holds | 3.33 | 6.67 | **5** |
| line_dist_at_conceded_shot_mean_m | 0 | 3.92 | **1.96** |
| line_dist_max_m | 6.21 | 7.94 | **7.07** |
| line_dist_mean_m | 4.54 | 4.46 | **4.50** |
| parries | 2.33 | 11.33 | **6.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.23 | 2.37 | **1.30** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 10.33 | **5.83** |
| rush_per_10min | 1.33 | 10.33 | **5.83** |
| saves | 5.67 | 17.67 | **11.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.95 | 19.51 | **19.73** |
| attacking.anchor_dist_m.forward | 23.43 | 24.42 | **23.93** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.32 | **2.27** |
| attacking.anchor_dist_m.midfielder | 17.79 | 17.51 | **17.65** |
| attacking.anchor_dist_shape_m.defender | 14.78 | 15.84 | **15.31** |
| attacking.anchor_dist_shape_m.forward | 17.19 | 17.80 | **17.49** |
| attacking.anchor_dist_shape_m.midfielder | 10.41 | 9.98 | **10.19** |
| attacking.bbox_area_m2 | 1908.2 | 1969.3 | **1938.8** |
| attacking.bbox_depth_m | 42.06 | 42.13 | **42.10** |
| attacking.bbox_width_m | 44.53 | 45.17 | **44.85** |
| attacking.length_m | 42.06 | 42.13 | **42.10** |
| attacking.nearest_mate_mean_m | 11.71 | 12.09 | **11.90** |
| attacking.nearest_mate_p10_m | 5.41 | 5.37 | **5.39** |
| attacking.pct_of_open_play | 49.56 | 50.44 | **50** |
| attacking.stretch_m | 19.32 | 19.32 | **19.32** |
| attacking.width_m | 44.53 | 45.17 | **44.85** |
| defending.anchor_dist_m.defender | 17.68 | 19.98 | **18.83** |
| defending.anchor_dist_m.forward | 26.26 | 28.43 | **27.34** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.70 | **2.58** |
| defending.anchor_dist_m.midfielder | 16.06 | 18.71 | **17.38** |
| defending.anchor_dist_shape_m.defender | 14.86 | 17.61 | **16.23** |
| defending.anchor_dist_shape_m.forward | 18.52 | 20.22 | **19.37** |
| defending.anchor_dist_shape_m.midfielder | 9.03 | 10.53 | **9.78** |
| defending.bbox_area_m2 | 1542.2 | 1414.3 | **1478.2** |
| defending.bbox_depth_m | 39.51 | 35.75 | **37.63** |
| defending.bbox_width_m | 37.59 | 37.35 | **37.47** |
| defending.length_m | 39.51 | 35.75 | **37.63** |
| defending.line_x_std_m | 5.76 | 5.52 | **5.64** |
| defending.line_x_variance_m2 | 64.13 | 57.14 | **60.63** |
| defending.nearest_mate_mean_m | 10.78 | 9.95 | **10.37** |
| defending.nearest_mate_p10_m | 5.92 | 4.50 | **5.21** |
| defending.pct_of_open_play | 50.44 | 49.56 | **50** |
| defending.pct_outfield_behind_ball | 79.01 | 67.49 | **73.25** |
| defending.stretch_m | 17.24 | 16.10 | **16.67** |
| defending.swarm2_pct | 0.06 | 0.13 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.59 | 37.35 | **37.47** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.33 | 16.67 | **23** |
| counterpress_pct | 51.03 | 49.42 | **50.22** |
| forward_recovery_speed_mps_0_5s | 7.33 | 7.31 | **7.32** |
| forward_sprint_share_0_5s | 72.84 | 73.05 | **72.95** |
| forward_sprint_share_0_5s_7mps | 63.12 | 63.05 | **63.09** |
| forwards_staying_high_mean | 1.11 | 1.57 | **1.34** |
| in_shape_at_turnover_pct | 79.35 | 52.13 | **65.74** |
| mid_recovery_speed_mps_0_5s | 6.61 | 6.46 | **6.53** |
| mid_sprint_share_0_5s | 62.47 | 60.02 | **61.24** |
| mid_sprint_share_0_5s_7mps | 51.71 | 47.54 | **49.63** |
| outfield_stamina_end_permille | 909.6 | 906.0 | **907.8** |
| pct_outfield_behind_ball_at_3s | 78.56 | 71.16 | **74.86** |
| pct_outfield_behind_ball_at_6s | 85.10 | 76.85 | **80.98** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.49 | 19.79 | **15.14** |
| time_to_shape_s | 0.62 | 1.57 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.30 | 39.59 | **27.94** |
| time_to_shape_static_s | 0.26 | 1.00 | **0.63** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 29.17 | 13.05 | **21.11** |
| cluster_pct | 7.35 | 4.98 | **6.17** |
| depth_m | 43.01 | 40.80 | **41.91** |
| forward_options_mean | 0.48 | 0.77 | **0.62** |
| nearest_option_dist_m | 13.08 | 12.22 | **12.65** |
| open_options_mean | 2.91 | 3.71 | **3.31** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.81 | 76.75 | **73.28** |
| passes_completed_tracked | 97.33 | 103 | **100.2** |
| release_pass_completed_pct | 100 | 76.67 | **88.33** |
| releases_per_10min | 0.33 | 4.67 | **2.50** |
| run_abandon_per_10min | 1 | 0.33 | **0.67** |
| runs_in_behind_per_10min | 3.67 | 2 | **2.83** |
| ticks_with_le1_option_pct | 29.13 | 19.20 | **24.16** |
| width_m | 45.42 | 45.05 | **45.24** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.61 | 9.43 | **9.52** |
| accel_gt10_pct | 46.22 | 45.23 | **45.72** |
| accel_mean_mps2 | 9.59 | 9.43 | **9.51** |
| class_time_pct.0 | 6.13 | 5.05 | **5.59** |
| class_time_pct.1 | 2.78 | 3.93 | **3.35** |
| class_time_pct.2 | 69.66 | 72.44 | **71.05** |
| class_time_pct.3 | 21.43 | 18.58 | **20.01** |
| dspeed_max_mps_per_tick | 5.01 | 3.95 | **4.48** |
| heading_change_p95_deg_per_tick_gt3mps | 3.11 | 3.15 | **3.13** |
| heading_change_pct.0_10 | 99.73 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.26 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.28 | 9.22 | **9.25** |
| lateral_accel_mean_mps2 | 7.26 | 6.93 | **7.10** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 73.82 | 99.04 | **86.43** |
| side_flips_by_class.0_share_pct | 21.44 | 23.53 | **22.48** |
| side_flips_by_class.1_per_player_min | 48.60 | 40.69 | **44.64** |
| side_flips_by_class.1_share_pct | 6.40 | 7.55 | **6.98** |
| side_flips_by_class.2_per_player_min | 16.26 | 15.72 | **15.99** |
| side_flips_by_class.2_share_pct | 53.62 | 53.72 | **53.67** |
| side_flips_by_class.3_per_player_min | 18.23 | 17.40 | **17.81** |
| side_flips_by_class.3_share_pct | 18.53 | 15.20 | **16.87** |
| side_flips_cause.desired_per_player_min | 5.28 | 5.78 | **5.53** |
| side_flips_cause.filter_per_player_min | 14.09 | 13.33 | **13.71** |
| side_flips_cause.limiter_per_player_min | 0.95 | 1.09 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.78 | 1.00 | **0.89** |
| side_flips_per_player_min | 21.11 | 21.20 | **21.16** |
| side_flips_schmitt_per_player_min | 34.30 | 33.90 | **34.10** |
| side_flips_speed_ge3_per_player_min | 24.43 | 23.96 | **24.20** |
| side_flips_speed_lt3_per_player_min | 9.54 | 11.44 | **10.49** |
| speed_oscillation_pct | 3.02 | 3.12 | **3.07** |
| turn_rate_mean_deg_per_s | 84.02 | 82.80 | **83.41** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.03 | 2.03 | **2.03** |
| any.stuck_mean_ticks | 26.84 | 26.84 | **26.84** |
| any.stuck_pairs | 9 | 9 | **9** |
| any.ticks_gt1cm_per_min | 8.70 | 8.70 | **8.70** |
| any.ticks_per_min | 28.77 | 28.77 | **28.77** |
| correction_vel_corrected_p50_mps | 0.64 | 0.80 | **0.72** |
| correction_vel_corrected_p99_mps | 12.92 | 5.81 | **9.37** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.04** |
| correction_vel_max_mps | 13.53 | 9.92 | **11.73** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2 | 2 | **2** |
| opponent.stuck_mean_ticks | 26.84 | 26.84 | **26.84** |
| opponent.stuck_pairs | 9 | 9 | **9** |
| opponent.ticks_gt1cm_per_min | 8.70 | 8.70 | **8.70** |
| opponent.ticks_per_min | 28.73 | 28.73 | **28.73** |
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
| depth.carrier_episode_mean_ticks | 20.89 | 20.89 | **20.89** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 863 | 863 | **863** |
| depth.max_cm | 1.78 | 1.78 | **1.78** |
| depth.mean_cm | 0.74 | 0.74 | **0.74** |
| depth.onset_closing_speed_mean_mps | 2.54 | 2.54 | **2.54** |
| depth.onset_closing_speed_shallow_mean_mps | 2.54 | 2.54 | **2.54** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.41 | 41.35 | **40.88** |
| dual_chaser_pct_of_loose | 13.49 | 14.46 | **13.98** |
| dual_chaser_ticks_per_min | 267.7 | 287.9 | **277.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.04 | 0.22 | **0.13** |
| max_simultaneous_chasers | 3.67 | 4.67 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 12 | **7** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 1.67 | 11.67 | **6.67** |
| headers_shot | 0.33 | 0.33 | **0.33** |
| jumps_gk | 3.33 | 15.67 | **9.50** |
| jumps_outfield | 13 | 21 | **17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.10 | 37.63 | 31-46 |
| width_m | 44.85 | 37.47 | 35-48 |
| stretch_m | 19.32 (outside) | 16.67 (outside) | 7-16 |
| nearest_mate_mean_m | 11.90 | 10.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.39 | 5.21 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f680331dcf6b0100` | |
| 2 | `dd7ac65dcfe5cc6b` | |
| 3 | `c6293259c1d7c4d2` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 98.07, shots_total = 18, ticks_simulated = 36720

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.79 | 82.46 | **82.12** |
| possession_pct | 46.37 | 53.63 | **50** |
| shots | 7.67 | 10.33 | **9** |
| shots_on_target | 5.67 | 6.67 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.67 | 10.33 | **9** |
| goals_per_shot | 0.06 | 0 | **0.03** |
| mean_distance_m | 18.59 | 18.00 | **18.29** |
| outside_box_pct | 65.71 | 47.19 | **56.45** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.66 | 10.33 | **9.00** |
| sot_pct | 73.49 | 64.86 | **69.18** |
| xg | 0.56 | 0.79 | **0.68** |
| xg_per_10min | 0.56 | 0.79 | **0.68** |
| xg_per_shot | 0.08 | 0.08 | **0.08** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.6 | 143.6 | **145.6** |
| clearances_per_10min | 4.33 | 2.33 | **3.33** |
| completion.ground_pct | 91.05 | 95.96 | **93.50** |
| completion.lofted_pct | 34.02 | 41.63 | **37.83** |
| completion.switch_pct | 83.33 | 50 | **66.67** |
| completion.through_pct | 95.34 | 93.56 | **94.45** |
| completion_pct | 79.07 | 80.75 | **79.91** |
| forward_share_pct | 62.47 | 65.85 | **64.16** |
| ground_share_pct | 43.65 | 36.86 | **40.25** |
| intercepted_pct | 15.40 | 15.33 | **15.37** |
| lofted_share_pct | 23.03 | 26.86 | **24.95** |
| mean_length_m | 16.29 | 16.39 | **16.34** |
| restart_passes_per_10min | 5.67 | 9.33 | **7.50** |
| switch_share_pct | 1.01 | 1.40 | **1.20** |
| through_share_pct | 33.32 | 36.28 | **34.80** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.66 | 18.33 | **18.99** |
| interceptions_per_10min | 22.33 | 22.33 | **22.33** |
| tackle_attempts_per_10min | 8.66 | 5.00 | **6.83** |
| tackle_success_pct | 52.43 | 64.44 | **58.44** |
| tackles_won_per_10min | 4.67 | 3.00 | **3.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.51 | **0.47** |
| closing_down_median_s | 0.15 | 0.10 | **0.13** |
| closing_down_unpressed_pct | 63.71 | 67.76 | **65.73** |
| pressure_share_pct | 17.51 | 16.55 | **17.03** |
| receptions_per_10min | 153.3 | 155.3 | **154.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 0 | **2.78** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 6.66 | 3.67 | **5.17** |
| shot_pct_of_high_turnovers | 47.22 | 44.44 | **45.83** |
| shots_within_10s_per_10min | 3.33 | 1.67 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12.33 | 12.66 | **12.50** |
| controlled_player_episodes_per_10min | 55.65 | 53.99 | **54.82** |
| episodes_per_10min | 105.6 | 105.6 | **105.6** |
| initiated_per_10min | 53.32 | 52.32 | **52.82** |
| off_ball_episodes_per_10min | 80.64 | 80.64 | **80.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 69.97 | 65.28 | **67.63** |
| catches | 4.67 | 3.33 | **4** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 5.33 | **6** |
| dive.down_max_ticks | 47.67 | 53.67 | **50.67** |
| dive.down_mean_ticks | 33.42 | 35.38 | **34.40** |
| dive.duration_max_ticks | 73.67 | 82 | **77.83** |
| dive.duration_mean_ticks | 47.08 | 49.75 | **48.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 80.30 | 60.31 | **70.30** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 82.30 | 61.64 | **71.97** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.00 | 9.99 | **10.00** |
| dive.live_ball_down_ticks | 92.33 | 71.67 | **82** |
| dive.live_ball_down_ticks_per_10min | 92.30 | 71.64 | **81.97** |
| dive.per_10min | 6.66 | 5.33 | **6.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 91.17 | 96.75 | **93.96** |
| excursion_mean_s | 0.88 | 0.83 | **0.86** |
| excursions_gt1s_per_10min | 2.00 | 1.33 | **1.67** |
| gathers | 4.67 | 3.67 | **4.17** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.94 | 2.35 | **2.15** |
| hands.hold_mean_s | 1.34 | 1.70 | **1.52** |
| hands.holds | 4.67 | 3.67 | **4.17** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.77 | **0.39** |
| line_dist_max_m | 6.75 | 6.16 | **6.45** |
| line_dist_mean_m | 4.51 | 4.56 | **4.53** |
| parries | 2 | 1.67 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.52 | 0.35 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 1.67 | **2** |
| rush_per_10min | 2.33 | 1.67 | **2.00** |
| saves | 6.67 | 5 | **5.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.06 | 20.68 | **20.87** |
| attacking.anchor_dist_m.forward | 25.78 | 23.73 | **24.76** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 18.23 | 19.70 | **18.97** |
| attacking.anchor_dist_shape_m.defender | 18.27 | 15.87 | **17.07** |
| attacking.anchor_dist_shape_m.forward | 20.41 | 18.96 | **19.68** |
| attacking.anchor_dist_shape_m.midfielder | 12.41 | 14.66 | **13.54** |
| attacking.bbox_area_m2 | 1881.3 | 1963.3 | **1922.3** |
| attacking.bbox_depth_m | 41.15 | 41.59 | **41.37** |
| attacking.bbox_width_m | 44.71 | 46.03 | **45.37** |
| attacking.length_m | 41.15 | 41.59 | **41.37** |
| attacking.nearest_mate_mean_m | 11.86 | 12.05 | **11.96** |
| attacking.nearest_mate_p10_m | 5.65 | 5.60 | **5.63** |
| attacking.pct_of_open_play | 49.60 | 50.40 | **50** |
| attacking.stretch_m | 19.12 | 19.52 | **19.32** |
| attacking.width_m | 44.71 | 46.03 | **45.37** |
| defending.anchor_dist_m.defender | 19.93 | 19.50 | **19.71** |
| defending.anchor_dist_m.forward | 28.41 | 26.40 | **27.41** |
| defending.anchor_dist_m.goalkeeper | 2.62 | 2.54 | **2.58** |
| defending.anchor_dist_m.midfielder | 18.40 | 19.28 | **18.84** |
| defending.anchor_dist_shape_m.defender | 18.84 | 16.63 | **17.73** |
| defending.anchor_dist_shape_m.forward | 21.79 | 20.67 | **21.23** |
| defending.anchor_dist_shape_m.midfielder | 12.34 | 13.41 | **12.88** |
| defending.bbox_area_m2 | 1456.6 | 1421.0 | **1438.8** |
| defending.bbox_depth_m | 37.22 | 35.92 | **36.57** |
| defending.bbox_width_m | 37.66 | 37.75 | **37.70** |
| defending.length_m | 37.22 | 35.92 | **36.57** |
| defending.line_x_std_m | 5.77 | 5.39 | **5.58** |
| defending.line_x_variance_m2 | 60.01 | 53.12 | **56.56** |
| defending.nearest_mate_mean_m | 10.23 | 10.09 | **10.16** |
| defending.nearest_mate_p10_m | 5.18 | 5.11 | **5.14** |
| defending.pct_of_open_play | 50.40 | 49.60 | **50** |
| defending.pct_outfield_behind_ball | 73.13 | 73.45 | **73.29** |
| defending.stretch_m | 16.56 | 16.26 | **16.41** |
| defending.swarm2_pct | 0.12 | 0.18 | **0.15** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.66 | 37.75 | **37.70** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 14.99 | 20.99 | **17.99** |
| counterpress_pct | 45.01 | 40.08 | **42.55** |
| forward_recovery_speed_mps_0_5s | 7.25 | 7.23 | **7.24** |
| forward_sprint_share_0_5s | 72.18 | 71.23 | **71.71** |
| forward_sprint_share_0_5s_7mps | 62.39 | 60.78 | **61.58** |
| forwards_staying_high_mean | 1.37 | 1.21 | **1.29** |
| in_shape_at_turnover_pct | 61.83 | 68.56 | **65.19** |
| mid_recovery_speed_mps_0_5s | 6.50 | 6.65 | **6.58** |
| mid_sprint_share_0_5s | 60.33 | 63.40 | **61.86** |
| mid_sprint_share_0_5s_7mps | 49.54 | 51.37 | **50.46** |
| outfield_stamina_end_permille | 898.9 | 895.4 | **897.2** |
| pct_outfield_behind_ball_at_3s | 75.44 | 76.27 | **75.86** |
| pct_outfield_behind_ball_at_6s | 83.62 | 83.17 | **83.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.02 | 14.65 | **10.33** |
| time_to_shape_s | 1.06 | 0.73 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.85 | 14.21 | **13.03** |
| time_to_shape_static_s | 0.86 | 0.54 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.80 | 16.14 | **14.97** |
| cluster_pct | 6.59 | 7.89 | **7.24** |
| depth_m | 39.29 | 40.70 | **40.00** |
| forward_options_mean | 0.71 | 0.74 | **0.72** |
| nearest_option_dist_m | 12.50 | 12.29 | **12.40** |
| open_options_mean | 3.67 | 3.63 | **3.65** |
| open_options_p10 | 0.33 | 0.33 | **0.33** |
| pass_target_open_pct | 76.08 | 69.73 | **72.91** |
| passes_completed_tracked | 113.7 | 111.7 | **112.7** |
| release_pass_completed_pct | 74.60 | 66.67 | **70.63** |
| releases_per_10min | 4.00 | 4.00 | **4.00** |
| run_abandon_per_10min | 0.33 | 0.67 | **0.50** |
| runs_in_behind_per_10min | 2.00 | 1.00 | **1.50** |
| ticks_with_le1_option_pct | 16.88 | 18.30 | **17.59** |
| width_m | 44.04 | 45.47 | **44.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.60 | 9.55 | **9.57** |
| accel_gt10_pct | 46.23 | 45.84 | **46.03** |
| accel_mean_mps2 | 9.59 | 9.53 | **9.56** |
| class_time_pct.0 | 6.01 | 6.07 | **6.04** |
| class_time_pct.1 | 2.95 | 2.90 | **2.93** |
| class_time_pct.2 | 70.70 | 71.14 | **70.92** |
| class_time_pct.3 | 20.34 | 19.88 | **20.11** |
| dspeed_max_mps_per_tick | 3.97 | 3.75 | **3.86** |
| heading_change_p95_deg_per_tick_gt3mps | 3.09 | 3.09 | **3.09** |
| heading_change_pct.0_10 | 99.73 | 99.75 | **99.74** |
| heading_change_pct.10_45 | 0.25 | 0.24 | **0.24** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.34 | 9.26 | **9.30** |
| lateral_accel_mean_mps2 | 7.10 | 7.06 | **7.08** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.68 | 105.8 | **99.72** |
| side_flips_by_class.0_share_pct | 25.60 | 28.63 | **27.11** |
| side_flips_by_class.1_per_player_min | 49.92 | 51.91 | **50.92** |
| side_flips_by_class.1_share_pct | 6.73 | 6.73 | **6.73** |
| side_flips_by_class.2_per_player_min | 15.68 | 15.50 | **15.59** |
| side_flips_by_class.2_share_pct | 50.57 | 49.27 | **49.92** |
| side_flips_by_class.3_per_player_min | 18.48 | 17.39 | **17.93** |
| side_flips_by_class.3_share_pct | 17.10 | 15.38 | **16.24** |
| side_flips_cause.desired_per_player_min | 6.34 | 7.00 | **6.67** |
| side_flips_cause.filter_per_player_min | 13.59 | 13.61 | **13.60** |
| side_flips_cause.limiter_per_player_min | 1.15 | 0.96 | **1.05** |
| side_flips_cause.sampler_per_player_min | 0.88 | 0.85 | **0.86** |
| side_flips_per_player_min | 21.96 | 22.42 | **22.19** |
| side_flips_schmitt_per_player_min | 34.44 | 33.80 | **34.12** |
| side_flips_speed_ge3_per_player_min | 24.77 | 25.47 | **25.12** |
| side_flips_speed_lt3_per_player_min | 11.10 | 10.42 | **10.76** |
| speed_oscillation_pct | 3.16 | 3.14 | **3.15** |
| turn_rate_mean_deg_per_s | 82.11 | 80.54 | **81.32** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.07 | 2.07 | **2.07** |
| any.stuck_mean_ticks | 30.34 | 30.34 | **30.34** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 10.36 | 10.36 | **10.36** |
| any.ticks_per_min | 29.53 | 29.53 | **29.53** |
| correction_vel_corrected_p50_mps | 0.80 | 0.92 | **0.86** |
| correction_vel_corrected_p99_mps | 11.45 | 10.62 | **11.04** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.25 | 13.29 | **13.77** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.07 | 2.07 | **2.07** |
| opponent.stuck_mean_ticks | 30.34 | 30.34 | **30.34** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 10.36 | 10.36 | **10.36** |
| opponent.ticks_per_min | 29.53 | 29.53 | **29.53** |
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
| depth.carrier_episode_mean_ticks | 10.96 | 10.96 | **10.96** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 931.8 | 931.8 | **931.8** |
| depth.max_cm | 2.15 | 2.15 | **2.15** |
| depth.mean_cm | 0.78 | 0.78 | **0.78** |
| depth.onset_closing_speed_mean_mps | 1.73 | 1.73 | **1.73** |
| depth.onset_closing_speed_shallow_mean_mps | 1.73 | 1.73 | **1.73** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.96 | 43.14 | **43.05** |
| dual_chaser_pct_of_loose | 12.23 | 12.36 | **12.30** |
| dual_chaser_ticks_per_min | 299.4 | 302.9 | **301.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.23 | **0.12** |
| engagers3_ticks_per_min | 0 | 1.33 | **0.67** |
| mark_steal_per_defender_min | 0.10 | 0.07 | **0.08** |
| max_simultaneous_chasers | 4.67 | 4.33 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 11.67 | **13.33** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 13.33 | 10.33 | **11.83** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 6 | 4.67 | **5.33** |
| jumps_outfield | 32.33 | 29.67 | **31** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.37 | 36.57 | 31-46 |
| width_m | 45.37 | 37.70 | 35-48 |
| stretch_m | 19.32 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 11.96 | 10.16 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.63 | 5.14 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `1c0863a3d97f59f8` | |
| 2 | `b3e4dac9db6b44d4` | |
| 3 | `4d4eb423b4d41139` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10, open_play_pct_of_ticks = 98.43, shots_total = 18, ticks_simulated = 36573.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 0.33 | **0.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.12 | 82.60 | **81.36** |
| possession_pct | 51.78 | 48.22 | **50** |
| shots | 8.67 | 9.33 | **9** |
| shots_on_target | 5.67 | 4.67 | **5.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 9.33 | **9** |
| goals_per_shot | 0 | 0.05 | **0.02** |
| mean_distance_m | 19.88 | 19.27 | **19.58** |
| outside_box_pct | 61.83 | 69.23 | **65.53** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.67 | 9.33 | **9** |
| sot_pct | 59.13 | 50.95 | **55.04** |
| xg | 0.56 | 0.64 | **0.60** |
| xg_per_10min | 0.56 | 0.64 | **0.60** |
| xg_per_shot | 0.06 | 0.07 | **0.06** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.3 | 127.3 | **122.8** |
| clearances_per_10min | 5.33 | 5 | **5.17** |
| completion.ground_pct | 91.23 | 89.04 | **90.14** |
| completion.lofted_pct | 35.06 | 28.43 | **31.75** |
| completion.switch_pct | 83.33 | 66.67 | **75** |
| completion.through_pct | 95.26 | 93.96 | **94.61** |
| completion_pct | 77.62 | 77.70 | **77.66** |
| forward_share_pct | 64.32 | 68.89 | **66.61** |
| ground_share_pct | 31.81 | 46.19 | **39.00** |
| intercepted_pct | 19.06 | 17.27 | **18.17** |
| lofted_share_pct | 27.09 | 21.19 | **24.14** |
| mean_length_m | 17.26 | 16.43 | **16.84** |
| restart_passes_per_10min | 7 | 4.67 | **5.83** |
| switch_share_pct | 1.82 | 0.88 | **1.35** |
| through_share_pct | 41.10 | 32.62 | **36.86** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15 | 19 | **17** |
| interceptions_per_10min | 22.67 | 22 | **22.33** |
| tackle_attempts_per_10min | 4 | 4 | **4** |
| tackle_success_pct | 69.05 | 63.89 | **66.47** |
| tackles_won_per_10min | 2.33 | 2.67 | **2.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.53 | **0.48** |
| closing_down_median_s | 0.05 | 0.18 | **0.12** |
| closing_down_unpressed_pct | 68.78 | 60.91 | **64.84** |
| pressure_share_pct | 20.51 | 17.27 | **18.89** |
| receptions_per_10min | 136.3 | 127 | **131.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 5 | 6.67 | **5.83** |
| shot_pct_of_high_turnovers | 25.40 | 35.19 | **30.29** |
| shots_within_10s_per_10min | 1.67 | 2.67 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.67 | 9.33 | **9.50** |
| controlled_player_episodes_per_10min | 48 | 51.33 | **49.67** |
| episodes_per_10min | 93.67 | 93.67 | **93.67** |
| initiated_per_10min | 48.33 | 45.33 | **46.83** |
| off_ball_episodes_per_10min | 74.67 | 74.67 | **74.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 68.06 | 76.67 | **72.36** |
| catches | 3.33 | 4 | **3.67** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 4.67 | 5 | **4.83** |
| dive.down_max_ticks | 50.67 | 50 | **50.33** |
| dive.down_mean_ticks | 37.33 | 34.66 | **36.00** |
| dive.duration_max_ticks | 79 | 75.33 | **77.17** |
| dive.duration_mean_ticks | 56.61 | 48.30 | **52.45** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 48.67 | 61.33 | **55** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.33 | 62.33 | **55.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 3.33 | **2.83** |
| dive.live_ball_down_ticks | 51.67 | 65.67 | **58.67** |
| dive.live_ball_down_ticks_per_10min | 51.67 | 65.67 | **58.67** |
| dive.per_10min | 4.67 | 5 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 110.4 | 93.28 | **101.8** |
| excursion_mean_s | 1.15 | 1.53 | **1.34** |
| excursions_gt1s_per_10min | 1.33 | 2 | **1.67** |
| gathers | 3.67 | 4.33 | **4** |
| goals_conceded | 0.33 | 0 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.53 | 1.86 | **1.70** |
| hands.hold_mean_s | 1.05 | 1.21 | **1.13** |
| hands.holds | 3.33 | 4.33 | **3.83** |
| line_dist_at_conceded_shot_mean_m | 1.13 | 0 | **0.56** |
| line_dist_max_m | 6.38 | 7.45 | **6.91** |
| line_dist_mean_m | 4.54 | 4.39 | **4.47** |
| parries | 1 | 1.67 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.52 | 0.73 | **0.63** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 3 | **2.83** |
| rush_per_10min | 2.67 | 3 | **2.83** |
| saves | 4.33 | 5.67 | **5** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.56 | 17.91 | **18.24** |
| attacking.anchor_dist_m.forward | 26.74 | 24.25 | **25.50** |
| attacking.anchor_dist_m.goalkeeper | 2.29 | 2.21 | **2.25** |
| attacking.anchor_dist_m.midfielder | 19.49 | 18.17 | **18.83** |
| attacking.anchor_dist_shape_m.defender | 14.75 | 14.76 | **14.75** |
| attacking.anchor_dist_shape_m.forward | 20.43 | 19.77 | **20.10** |
| attacking.anchor_dist_shape_m.midfielder | 12.85 | 13.40 | **13.13** |
| attacking.bbox_area_m2 | 1824.6 | 2188.0 | **2006.3** |
| attacking.bbox_depth_m | 40.81 | 44.85 | **42.83** |
| attacking.bbox_width_m | 43.79 | 47.35 | **45.57** |
| attacking.length_m | 40.81 | 44.85 | **42.83** |
| attacking.nearest_mate_mean_m | 11.50 | 12.99 | **12.25** |
| attacking.nearest_mate_p10_m | 5.46 | 6.27 | **5.87** |
| attacking.pct_of_open_play | 41.92 | 58.08 | **50** |
| attacking.stretch_m | 18.92 | 20.66 | **19.79** |
| attacking.width_m | 43.79 | 47.35 | **45.57** |
| defending.anchor_dist_m.defender | 17.98 | 20.31 | **19.15** |
| defending.anchor_dist_m.forward | 26.64 | 25.46 | **26.05** |
| defending.anchor_dist_m.goalkeeper | 2.55 | 2.57 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.33 | 19.26 | **18.30** |
| defending.anchor_dist_shape_m.defender | 16.13 | 16.87 | **16.50** |
| defending.anchor_dist_shape_m.forward | 21.58 | 19.46 | **20.52** |
| defending.anchor_dist_shape_m.midfielder | 12.67 | 12.95 | **12.81** |
| defending.bbox_area_m2 | 1434.7 | 1496.5 | **1465.6** |
| defending.bbox_depth_m | 38.15 | 37.19 | **37.67** |
| defending.bbox_width_m | 36.31 | 38.41 | **37.36** |
| defending.length_m | 38.15 | 37.19 | **37.67** |
| defending.line_x_std_m | 4.82 | 6.14 | **5.48** |
| defending.line_x_variance_m2 | 45.41 | 65.10 | **55.26** |
| defending.nearest_mate_mean_m | 10.40 | 10.18 | **10.29** |
| defending.nearest_mate_p10_m | 5.73 | 5.04 | **5.39** |
| defending.pct_of_open_play | 58.08 | 41.92 | **50** |
| defending.pct_outfield_behind_ball | 78.08 | 68.95 | **73.51** |
| defending.stretch_m | 16.40 | 16.77 | **16.59** |
| defending.swarm2_pct | 0.44 | 0.17 | **0.31** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.31 | 38.41 | **37.36** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 19 | 16 | **17.50** |
| counterpress_pct | 42.95 | 49.81 | **46.38** |
| forward_recovery_speed_mps_0_5s | 7.24 | 7.32 | **7.28** |
| forward_sprint_share_0_5s | 72.21 | 74.19 | **73.20** |
| forward_sprint_share_0_5s_7mps | 61.96 | 62.66 | **62.31** |
| forwards_staying_high_mean | 0.93 | 1.26 | **1.10** |
| in_shape_at_turnover_pct | 70.62 | 70.83 | **70.73** |
| mid_recovery_speed_mps_0_5s | 6.63 | 6.63 | **6.63** |
| mid_sprint_share_0_5s | 64.32 | 63.21 | **63.76** |
| mid_sprint_share_0_5s_7mps | 52.71 | 51.05 | **51.88** |
| outfield_stamina_end_permille | 899.7 | 896.0 | **897.8** |
| pct_outfield_behind_ball_at_3s | 72.41 | 74.86 | **73.63** |
| pct_outfield_behind_ball_at_6s | 88.32 | 82.73 | **85.52** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.15 | 17.04 | **13.59** |
| time_to_shape_s | 0.67 | 0.83 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.31 | 23.70 | **20.51** |
| time_to_shape_static_s | 0.74 | 0.97 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.62 | 12.68 | **13.15** |
| cluster_pct | 9.17 | 6.67 | **7.92** |
| depth_m | 40.20 | 39.22 | **39.71** |
| forward_options_mean | 0.62 | 0.66 | **0.64** |
| nearest_option_dist_m | 12.64 | 12.97 | **12.81** |
| open_options_mean | 3.42 | 3.43 | **3.42** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 71.79 | 80.79 | **76.29** |
| passes_completed_tracked | 88.67 | 96.67 | **92.67** |
| release_pass_completed_pct | 75 | 50 | **62.50** |
| releases_per_10min | 5.67 | 2.67 | **4.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1.33 | 2 | **1.67** |
| ticks_with_le1_option_pct | 18.36 | 23.52 | **20.94** |
| width_m | 43.89 | 45.20 | **44.54** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 8.58 | 8.36 | **8.47** |
| accel_gt10_pct | 41.14 | 40.18 | **40.66** |
| accel_mean_mps2 | 8.57 | 8.35 | **8.46** |
| class_time_pct.0 | 5.05 | 6.52 | **5.79** |
| class_time_pct.1 | 3.99 | 2.44 | **3.21** |
| class_time_pct.2 | 70.23 | 65.67 | **67.95** |
| class_time_pct.3 | 20.73 | 25.37 | **23.05** |
| dspeed_max_mps_per_tick | 4.60 | 3.75 | **4.18** |
| heading_change_p95_deg_per_tick_gt3mps | 3.10 | 3.08 | **3.09** |
| heading_change_pct.0_10 | 99.70 | 99.75 | **99.73** |
| heading_change_pct.10_45 | 0.29 | 0.24 | **0.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.30 | 7.65 | **7.98** |
| lateral_accel_mean_mps2 | 7.04 | 7.30 | **7.17** |
| reversals_per_player_min | 0.02 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.75 | 76.95 | **87.35** |
| side_flips_by_class.0_share_pct | 26.54 | 25.77 | **26.15** |
| side_flips_by_class.1_per_player_min | 33.51 | 49.59 | **41.55** |
| side_flips_by_class.1_share_pct | 6.32 | 6.64 | **6.48** |
| side_flips_by_class.2_per_player_min | 13.76 | 14.00 | **13.88** |
| side_flips_by_class.2_share_pct | 52.32 | 51.08 | **51.70** |
| side_flips_by_class.3_per_player_min | 14.51 | 14.77 | **14.64** |
| side_flips_by_class.3_share_pct | 14.81 | 16.52 | **15.67** |
| side_flips_cause.desired_per_player_min | 5.44 | 5.40 | **5.42** |
| side_flips_cause.filter_per_player_min | 11.58 | 11.16 | **11.37** |
| side_flips_cause.limiter_per_player_min | 0.95 | 1.02 | **0.99** |
| side_flips_cause.sampler_per_player_min | 0.74 | 0.85 | **0.79** |
| side_flips_per_player_min | 18.70 | 18.43 | **18.56** |
| side_flips_schmitt_per_player_min | 29.45 | 28.88 | **29.17** |
| side_flips_speed_ge3_per_player_min | 23.56 | 23.44 | **23.50** |
| side_flips_speed_lt3_per_player_min | 7.96 | 8.16 | **8.06** |
| speed_oscillation_pct | 3.10 | 3.24 | **3.17** |
| turn_rate_mean_deg_per_s | 82.43 | 80.93 | **81.68** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.13 | 2.13 | **2.13** |
| any.stuck_mean_ticks | 23.82 | 23.82 | **23.82** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 6.63 | 6.63 | **6.63** |
| any.ticks_per_min | 21.77 | 21.77 | **21.77** |
| correction_vel_corrected_p50_mps | 0.74 | 0.73 | **0.74** |
| correction_vel_corrected_p99_mps | 10.85 | 7.96 | **9.40** |
| correction_vel_corrected_pct | 0.05 | 0.04 | **0.04** |
| correction_vel_max_mps | 13.87 | 8.99 | **11.43** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.10 | 2.10 | **2.10** |
| opponent.stuck_mean_ticks | 23.82 | 23.82 | **23.82** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 6.63 | 6.63 | **6.63** |
| opponent.ticks_per_min | 21.73 | 21.73 | **21.73** |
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
| depth.carrier_episode_mean_ticks | 12.44 | 12.44 | **12.44** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 903.7 | 903.7 | **903.7** |
| depth.max_cm | 2.46 | 2.46 | **2.46** |
| depth.mean_cm | 0.74 | 0.74 | **0.74** |
| depth.onset_closing_speed_mean_mps | 2.65 | 2.65 | **2.65** |
| depth.onset_closing_speed_shallow_mean_mps | 2.65 | 2.65 | **2.65** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.93 | 38.69 | **38.81** |
| dual_chaser_pct_of_loose | 11.77 | 11.45 | **11.61** |
| dual_chaser_ticks_per_min | 294.3 | 285.4 | **289.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.10 | 0.14 | **0.12** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12 | 15 | **13.50** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 9.67 | 13.67 | **11.67** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 4.67 | 5 | **4.83** |
| jumps_outfield | 25.67 | 27 | **26.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.83 | 37.67 | 31-46 |
| width_m | 45.57 | 37.36 | 35-48 |
| stretch_m | 19.79 (outside) | 16.59 (outside) | 7-16 |
| nearest_mate_mean_m | 12.25 | 10.29 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.87 | 5.39 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3e49d5aa6122d6de` | |
| 2 | `aa49299633de8a2f` | |
| 3 | `8c1af61aa3d9f696` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.54, shots_total = 18, ticks_simulated = 36919.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.82 | 82.87 | **81.85** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 7.33 | 10.67 | **9** |
| shots_on_target | 4.33 | 8 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 10.67 | **9** |
| goals_per_shot | 0.02 | 0 | **0.01** |
| mean_distance_m | 19.28 | 18.28 | **18.78** |
| outside_box_pct | 58.33 | 61.03 | **59.68** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 10.66 | **9.00** |
| sot_pct | 54.76 | 75.42 | **65.09** |
| xg | 0.53 | 0.80 | **0.66** |
| xg_per_10min | 0.53 | 0.79 | **0.66** |
| xg_per_shot | 0.07 | 0.08 | **0.07** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.3 | 141.6 | **144.5** |
| clearances_per_10min | 5.00 | 3.00 | **4.00** |
| completion.ground_pct | 86.17 | 88.72 | **87.45** |
| completion.lofted_pct | 38.69 | 38.21 | **38.45** |
| completion.switch_pct | 83.33 | 12.50 | **47.92** |
| completion.through_pct | 92.97 | 96.40 | **94.69** |
| completion_pct | 77.94 | 78.64 | **78.29** |
| forward_share_pct | 65.38 | 66.53 | **65.95** |
| ground_share_pct | 43.92 | 43.46 | **43.69** |
| intercepted_pct | 15.31 | 14.56 | **14.94** |
| lofted_share_pct | 22.87 | 24.88 | **23.87** |
| mean_length_m | 16.55 | 16.75 | **16.65** |
| restart_passes_per_10min | 8.33 | 11.66 | **10.00** |
| switch_share_pct | 1.07 | 1.38 | **1.23** |
| through_share_pct | 33.22 | 31.66 | **32.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.99 | **17.66** |
| interceptions_per_10min | 20.66 | 21.99 | **21.33** |
| tackle_attempts_per_10min | 8.66 | 6.66 | **7.66** |
| tackle_success_pct | 74.75 | 69.26 | **72.00** |
| tackles_won_per_10min | 6.66 | 4.33 | **5.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.48 | **0.45** |
| closing_down_median_s | 0.08 | 0.11 | **0.10** |
| closing_down_unpressed_pct | 67.13 | 68.88 | **68.00** |
| pressure_share_pct | 17.88 | 17.70 | **17.79** |
| receptions_per_10min | 153.6 | 156.3 | **155.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 2.33 | 6.67 | **4.50** |
| shot_pct_of_high_turnovers | 33.33 | 36.67 | **35** |
| shots_within_10s_per_10min | 0.33 | 2.33 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.33 | 12.33 | **10.33** |
| controlled_player_episodes_per_10min | 48.32 | 54.32 | **51.32** |
| episodes_per_10min | 105.3 | 105.3 | **105.3** |
| initiated_per_10min | 53.32 | 51.98 | **52.65** |
| off_ball_episodes_per_10min | 84.64 | 84.64 | **84.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 63.49 | 76.19 | **69.84** |
| catches | 5.33 | 2.33 | **3.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 5.67 | **6.17** |
| dive.down_max_ticks | 44.33 | 43.33 | **43.83** |
| dive.down_mean_ticks | 30.40 | 30.62 | **30.51** |
| dive.duration_max_ticks | 63.33 | 62.33 | **62.83** |
| dive.duration_mean_ticks | 42.15 | 41.38 | **41.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 3.03 | **1.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 70.31 | 48.66 | **59.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 72.64 | 50.33 | **61.48** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.33 | 8.67 | **12.00** |
| dive.live_ball_down_ticks | 92.33 | 59 | **75.67** |
| dive.live_ball_down_ticks_per_10min | 92.30 | 58.99 | **75.65** |
| dive.per_10min | 6.66 | 5.67 | **6.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.92 | 79.86 | **79.89** |
| excursion_mean_s | 1.73 | 0.97 | **1.35** |
| excursions_gt1s_per_10min | 1.00 | 2 | **1.50** |
| gathers | 5.33 | 2.67 | **4** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 1.84 | **2.00** |
| hands.hold_mean_s | 1.43 | 1.61 | **1.52** |
| hands.holds | 5.33 | 2.67 | **4** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.61 | **0.30** |
| line_dist_max_m | 6.82 | 6.24 | **6.53** |
| line_dist_mean_m | 4.41 | 4.56 | **4.49** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.29 | 0.60 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 2.67 | **1.83** |
| rush_per_10min | 1.00 | 2.67 | **1.83** |
| saves | 8.33 | 4 | **6.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.70 | 22.93 | **21.32** |
| attacking.anchor_dist_m.forward | 25.13 | 22.17 | **23.65** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.21 | 18.56 | **17.89** |
| attacking.anchor_dist_shape_m.defender | 17.46 | 17.35 | **17.40** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.61 | **18.46** |
| attacking.anchor_dist_shape_m.midfielder | 10.60 | 12.77 | **11.69** |
| attacking.bbox_area_m2 | 1881.8 | 2005.6 | **1943.7** |
| attacking.bbox_depth_m | 41.29 | 42.19 | **41.74** |
| attacking.bbox_width_m | 44.50 | 46.50 | **45.50** |
| attacking.length_m | 41.29 | 42.19 | **41.74** |
| attacking.nearest_mate_mean_m | 11.83 | 12.18 | **12.00** |
| attacking.nearest_mate_p10_m | 5.45 | 5.70 | **5.57** |
| attacking.pct_of_open_play | 48.71 | 51.29 | **50** |
| attacking.stretch_m | 19.08 | 19.84 | **19.46** |
| attacking.width_m | 44.50 | 46.50 | **45.50** |
| defending.anchor_dist_m.defender | 19.23 | 22.47 | **20.85** |
| defending.anchor_dist_m.forward | 27.90 | 25.05 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.54 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.22 | 18.35 | **17.78** |
| defending.anchor_dist_shape_m.defender | 18.78 | 18.44 | **18.61** |
| defending.anchor_dist_shape_m.forward | 20.33 | 20.24 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 10.59 | 12.15 | **11.37** |
| defending.bbox_area_m2 | 1453.5 | 1477.9 | **1465.7** |
| defending.bbox_depth_m | 37.10 | 37.04 | **37.07** |
| defending.bbox_width_m | 37.63 | 38.04 | **37.83** |
| defending.length_m | 37.10 | 37.04 | **37.07** |
| defending.line_x_std_m | 5.80 | 5.73 | **5.77** |
| defending.line_x_variance_m2 | 60.09 | 59.58 | **59.83** |
| defending.nearest_mate_mean_m | 10.22 | 10.34 | **10.28** |
| defending.nearest_mate_p10_m | 5.09 | 5.28 | **5.18** |
| defending.pct_of_open_play | 51.29 | 48.71 | **50** |
| defending.pct_outfield_behind_ball | 69.62 | 74.16 | **71.89** |
| defending.stretch_m | 16.58 | 16.53 | **16.56** |
| defending.swarm2_pct | 0.14 | 0.18 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.63 | 38.04 | **37.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 14.33 | 16.33 | **15.33** |
| counterpress_pct | 41.39 | 50.88 | **46.13** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.17 | **7.23** |
| forward_sprint_share_0_5s | 71.92 | 71.18 | **71.55** |
| forward_sprint_share_0_5s_7mps | 62.80 | 59.41 | **61.10** |
| forwards_staying_high_mean | 1.54 | 1.17 | **1.36** |
| in_shape_at_turnover_pct | 67.22 | 78.36 | **72.79** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.35 | **6.49** |
| mid_sprint_share_0_5s | 64.11 | 57.42 | **60.76** |
| mid_sprint_share_0_5s_7mps | 52.04 | 46.36 | **49.20** |
| outfield_stamina_end_permille | 892.1 | 896.7 | **894.4** |
| pct_outfield_behind_ball_at_3s | 70.94 | 80.36 | **75.65** |
| pct_outfield_behind_ball_at_6s | 79.47 | 83.97 | **81.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.79 | 6.67 | **13.73** |
| time_to_shape_s | 1.04 | 0.55 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.25 | 15.09 | **20.17** |
| time_to_shape_static_s | 0.67 | 0.24 | **0.45** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.14 | 15.05 | **14.10** |
| cluster_pct | 9.26 | 8.31 | **8.79** |
| depth_m | 40.43 | 40.05 | **40.24** |
| forward_options_mean | 0.69 | 0.58 | **0.64** |
| nearest_option_dist_m | 12.40 | 12.79 | **12.60** |
| open_options_mean | 3.62 | 3.32 | **3.47** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 79.11 | 76.81 | **77.96** |
| passes_completed_tracked | 112.3 | 109.3 | **110.8** |
| release_pass_completed_pct | 61.11 | 72.22 | **66.67** |
| releases_per_10min | 2.67 | 4.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 1.67 | **1.83** |
| ticks_with_le1_option_pct | 18.44 | 21.08 | **19.76** |
| width_m | 44.22 | 46.16 | **45.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.62 | **9.65** |
| accel_gt10_pct | 46.50 | 46.24 | **46.37** |
| accel_mean_mps2 | 9.68 | 9.60 | **9.64** |
| class_time_pct.0 | 6.09 | 6.22 | **6.16** |
| class_time_pct.1 | 2.87 | 2.72 | **2.79** |
| class_time_pct.2 | 72.06 | 71.62 | **71.84** |
| class_time_pct.3 | 18.98 | 19.44 | **19.21** |
| dspeed_max_mps_per_tick | 4.36 | 3.76 | **4.06** |
| heading_change_p95_deg_per_tick_gt3mps | 3.07 | 3.10 | **3.08** |
| heading_change_pct.0_10 | 99.74 | 99.74 | **99.74** |
| heading_change_pct.10_45 | 0.25 | 0.25 | **0.25** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.51 | 9.23 | **9.37** |
| lateral_accel_mean_mps2 | 7.04 | 7.06 | **7.05** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.72 | 96.21 | **95.46** |
| side_flips_by_class.0_share_pct | 25.82 | 26.67 | **26.25** |
| side_flips_by_class.1_per_player_min | 52.17 | 53.49 | **52.83** |
| side_flips_by_class.1_share_pct | 6.73 | 6.49 | **6.61** |
| side_flips_by_class.2_per_player_min | 15.79 | 15.96 | **15.88** |
| side_flips_by_class.2_share_pct | 51.10 | 50.89 | **50.99** |
| side_flips_by_class.3_per_player_min | 19.23 | 18.44 | **18.84** |
| side_flips_by_class.3_share_pct | 16.35 | 15.95 | **16.15** |
| side_flips_cause.desired_per_player_min | 6.69 | 6.63 | **6.66** |
| side_flips_cause.filter_per_player_min | 13.65 | 14.00 | **13.83** |
| side_flips_cause.limiter_per_player_min | 1.07 | 0.97 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.87 | **0.87** |
| side_flips_per_player_min | 22.28 | 22.47 | **22.37** |
| side_flips_schmitt_per_player_min | 34.40 | 34.02 | **34.21** |
| side_flips_speed_ge3_per_player_min | 25.27 | 25.49 | **25.38** |
| side_flips_speed_lt3_per_player_min | 10.52 | 10.78 | **10.65** |
| speed_oscillation_pct | 3.20 | 3.14 | **3.17** |
| turn_rate_mean_deg_per_s | 80.85 | 80.86 | **80.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| any.ticks_per_min | 28.89 | 28.89 | **28.89** |
| correction_vel_corrected_p50_mps | 1.01 | 1.13 | **1.07** |
| correction_vel_corrected_p99_mps | 8.94 | 12.59 | **10.76** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.63 | 13.81 | **12.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.37 | 2.37 | **2.37** |
| opponent.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| opponent.ticks_per_min | 28.89 | 28.89 | **28.89** |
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
| depth.carrier_episode_mean_ticks | 12.17 | 12.17 | **12.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1081.0 | 1081.0 | **1081.0** |
| depth.max_cm | 2.70 | 2.70 | **2.70** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.66 | 43.86 | **43.76** |
| dual_chaser_pct_of_loose | 13.64 | 11.53 | **12.59** |
| dual_chaser_ticks_per_min | 342.5 | 289.7 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.33 | 16.67 | **16.50** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 15 | 15 | **15** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 6.33 | 5 | **5.67** |
| jumps_outfield | 32.33 | 36 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.74 | 37.07 | 31-46 |
| width_m | 45.50 | 37.83 | 35-48 |
| stretch_m | 19.46 (outside) | 16.56 (outside) | 7-16 |
| nearest_mate_mean_m | 12.00 | 10.28 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.57 | 5.18 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3e49d5aa6122d6de` | |
| 2 | `aa49299633de8a2f` | |
| 3 | `8c1af61aa3d9f696` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.54, shots_total = 18, ticks_simulated = 36919.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.82 | 82.87 | **81.85** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 7.33 | 10.67 | **9** |
| shots_on_target | 4.33 | 8 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 10.67 | **9** |
| goals_per_shot | 0.02 | 0 | **0.01** |
| mean_distance_m | 19.28 | 18.28 | **18.78** |
| outside_box_pct | 58.33 | 61.03 | **59.68** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 10.66 | **9.00** |
| sot_pct | 54.76 | 75.42 | **65.09** |
| xg | 0.53 | 0.80 | **0.66** |
| xg_per_10min | 0.53 | 0.79 | **0.66** |
| xg_per_shot | 0.07 | 0.08 | **0.07** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.3 | 141.6 | **144.5** |
| clearances_per_10min | 5.00 | 3.00 | **4.00** |
| completion.ground_pct | 86.17 | 88.72 | **87.45** |
| completion.lofted_pct | 38.69 | 38.21 | **38.45** |
| completion.switch_pct | 83.33 | 12.50 | **47.92** |
| completion.through_pct | 92.97 | 96.40 | **94.69** |
| completion_pct | 77.94 | 78.64 | **78.29** |
| forward_share_pct | 65.38 | 66.53 | **65.95** |
| ground_share_pct | 43.92 | 43.46 | **43.69** |
| intercepted_pct | 15.31 | 14.56 | **14.94** |
| lofted_share_pct | 22.87 | 24.88 | **23.87** |
| mean_length_m | 16.55 | 16.75 | **16.65** |
| restart_passes_per_10min | 8.33 | 11.66 | **10.00** |
| switch_share_pct | 1.07 | 1.38 | **1.23** |
| through_share_pct | 33.22 | 31.66 | **32.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.99 | **17.66** |
| interceptions_per_10min | 20.66 | 21.99 | **21.33** |
| tackle_attempts_per_10min | 8.66 | 6.66 | **7.66** |
| tackle_success_pct | 74.75 | 69.26 | **72.00** |
| tackles_won_per_10min | 6.66 | 4.33 | **5.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.48 | **0.45** |
| closing_down_median_s | 0.08 | 0.11 | **0.10** |
| closing_down_unpressed_pct | 67.13 | 68.88 | **68.00** |
| pressure_share_pct | 17.88 | 17.70 | **17.79** |
| receptions_per_10min | 153.6 | 156.3 | **155.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 2.33 | 6.67 | **4.50** |
| shot_pct_of_high_turnovers | 33.33 | 36.67 | **35** |
| shots_within_10s_per_10min | 0.33 | 2.33 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.33 | 12.33 | **10.33** |
| controlled_player_episodes_per_10min | 48.32 | 54.32 | **51.32** |
| episodes_per_10min | 105.3 | 105.3 | **105.3** |
| initiated_per_10min | 53.32 | 51.98 | **52.65** |
| off_ball_episodes_per_10min | 84.64 | 84.64 | **84.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 63.49 | 76.19 | **69.84** |
| catches | 5.33 | 2.33 | **3.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 5.67 | **6.17** |
| dive.down_max_ticks | 44.33 | 43.33 | **43.83** |
| dive.down_mean_ticks | 30.40 | 30.62 | **30.51** |
| dive.duration_max_ticks | 63.33 | 62.33 | **62.83** |
| dive.duration_mean_ticks | 42.15 | 41.38 | **41.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 3.03 | **1.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 70.31 | 48.66 | **59.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 72.64 | 50.33 | **61.48** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.33 | 8.67 | **12.00** |
| dive.live_ball_down_ticks | 92.33 | 59 | **75.67** |
| dive.live_ball_down_ticks_per_10min | 92.30 | 58.99 | **75.65** |
| dive.per_10min | 6.66 | 5.67 | **6.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.92 | 79.86 | **79.89** |
| excursion_mean_s | 1.73 | 0.97 | **1.35** |
| excursions_gt1s_per_10min | 1.00 | 2 | **1.50** |
| gathers | 5.33 | 2.67 | **4** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 1.84 | **2.00** |
| hands.hold_mean_s | 1.43 | 1.61 | **1.52** |
| hands.holds | 5.33 | 2.67 | **4** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.61 | **0.30** |
| line_dist_max_m | 6.82 | 6.24 | **6.53** |
| line_dist_mean_m | 4.41 | 4.56 | **4.49** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.29 | 0.60 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 2.67 | **1.83** |
| rush_per_10min | 1.00 | 2.67 | **1.83** |
| saves | 8.33 | 4 | **6.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.70 | 22.93 | **21.32** |
| attacking.anchor_dist_m.forward | 25.13 | 22.17 | **23.65** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.21 | 18.56 | **17.89** |
| attacking.anchor_dist_shape_m.defender | 17.46 | 17.35 | **17.40** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.61 | **18.46** |
| attacking.anchor_dist_shape_m.midfielder | 10.60 | 12.77 | **11.69** |
| attacking.bbox_area_m2 | 1881.8 | 2005.6 | **1943.7** |
| attacking.bbox_depth_m | 41.29 | 42.19 | **41.74** |
| attacking.bbox_width_m | 44.50 | 46.50 | **45.50** |
| attacking.length_m | 41.29 | 42.19 | **41.74** |
| attacking.nearest_mate_mean_m | 11.83 | 12.18 | **12.00** |
| attacking.nearest_mate_p10_m | 5.45 | 5.70 | **5.57** |
| attacking.pct_of_open_play | 48.71 | 51.29 | **50** |
| attacking.stretch_m | 19.08 | 19.84 | **19.46** |
| attacking.width_m | 44.50 | 46.50 | **45.50** |
| defending.anchor_dist_m.defender | 19.23 | 22.47 | **20.85** |
| defending.anchor_dist_m.forward | 27.90 | 25.05 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.54 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.22 | 18.35 | **17.78** |
| defending.anchor_dist_shape_m.defender | 18.78 | 18.44 | **18.61** |
| defending.anchor_dist_shape_m.forward | 20.33 | 20.24 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 10.59 | 12.15 | **11.37** |
| defending.bbox_area_m2 | 1453.5 | 1477.9 | **1465.7** |
| defending.bbox_depth_m | 37.10 | 37.04 | **37.07** |
| defending.bbox_width_m | 37.63 | 38.04 | **37.83** |
| defending.length_m | 37.10 | 37.04 | **37.07** |
| defending.line_x_std_m | 5.80 | 5.73 | **5.77** |
| defending.line_x_variance_m2 | 60.09 | 59.58 | **59.83** |
| defending.nearest_mate_mean_m | 10.22 | 10.34 | **10.28** |
| defending.nearest_mate_p10_m | 5.09 | 5.28 | **5.18** |
| defending.pct_of_open_play | 51.29 | 48.71 | **50** |
| defending.pct_outfield_behind_ball | 69.62 | 74.16 | **71.89** |
| defending.stretch_m | 16.58 | 16.53 | **16.56** |
| defending.swarm2_pct | 0.14 | 0.18 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.63 | 38.04 | **37.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 14.33 | 16.33 | **15.33** |
| counterpress_pct | 41.39 | 50.88 | **46.13** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.17 | **7.23** |
| forward_sprint_share_0_5s | 71.92 | 71.18 | **71.55** |
| forward_sprint_share_0_5s_7mps | 62.80 | 59.41 | **61.10** |
| forwards_staying_high_mean | 1.54 | 1.17 | **1.36** |
| in_shape_at_turnover_pct | 67.22 | 78.36 | **72.79** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.35 | **6.49** |
| mid_sprint_share_0_5s | 64.11 | 57.42 | **60.76** |
| mid_sprint_share_0_5s_7mps | 52.04 | 46.36 | **49.20** |
| outfield_stamina_end_permille | 892.1 | 896.7 | **894.4** |
| pct_outfield_behind_ball_at_3s | 70.94 | 80.36 | **75.65** |
| pct_outfield_behind_ball_at_6s | 79.47 | 83.97 | **81.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.79 | 6.67 | **13.73** |
| time_to_shape_s | 1.04 | 0.55 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.25 | 15.09 | **20.17** |
| time_to_shape_static_s | 0.67 | 0.24 | **0.45** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.14 | 15.05 | **14.10** |
| cluster_pct | 9.26 | 8.31 | **8.79** |
| depth_m | 40.43 | 40.05 | **40.24** |
| forward_options_mean | 0.69 | 0.58 | **0.64** |
| nearest_option_dist_m | 12.40 | 12.79 | **12.60** |
| open_options_mean | 3.62 | 3.32 | **3.47** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 79.11 | 76.81 | **77.96** |
| passes_completed_tracked | 112.3 | 109.3 | **110.8** |
| release_pass_completed_pct | 61.11 | 72.22 | **66.67** |
| releases_per_10min | 2.67 | 4.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 1.67 | **1.83** |
| ticks_with_le1_option_pct | 18.44 | 21.08 | **19.76** |
| width_m | 44.22 | 46.16 | **45.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.62 | **9.65** |
| accel_gt10_pct | 46.50 | 46.24 | **46.37** |
| accel_mean_mps2 | 9.68 | 9.60 | **9.64** |
| class_time_pct.0 | 6.09 | 6.22 | **6.16** |
| class_time_pct.1 | 2.87 | 2.72 | **2.79** |
| class_time_pct.2 | 72.06 | 71.62 | **71.84** |
| class_time_pct.3 | 18.98 | 19.44 | **19.21** |
| dspeed_max_mps_per_tick | 4.36 | 3.76 | **4.06** |
| heading_change_p95_deg_per_tick_gt3mps | 3.07 | 3.10 | **3.08** |
| heading_change_pct.0_10 | 99.74 | 99.74 | **99.74** |
| heading_change_pct.10_45 | 0.25 | 0.25 | **0.25** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.51 | 9.23 | **9.37** |
| lateral_accel_mean_mps2 | 7.04 | 7.06 | **7.05** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.72 | 96.21 | **95.46** |
| side_flips_by_class.0_share_pct | 25.82 | 26.67 | **26.25** |
| side_flips_by_class.1_per_player_min | 52.17 | 53.49 | **52.83** |
| side_flips_by_class.1_share_pct | 6.73 | 6.49 | **6.61** |
| side_flips_by_class.2_per_player_min | 15.79 | 15.96 | **15.88** |
| side_flips_by_class.2_share_pct | 51.10 | 50.89 | **50.99** |
| side_flips_by_class.3_per_player_min | 19.23 | 18.44 | **18.84** |
| side_flips_by_class.3_share_pct | 16.35 | 15.95 | **16.15** |
| side_flips_cause.desired_per_player_min | 6.69 | 6.63 | **6.66** |
| side_flips_cause.filter_per_player_min | 13.65 | 14.00 | **13.83** |
| side_flips_cause.limiter_per_player_min | 1.07 | 0.97 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.87 | **0.87** |
| side_flips_per_player_min | 22.28 | 22.47 | **22.37** |
| side_flips_schmitt_per_player_min | 34.40 | 34.02 | **34.21** |
| side_flips_speed_ge3_per_player_min | 25.27 | 25.49 | **25.38** |
| side_flips_speed_lt3_per_player_min | 10.52 | 10.78 | **10.65** |
| speed_oscillation_pct | 3.20 | 3.14 | **3.17** |
| turn_rate_mean_deg_per_s | 80.85 | 80.86 | **80.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| any.ticks_per_min | 28.89 | 28.89 | **28.89** |
| correction_vel_corrected_p50_mps | 1.01 | 1.13 | **1.07** |
| correction_vel_corrected_p99_mps | 8.94 | 12.59 | **10.76** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.63 | 13.81 | **12.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.37 | 2.37 | **2.37** |
| opponent.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| opponent.ticks_per_min | 28.89 | 28.89 | **28.89** |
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
| depth.carrier_episode_mean_ticks | 12.17 | 12.17 | **12.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1081.0 | 1081.0 | **1081.0** |
| depth.max_cm | 2.70 | 2.70 | **2.70** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.66 | 43.86 | **43.76** |
| dual_chaser_pct_of_loose | 13.64 | 11.53 | **12.59** |
| dual_chaser_ticks_per_min | 342.5 | 289.7 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.33 | 16.67 | **16.50** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 15 | 15 | **15** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 6.33 | 5 | **5.67** |
| jumps_outfield | 32.33 | 36 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.74 | 37.07 | 31-46 |
| width_m | 45.50 | 37.83 | 35-48 |
| stretch_m | 19.46 (outside) | 16.56 (outside) | 7-16 |
| nearest_mate_mean_m | 12.00 | 10.28 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.57 | 5.18 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4380ab3349c780f6` | |
| 2 | `95a12face584e083` | |
| 3 | `fc2aa5ded50242fa` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.69, shots_total = 37.33, ticks_simulated = 37622.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0 | **0.33** |
| goals | 0.67 | 1.67 | **1.17** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 81.01 | 90.94 | **85.97** |
| possession_pct | 31.93 | 68.07 | **50.00** |
| shots | 6.67 | 30.67 | **18.67** |
| shots_on_target | 5.33 | 24.67 | **15** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 30.67 | **18.67** |
| goals_per_shot | 0.13 | 0.05 | **0.09** |
| mean_distance_m | 17.46 | 16.91 | **17.19** |
| outside_box_pct | 62.14 | 41.20 | **51.67** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 30.67 | **18.67** |
| sot_pct | 77.74 | 81.35 | **79.54** |
| xg | 0.59 | 2.76 | **1.67** |
| xg_per_10min | 0.59 | 2.76 | **1.67** |
| xg_per_shot | 0.09 | 0.09 | **0.09** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151.3 | 95 | **123.2** |
| clearances_per_10min | 6.67 | 0 | **3.33** |
| completion.ground_pct | 88.75 | 89.61 | **89.18** |
| completion.lofted_pct | 31.88 | NaN | **31.88** |
| completion.switch_pct | 50 | NaN | **50** |
| completion.through_pct | 94.91 | NaN | **94.91** |
| completion_pct | 78.57 | 89.61 | **84.09** |
| forward_share_pct | 66.69 | 72.54 | **69.61** |
| ground_share_pct | 47.54 | 100 | **73.77** |
| intercepted_pct | 15.47 | 8.66 | **12.06** |
| lofted_share_pct | 21.26 | 0 | **10.63** |
| mean_length_m | 16.87 | 11.98 | **14.43** |
| restart_passes_per_10min | 9 | 14 | **11.50** |
| switch_share_pct | 0.42 | 0 | **0.21** |
| through_share_pct | 31.20 | 0 | **15.60** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7 | 19.33 | **13.17** |
| interceptions_per_10min | 8.33 | 23.67 | **16** |
| tackle_attempts_per_10min | 11.67 | 2.33 | **7** |
| tackle_success_pct | 75.37 | 58.33 | **66.85** |
| tackles_won_per_10min | 8.67 | 1 | **4.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.71 | 0.29 | **0.50** |
| closing_down_median_s | 0.37 | 0.01 | **0.19** |
| closing_down_unpressed_pct | 49.30 | 75.20 | **62.25** |
| pressure_share_pct | 23.50 | 15.55 | **19.53** |
| receptions_per_10min | 128.3 | 159 | **143.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 22.22 | 0 | **11.11** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 6 | 5.67 | **5.83** |
| shot_pct_of_high_turnovers | 62.22 | 95.24 | **78.73** |
| shots_within_10s_per_10min | 4 | 5.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.67 | 0 | **0.33** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0 | **0.33** |
| fouls_per_yellow | 1 | NaN | **1** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 6.33 | 15.33 | **10.83** |
| controlled_player_episodes_per_10min | 45.67 | 46.67 | **46.17** |
| episodes_per_10min | 101.7 | 101.7 | **101.7** |
| initiated_per_10min | 52.67 | 49 | **50.83** |
| off_ball_episodes_per_10min | 80 | 80 | **80** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 11.17 | 77.78 | **44.47** |
| catches | 2.67 | 3 | **2.83** |
| claims_non_save | 1.67 | 0.33 | **1** |
| dive.count | 24 | 3.33 | **13.67** |
| dive.down_max_ticks | 44.67 | 46 | **45.33** |
| dive.down_mean_ticks | 21.05 | 33.64 | **27.35** |
| dive.duration_max_ticks | 67.67 | 68.67 | **68.17** |
| dive.duration_mean_ticks | 29.54 | 44.53 | **37.03** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 3.67 | 16.67 | **10.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 317.7 | 43.67 | **180.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 334.7 | 44.33 | **189.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 138 | 6.33 | **72.17** |
| dive.live_ball_down_ticks | 472.7 | 50.67 | **261.7** |
| dive.live_ball_down_ticks_per_10min | 472.7 | 50.67 | **261.7** |
| dive.per_10min | 24 | 3.33 | **13.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.08 | 86.73 | **70.91** |
| excursion_mean_s | 1.28 | 0.16 | **0.72** |
| excursions_gt1s_per_10min | 7 | 0 | **3.50** |
| gathers | 4.33 | 3.33 | **3.83** |
| goals_conceded | 1.67 | 0.67 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 1.48 | **1.69** |
| hands.hold_mean_s | 1.39 | 1.01 | **1.20** |
| hands.holds | 3.33 | 3.33 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 3.15 | 1.56 | **2.36** |
| line_dist_max_m | 7.59 | 5.57 | **6.58** |
| line_dist_mean_m | 4.34 | 4.57 | **4.46** |
| parries | 19.67 | 1.33 | **10.50** |
| parry_central_rest_pct | 1.67 | 0 | **0.83** |
| pct_outside_6yd | 2.00 | 0.03 | **1.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 9 | 0.33 | **4.67** |
| rush_per_10min | 9 | 0.33 | **4.67** |
| saves | 22.33 | 4.33 | **13.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.68 | 22.93 | **21.81** |
| attacking.anchor_dist_m.forward | 25.64 | 24.51 | **25.08** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.20 | **2.22** |
| attacking.anchor_dist_m.midfielder | 18.68 | 18.81 | **18.75** |
| attacking.anchor_dist_shape_m.defender | 18.93 | 15.75 | **17.34** |
| attacking.anchor_dist_shape_m.forward | 17.77 | 20.33 | **19.05** |
| attacking.anchor_dist_shape_m.midfielder | 11.08 | 11.54 | **11.31** |
| attacking.bbox_area_m2 | 1824.5 | 1991.8 | **1908.1** |
| attacking.bbox_depth_m | 41.20 | 42.50 | **41.85** |
| attacking.bbox_width_m | 43.05 | 46.05 | **44.55** |
| attacking.length_m | 41.20 | 42.50 | **41.85** |
| attacking.nearest_mate_mean_m | 11.59 | 11.83 | **11.71** |
| attacking.nearest_mate_p10_m | 5.14 | 5.44 | **5.29** |
| attacking.pct_of_open_play | 53.14 | 46.86 | **50** |
| attacking.stretch_m | 18.67 | 19.72 | **19.19** |
| attacking.width_m | 43.05 | 46.05 | **44.55** |
| defending.anchor_dist_m.defender | 20.54 | 21.40 | **20.97** |
| defending.anchor_dist_m.forward | 29.21 | 27.01 | **28.11** |
| defending.anchor_dist_m.goalkeeper | 2.65 | 2.48 | **2.56** |
| defending.anchor_dist_m.midfielder | 19.52 | 18.12 | **18.82** |
| defending.anchor_dist_shape_m.defender | 19.86 | 15.93 | **17.90** |
| defending.anchor_dist_shape_m.forward | 20.24 | 21.24 | **20.74** |
| defending.anchor_dist_shape_m.midfielder | 11.46 | 10.79 | **11.12** |
| defending.bbox_area_m2 | 1447.4 | 1566.4 | **1506.9** |
| defending.bbox_depth_m | 37.39 | 38.41 | **37.90** |
| defending.bbox_width_m | 37.21 | 38.69 | **37.95** |
| defending.length_m | 37.39 | 38.41 | **37.90** |
| defending.line_x_std_m | 5.98 | 5.84 | **5.91** |
| defending.line_x_variance_m2 | 61.58 | 63.87 | **62.73** |
| defending.nearest_mate_mean_m | 9.91 | 10.70 | **10.30** |
| defending.nearest_mate_p10_m | 4.42 | 5.55 | **4.98** |
| defending.pct_of_open_play | 46.86 | 53.14 | **50** |
| defending.pct_outfield_behind_ball | 64.55 | 78.94 | **71.75** |
| defending.stretch_m | 16.28 | 17.26 | **16.77** |
| defending.swarm2_pct | 0.40 | 0.17 | **0.29** |
| defending.swarm3_pct | 0.04 | 0 | **0.02** |
| defending.width_m | 37.21 | 38.69 | **37.95** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 13.33 | 28 | **20.67** |
| counterpress_pct | 39.25 | 37.65 | **38.45** |
| forward_recovery_speed_mps_0_5s | 7.34 | 7.47 | **7.41** |
| forward_sprint_share_0_5s | 73.29 | 75.76 | **74.52** |
| forward_sprint_share_0_5s_7mps | 62.38 | 66.64 | **64.51** |
| forwards_staying_high_mean | 1.79 | 1.09 | **1.44** |
| in_shape_at_turnover_pct | 47.46 | 67.55 | **57.50** |
| mid_recovery_speed_mps_0_5s | 6.39 | 6.86 | **6.63** |
| mid_sprint_share_0_5s | 59.54 | 66.07 | **62.81** |
| mid_sprint_share_0_5s_7mps | 48.13 | 55.15 | **51.64** |
| outfield_stamina_end_permille | 899.2 | 905.9 | **902.5** |
| pct_outfield_behind_ball_at_3s | 64.74 | 74.22 | **69.48** |
| pct_outfield_behind_ball_at_6s | 73.89 | 86.04 | **79.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.05 | 5.70 | **7.38** |
| time_to_shape_s | 1.68 | 0.95 | **1.32** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 40.35 | 8.48 | **24.41** |
| time_to_shape_static_s | 0.68 | 0.78 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 12.54 | 27.96 | **20.25** |
| cluster_pct | 8.65 | 7.30 | **7.97** |
| depth_m | 40.98 | 42.73 | **41.86** |
| forward_options_mean | 0.94 | 0.50 | **0.72** |
| nearest_option_dist_m | 12.21 | 12.81 | **12.51** |
| open_options_mean | 3.96 | 3.01 | **3.49** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 83.39 | 77.10 | **80.25** |
| passes_completed_tracked | 117.3 | 81.67 | **99.50** |
| release_pass_completed_pct | 62.22 | 100 | **81.11** |
| releases_per_10min | 3 | 0.67 | **1.83** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 2.67 | 7 | **4.83** |
| ticks_with_le1_option_pct | 16.84 | 23.89 | **20.37** |
| width_m | 43.58 | 46.91 | **45.25** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.51 | 9.47 | **9.49** |
| accel_gt10_pct | 45.27 | 45.37 | **45.32** |
| accel_mean_mps2 | 9.50 | 9.45 | **9.48** |
| class_time_pct.0 | 5.42 | 6.01 | **5.72** |
| class_time_pct.1 | 3.74 | 2.82 | **3.28** |
| class_time_pct.2 | 72.12 | 70.86 | **71.49** |
| class_time_pct.3 | 18.73 | 20.30 | **19.51** |
| dspeed_max_mps_per_tick | 4.18 | 4.07 | **4.13** |
| heading_change_p95_deg_per_tick_gt3mps | 3.12 | 3.08 | **3.10** |
| heading_change_pct.0_10 | 99.70 | 99.73 | **99.72** |
| heading_change_pct.10_45 | 0.29 | 0.26 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.17 | 8.40 | **8.78** |
| lateral_accel_mean_mps2 | 6.80 | 7.16 | **6.98** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.3 | 70.88 | **85.60** |
| side_flips_by_class.0_share_pct | 25.74 | 21.76 | **23.75** |
| side_flips_by_class.1_per_player_min | 35.17 | 49.27 | **42.22** |
| side_flips_by_class.1_share_pct | 6.21 | 7.10 | **6.66** |
| side_flips_by_class.2_per_player_min | 15.50 | 15.12 | **15.31** |
| side_flips_by_class.2_share_pct | 52.93 | 54.66 | **53.80** |
| side_flips_by_class.3_per_player_min | 17.07 | 15.88 | **16.47** |
| side_flips_by_class.3_share_pct | 15.12 | 16.48 | **15.80** |
| side_flips_cause.desired_per_player_min | 6.09 | 4.66 | **5.37** |
| side_flips_cause.filter_per_player_min | 12.98 | 13.23 | **13.10** |
| side_flips_cause.limiter_per_player_min | 1.06 | 0.96 | **1.01** |
| side_flips_cause.sampler_per_player_min | 1.00 | 0.74 | **0.87** |
| side_flips_per_player_min | 21.12 | 19.59 | **20.36** |
| side_flips_schmitt_per_player_min | 32.84 | 33.01 | **32.93** |
| side_flips_speed_ge3_per_player_min | 23.96 | 22.33 | **23.14** |
| side_flips_speed_lt3_per_player_min | 11.09 | 9.69 | **10.39** |
| speed_oscillation_pct | 3.20 | 3.12 | **3.16** |
| turn_rate_mean_deg_per_s | 81.05 | 81.47 | **81.26** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.90 | 1.90 | **1.90** |
| any.stuck_mean_ticks | 24.47 | 24.47 | **24.47** |
| any.stuck_pairs | 8.67 | 8.67 | **8.67** |
| any.ticks_gt1cm_per_min | 6.93 | 6.93 | **6.93** |
| any.ticks_per_min | 24.90 | 24.90 | **24.90** |
| correction_vel_corrected_p50_mps | 0.39 | 0.44 | **0.42** |
| correction_vel_corrected_p99_mps | 5.47 | 12.51 | **8.99** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 10.30 | 13.00 | **11.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.02 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.90 | 1.90 | **1.90** |
| opponent.stuck_mean_ticks | 24.47 | 24.47 | **24.47** |
| opponent.stuck_pairs | 8.67 | 8.67 | **8.67** |
| opponent.ticks_gt1cm_per_min | 6.93 | 6.93 | **6.93** |
| opponent.ticks_per_min | 24.90 | 24.90 | **24.90** |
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
| depth.carrier_episode_mean_ticks | 13.50 | 13.50 | **13.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 760.3 | 760.3 | **760.3** |
| depth.max_cm | 2.26 | 2.26 | **2.26** |
| depth.mean_cm | 0.67 | 0.67 | **0.67** |
| depth.onset_closing_speed_mean_mps | 2.06 | 2.06 | **2.06** |
| depth.onset_closing_speed_shallow_mean_mps | 2.06 | 2.06 | **2.06** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.71 | 42.72 | **42.72** |
| dual_chaser_pct_of_loose | 15.74 | 10.77 | **13.25** |
| dual_chaser_ticks_per_min | 328.2 | 224.9 | **276.5** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.01 | **0.05** |
| engagers3_ticks_per_min | 0.97 | 0.03 | **0.50** |
| mark_steal_per_defender_min | 0.19 | 0.10 | **0.14** |
| max_simultaneous_chasers | 4.33 | 3.67 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 4.33 | **6.50** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 7.33 | 1 | **4.17** |
| headers_shot | 1 | 3 | **2** |
| jumps_gk | 21.33 | 3 | **12.17** |
| jumps_outfield | 22.67 | 10.67 | **16.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.85 | 37.90 | 31-46 |
| width_m | 44.55 | 37.95 | 35-48 |
| stretch_m | 19.19 (outside) | 16.77 (outside) | 7-16 |
| nearest_mate_mean_m | 11.71 | 10.30 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.29 | 4.98 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `15afa2f1f68f62e5` | |
| 2 | `e1c975cbfbcf5322` | |
| 3 | `8fbae180c00a2bc1` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.74, shots_total = 26.67, ticks_simulated = 38412

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 5.33 | 0.33 | **2.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 92.41 | 79.73 | **86.07** |
| possession_pct | 69.20 | 30.80 | **50** |
| shots | 21.33 | 5.33 | **13.33** |
| shots_on_target | 18.67 | 3.67 | **11.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 21.33 | 5.33 | **13.33** |
| goals_per_shot | 0.24 | 0.07 | **0.15** |
| mean_distance_m | 16.64 | 18.58 | **17.61** |
| outside_box_pct | 40.28 | 67.78 | **54.03** |
| penalties | 0 | 0 | **0** |
| per_10min | 21.33 | 5.33 | **13.33** |
| sot_pct | 88.19 | 67.78 | **77.99** |
| xg | 2.40 | 0.42 | **1.41** |
| xg_per_10min | 2.40 | 0.42 | **1.41** |
| xg_per_shot | 0.11 | 0.08 | **0.09** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 103.3 | 141.3 | **122.3** |
| clearances_per_10min | 0.33 | 7 | **3.67** |
| completion.ground_pct | 91.69 | 85.19 | **88.44** |
| completion.lofted_pct | NaN | 25.09 | **25.09** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | NaN | 97.28 | **97.28** |
| completion_pct | 91.69 | 76.24 | **83.97** |
| forward_share_pct | 67.03 | 69.53 | **68.28** |
| ground_share_pct | 100 | 43.06 | **71.53** |
| intercepted_pct | 6.63 | 17.18 | **11.91** |
| lofted_share_pct | 0 | 21.90 | **10.95** |
| mean_length_m | 11.80 | 17.01 | **14.41** |
| restart_passes_per_10min | 10 | 9.33 | **9.67** |
| switch_share_pct | 0 | 0.28 | **0.14** |
| through_share_pct | 0 | 35.04 | **17.52** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 7.33 | **13.33** |
| interceptions_per_10min | 24.33 | 7 | **15.67** |
| tackle_attempts_per_10min | 3.67 | 18.67 | **11.17** |
| tackle_success_pct | 51.11 | 68.78 | **59.94** |
| tackles_won_per_10min | 1.67 | 12.67 | **7.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.59 | **0.45** |
| closing_down_median_s | 0.01 | 0.35 | **0.18** |
| closing_down_unpressed_pct | 67.90 | 46.53 | **57.22** |
| pressure_share_pct | 18.57 | 28.06 | **23.31** |
| receptions_per_10min | 147 | 134 | **140.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 19.44 | 6.67 | **13.06** |
| goals_within_10s_per_10min | 1 | 0.33 | **0.67** |
| high_turnovers_won_per_10min | 5.33 | 7 | **6.17** |
| shot_pct_of_high_turnovers | 51.94 | 34.44 | **43.19** |
| shots_within_10s_per_10min | 3 | 2.67 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20 | 7.33 | **13.67** |
| controlled_player_episodes_per_10min | 46.67 | 48.67 | **47.67** |
| episodes_per_10min | 99 | 99 | **99** |
| initiated_per_10min | 48 | 51 | **49.50** |
| off_ball_episodes_per_10min | 71.67 | 71.67 | **71.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.89 | 36.26 | **47.58** |
| catches | 2 | 5 | **3.50** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 4.33 | 17 | **10.67** |
| dive.down_max_ticks | 42 | 43 | **42.50** |
| dive.down_mean_ticks | 32 | 23.39 | **27.70** |
| dive.duration_max_ticks | 61 | 59.33 | **60.17** |
| dive.duration_mean_ticks | 43.83 | 31.82 | **37.83** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 8.77 | **8.55** |
| dive.live_ball_down.airborne_ticks_per_10min | 41.67 | 206 | **123.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.67 | 215.7 | **129.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.33 | 56.67 | **31** |
| dive.live_ball_down_ticks | 48 | 273 | **160.5** |
| dive.live_ball_down_ticks_per_10min | 48 | 273 | **160.5** |
| dive.per_10min | 4.33 | 17 | **10.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 84.33 | 61.23 | **72.78** |
| excursion_mean_s | 1.32 | 1.28 | **1.30** |
| excursions_gt1s_per_10min | 0.67 | 4.67 | **2.67** |
| gathers | 2 | 6.33 | **4.17** |
| goals_conceded | 0.33 | 5.33 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 3 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.32 | 1.89 | **1.61** |
| hands.hold_mean_s | 1.20 | 1.51 | **1.35** |
| hands.holds | 2 | 5.33 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 0.64 | 3.35 | **2.00** |
| line_dist_max_m | 6.03 | 8.81 | **7.42** |
| line_dist_mean_m | 4.49 | 4.47 | **4.48** |
| parries | 1.33 | 8.67 | **5** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.22 | 1.58 | **0.90** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.67 | 7.33 | **4** |
| rush_per_10min | 0.67 | 7.33 | **4** |
| saves | 3.33 | 13.67 | **8.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.19 | 18.14 | **18.66** |
| attacking.anchor_dist_m.forward | 23.58 | 23.40 | **23.49** |
| attacking.anchor_dist_m.goalkeeper | 2.28 | 2.31 | **2.29** |
| attacking.anchor_dist_m.midfielder | 18.41 | 16.54 | **17.47** |
| attacking.anchor_dist_shape_m.defender | 13.97 | 14.83 | **14.40** |
| attacking.anchor_dist_shape_m.forward | 16.38 | 16.81 | **16.59** |
| attacking.anchor_dist_shape_m.midfielder | 11.20 | 9.32 | **10.26** |
| attacking.bbox_area_m2 | 1916.3 | 1929.1 | **1922.7** |
| attacking.bbox_depth_m | 42.11 | 41.29 | **41.70** |
| attacking.bbox_width_m | 44.52 | 45.19 | **44.85** |
| attacking.length_m | 42.11 | 41.29 | **41.70** |
| attacking.nearest_mate_mean_m | 11.86 | 11.98 | **11.92** |
| attacking.nearest_mate_p10_m | 6.00 | 5.41 | **5.71** |
| attacking.pct_of_open_play | 53.03 | 46.97 | **50** |
| attacking.stretch_m | 19.25 | 19.11 | **19.18** |
| attacking.width_m | 44.52 | 45.19 | **44.85** |
| defending.anchor_dist_m.defender | 16.53 | 20.07 | **18.30** |
| defending.anchor_dist_m.forward | 25.02 | 27.61 | **26.32** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.63 | **2.55** |
| defending.anchor_dist_m.midfielder | 16.87 | 18.65 | **17.76** |
| defending.anchor_dist_shape_m.defender | 13.90 | 16.72 | **15.31** |
| defending.anchor_dist_shape_m.forward | 17.27 | 18.47 | **17.87** |
| defending.anchor_dist_shape_m.midfielder | 10.06 | 9.98 | **10.02** |
| defending.bbox_area_m2 | 1496.5 | 1533.2 | **1514.8** |
| defending.bbox_depth_m | 38.35 | 37.15 | **37.75** |
| defending.bbox_width_m | 37.38 | 38.75 | **38.07** |
| defending.length_m | 38.35 | 37.15 | **37.75** |
| defending.line_x_std_m | 5.49 | 6.33 | **5.91** |
| defending.line_x_variance_m2 | 60.28 | 72.60 | **66.44** |
| defending.nearest_mate_mean_m | 10.66 | 10.44 | **10.55** |
| defending.nearest_mate_p10_m | 5.97 | 4.77 | **5.37** |
| defending.pct_of_open_play | 46.97 | 53.03 | **50** |
| defending.pct_outfield_behind_ball | 80.56 | 67.89 | **74.22** |
| defending.stretch_m | 16.95 | 16.91 | **16.93** |
| defending.swarm2_pct | 0.08 | 0.63 | **0.35** |
| defending.swarm3_pct | 0 | 0.11 | **0.05** |
| defending.width_m | 37.38 | 38.75 | **38.07** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27 | 13 | **20** |
| counterpress_pct | 40.17 | 41.39 | **40.78** |
| forward_recovery_speed_mps_0_5s | 7.42 | 7.36 | **7.39** |
| forward_sprint_share_0_5s | 74.68 | 73.73 | **74.21** |
| forward_sprint_share_0_5s_7mps | 64.69 | 62.66 | **63.68** |
| forwards_staying_high_mean | 1.11 | 1.28 | **1.19** |
| in_shape_at_turnover_pct | 77.16 | 57.14 | **67.15** |
| mid_recovery_speed_mps_0_5s | 6.72 | 6.42 | **6.57** |
| mid_sprint_share_0_5s | 65.71 | 59.32 | **62.52** |
| mid_sprint_share_0_5s_7mps | 54.10 | 46.88 | **50.49** |
| outfield_stamina_end_permille | 926.9 | 929.4 | **928.2** |
| pct_outfield_behind_ball_at_3s | 76.70 | 65.49 | **71.10** |
| pct_outfield_behind_ball_at_6s | 85.26 | 79.68 | **82.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.34 | 31.11 | **19.22** |
| time_to_shape_s | 0.47 | 1.48 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 9.73 | 35.84 | **22.78** |
| time_to_shape_static_s | 0.42 | 0.68 | **0.55** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 29.29 | 11.84 | **20.57** |
| cluster_pct | 5.47 | 5.78 | **5.62** |
| depth_m | 44.26 | 40.33 | **42.30** |
| forward_options_mean | 0.49 | 0.77 | **0.63** |
| nearest_option_dist_m | 13.23 | 12.16 | **12.70** |
| open_options_mean | 2.91 | 3.93 | **3.42** |
| open_options_p10 | 0 | 0.67 | **0.33** |
| pass_target_open_pct | 75.29 | 77.88 | **76.59** |
| passes_completed_tracked | 93 | 106 | **99.50** |
| release_pass_completed_pct | 87.50 | 77.50 | **82.50** |
| releases_per_10min | 1.67 | 3 | **2.33** |
| run_abandon_per_10min | 1.33 | 0.33 | **0.83** |
| runs_in_behind_per_10min | 3.33 | 1 | **2.17** |
| ticks_with_le1_option_pct | 26.48 | 16.36 | **21.42** |
| width_m | 46.24 | 45.36 | **45.80** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.31 | 9.00 | **9.16** |
| accel_gt10_pct | 44.94 | 43.12 | **44.03** |
| accel_mean_mps2 | 9.28 | 8.99 | **9.14** |
| class_time_pct.0 | 6.24 | 4.89 | **5.57** |
| class_time_pct.1 | 2.63 | 3.90 | **3.27** |
| class_time_pct.2 | 70.09 | 70.89 | **70.49** |
| class_time_pct.3 | 21.04 | 20.31 | **20.67** |
| dspeed_max_mps_per_tick | 4.43 | 3.93 | **4.18** |
| heading_change_p95_deg_per_tick_gt3mps | 3.09 | 3.15 | **3.12** |
| heading_change_pct.0_10 | 99.74 | 99.72 | **99.73** |
| heading_change_pct.10_45 | 0.25 | 0.27 | **0.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.88 | 9.47 | **9.17** |
| lateral_accel_mean_mps2 | 7.35 | 6.87 | **7.11** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 69.23 | 103.8 | **86.54** |
| side_flips_by_class.0_share_pct | 21.38 | 24.33 | **22.86** |
| side_flips_by_class.1_per_player_min | 51.33 | 37.17 | **44.25** |
| side_flips_by_class.1_share_pct | 6.77 | 6.94 | **6.85** |
| side_flips_by_class.2_per_player_min | 15.12 | 15.82 | **15.47** |
| side_flips_by_class.2_share_pct | 52.54 | 53.73 | **53.14** |
| side_flips_by_class.3_per_player_min | 18.46 | 15.91 | **17.18** |
| side_flips_by_class.3_share_pct | 19.31 | 15.00 | **17.15** |
| side_flips_cause.desired_per_player_min | 4.86 | 5.92 | **5.39** |
| side_flips_cause.filter_per_player_min | 13.65 | 13.08 | **13.36** |
| side_flips_cause.limiter_per_player_min | 0.90 | 1.07 | **0.98** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.84 | **0.79** |
| side_flips_per_player_min | 20.14 | 20.91 | **20.52** |
| side_flips_schmitt_per_player_min | 33.34 | 32.97 | **33.16** |
| side_flips_speed_ge3_per_player_min | 23.66 | 24.07 | **23.87** |
| side_flips_speed_lt3_per_player_min | 9.43 | 11.68 | **10.55** |
| speed_oscillation_pct | 3.10 | 3.17 | **3.13** |
| turn_rate_mean_deg_per_s | 84.09 | 82.06 | **83.07** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.03 | 2.03 | **2.03** |
| any.stuck_mean_ticks | 27.65 | 27.65 | **27.65** |
| any.stuck_pairs | 7.33 | 7.33 | **7.33** |
| any.ticks_gt1cm_per_min | 6.23 | 6.23 | **6.23** |
| any.ticks_per_min | 25.93 | 25.93 | **25.93** |
| correction_vel_corrected_p50_mps | 1.12 | 0.85 | **0.99** |
| correction_vel_corrected_p99_mps | 12.72 | 7.21 | **9.97** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 13.16 | 10.18 | **11.67** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.03 | 2.03 | **2.03** |
| opponent.stuck_mean_ticks | 27.65 | 27.65 | **27.65** |
| opponent.stuck_pairs | 7.33 | 7.33 | **7.33** |
| opponent.ticks_gt1cm_per_min | 6.23 | 6.23 | **6.23** |
| opponent.ticks_per_min | 25.93 | 25.93 | **25.93** |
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
| depth.carrier_episode_mean_ticks | 16.86 | 16.86 | **16.86** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 901 | 901 | **901** |
| depth.max_cm | 2.47 | 2.47 | **2.47** |
| depth.mean_cm | 0.63 | 0.63 | **0.63** |
| depth.onset_closing_speed_mean_mps | 1.69 | 1.69 | **1.69** |
| depth.onset_closing_speed_shallow_mean_mps | 1.69 | 1.69 | **1.69** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.93 | 39.78 | **39.36** |
| dual_chaser_pct_of_loose | 11.13 | 13.86 | **12.50** |
| dual_chaser_ticks_per_min | 227.2 | 281.6 | **254.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.38 | **0.19** |
| engagers3_ticks_per_min | 0 | 4.20 | **2.10** |
| mark_steal_per_defender_min | 0.08 | 0.08 | **0.08** |
| max_simultaneous_chasers | 3.67 | 5 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 9.33 | **6.33** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 2.33 | 8.67 | **5.50** |
| headers_shot | 0.67 | 0.67 | **0.67** |
| jumps_gk | 4 | 15.33 | **9.67** |
| jumps_outfield | 11 | 19 | **15** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.70 | 37.75 | 31-46 |
| width_m | 44.85 | 38.07 | 35-48 |
| stretch_m | 19.18 (outside) | 16.93 (outside) | 7-16 |
| nearest_mate_mean_m | 11.92 | 10.55 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.71 | 5.37 | none published (in-possession mean near 9-10 m, estimate) |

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
- **general.autopilot**: Round 4. --home-controller / --away-controller autopilot sets that side to SideController::Human and, before every tick, feeds it psfc_sim::ai::suggest_cpu_input(sim.state(), side, difficulty) (the side-effect-free CPU input, computed from the state after the previous tick, i.e. one tick of input latency; the other side's frame is idle and ignored). This drives the human-side paths (auto-switch, controlled player, teammate contain) that CPU-vs-CPU never runs. Config ids/labels name such a side 'autopilot-<difficulty>'; CPU-only ids are unchanged. Final hashes are deterministic: the unit test autopilot_match_is_deterministic runs the same autopilot config twice and asserts identical state_hash.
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
- **ref.fouls / ref.fouls_per_10min**: Round 6. MatchEventType::Foul events whose team is this side (the offending side), per match and per 10 open-play minutes. Counts every Foul event (match.fouls counts PlayerMatchStats.fouls_committed, which the sim increments only for challenge fouls).
- **ref.fouls.<kind>_per_10min**: Round 6. Foul events by kind (foul_kind in analytics.rs, from the event detail until events carry a kind): challenge ('Foul by ...': tackles, slides and body checks penalised by handle_foul), double_touch (restart double-touch infringement), other (any other Foul detail; new referee offences land here until foul_kind maps them).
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

