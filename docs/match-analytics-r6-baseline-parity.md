# Match analytics: round-6 baseline, preset `parity`

Round-6 baseline at commit `11c87ab` (gameplay identical to the PR #28 head), 3 seeds x 10-minute matches from seed 1, per team. Overall summary, files and how to rerun: `docs/match-analytics-r6-baseline-summary.md`. Data: `docs/match-analytics-r6-baseline-parity.json`.

**Summary.** One side driven through the human code paths by the same AI (`suggest_cpu_input`) against the CPU at the same level, and the mirror. The human-path side takes 2.6-6.2 times the CPU side's shots, wins 2.0-4.3 times its tackles, initiates 1.9-3.9 times as many contact episodes and has its own carrier contacted only 0.14-0.38 times as often; it outscores the CPU 1.4-3.1 times except in 11v11 World Class (0.67 against 3.33 goals on near-equal xG).

Preset: `parity`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1, 11v11_professional_vs_autopilot-professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 26 | 4.17 | **6.24** | 9.63 | 4.65 |
| match.shots_on_target | 17.67 | 3.33 | **5.30** | 11.00 | 3.40 |
| match.goals | 2 | 0.67 | **3** | n/a | 1 |
| shot.xg | 2.43 | 0.68 | **3.58** | 11.03 | 2.27 |
| match.possession_pct | 59.37 | 40.63 | **1.46** | 1.48 | 1.44 |
| def.tackles_won_per_10min | 13.66 | 3.16 | **4.32** | 3.50 | 5.22 |
| def.interceptions_per_10min | 31.65 | 23.99 | **1.32** | 1.56 | 1.13 |
| contact.initiated_per_10min | 135.9 | 57.97 | **2.34** | 2.46 | 2.23 |
| contact.carrier_episodes_per_10min | 18.32 | 67.47 | **0.27** | 0.24 | 0.31 |
| contact.controlled_player_episodes_per_10min | 126.1 | 112.1 | **1.12** | 1.15 | 1.10 |

## Human-path parity: 11v11 world_class, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-world_class_vs_world_class_10min_3x1, 11v11_world_class_vs_autopilot-world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 18.17 | 7 | **2.60** | 2.18 | 3.05 |
| match.shots_on_target | 10.50 | 5.67 | **1.85** | 1.75 | 1.94 |
| match.goals | 0.67 | 3.33 | **0.20** | 0.11 | 0.27 |
| shot.xg | 1.59 | 1.84 | **0.86** | 0.75 | 0.96 |
| match.possession_pct | 65.06 | 34.94 | **1.86** | 1.82 | 1.90 |
| def.tackles_won_per_10min | 17.33 | 8.50 | **2.04** | 1.81 | 2.20 |
| def.interceptions_per_10min | 28.67 | 26.50 | **1.08** | 1.16 | 1 |
| contact.initiated_per_10min | 128.5 | 68.50 | **1.88** | 1.80 | 1.96 |
| contact.carrier_episodes_per_10min | 22.17 | 58.33 | **0.38** | 0.35 | 0.40 |
| contact.controlled_player_episodes_per_10min | 120.2 | 114.5 | **1.05** | 1.07 | 1.03 |

## Human-path parity: 5v5 professional, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-professional_vs_professional_10min_3x1, 5v5_professional_vs_autopilot-professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 41.33 | 11.17 | **3.70** | 3.05 | 4.61 |
| match.shots_on_target | 30 | 7.17 | **4.19** | 3.50 | 5.05 |
| match.goals | 3.67 | 2.67 | **1.38** | 1.12 | 1.62 |
| shot.xg | 6.19 | 2.35 | **2.63** | 2.07 | 3.45 |
| match.possession_pct | 57.57 | 42.43 | **1.36** | 1.30 | 1.42 |
| def.tackles_won_per_10min | 19.15 | 5.83 | **3.28** | 2.57 | 4.35 |
| def.interceptions_per_10min | 32.81 | 21.15 | **1.55** | 1.43 | 1.70 |
| contact.initiated_per_10min | 215.1 | 56.96 | **3.78** | 3.43 | 4.13 |
| contact.carrier_episodes_per_10min | 21.99 | 157.0 | **0.14** | 0.17 | 0.12 |
| contact.controlled_player_episodes_per_10min | 224.5 | 210.8 | **1.06** | 1.07 | 1.06 |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1, 5v5_world_class_vs_autopilot-world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 42.33 | 7 | **6.05** | 4.59 | 8.67 |
| match.shots_on_target | 31.67 | 4.83 | **6.55** | 4.80 | 10.44 |
| match.goals | 4.67 | 1.50 | **3.11** | 2.80 | 3.50 |
| shot.xg | 6.31 | 1.22 | **5.17** | 3.77 | 7.60 |
| match.possession_pct | 58.81 | 41.19 | **1.43** | 1.46 | 1.39 |
| def.tackles_won_per_10min | 25.16 | 8.67 | **2.90** | 2.69 | 3.12 |
| def.interceptions_per_10min | 29.66 | 15.83 | **1.87** | 1.66 | 2.11 |
| contact.initiated_per_10min | 205.5 | 52.33 | **3.93** | 3.81 | 4.06 |
| contact.carrier_episodes_per_10min | 26.33 | 129.7 | **0.20** | 0.18 | 0.23 |
| contact.controlled_player_episodes_per_10min | 202.1 | 182.2 | **1.11** | 1.11 | 1.11 |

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
| 5v5_autopilot-professional_vs_professional_10min_3x1 | 39.67 **high** / 13 **high** | 72.10 **high** / 61.14 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 71.23 **low** / 71.39 **low** |
| 5v5_professional_vs_autopilot-professional_10min_3x1 | 9.33 / 43 **high** | 70.24 **high** / 74.68 **high** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 67.85 **low** / 78.30 **low** |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 41.33 **high** / 9 | 77.64 **high** / 73.81 **high** | 1.33 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 77.74 **low** / 75.36 **low** |
| 5v5_world_class_vs_autopilot-world_class_10min_3x1 | 5 **low** / 43.33 **high** | 53.57 **high** / 72.52 **high** | 0 **low** / 0.33 | 0 **low** / 0.33 | 0 / 0 | 72.69 **low** / 76.36 **low** |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 25.67 **high** / 2.67 **low** | 71.14 **high** / 75 **high** | 0.67 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 78.44 / 70.50 **low** |
| 11v11_professional_vs_autopilot-professional_10min_3x1 | 5.67 / 26.33 **high** | 90.48 **high** / 64.76 **high** | 0 **low** / 0.67 | 0 **low** / 0.33 | 0 / 0 | 72.09 **low** / 76.15 **low** |
| 11v11_autopilot-world_class_vs_world_class_10min_3x1 | 16 **high** / 7.33 **high** | 57.50 **high** / 72.62 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.87 **low** / 69.82 **low** |
| 11v11_world_class_vs_autopilot-world_class_10min_3x1 | 6.67 / 20.33 **high** | 89.17 **high** / 55.68 **high** | 0 **low** / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 72.00 **low** / 77.43 **low** |

## 5v5 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bfeba145276fbe1c` | |
| 2 | `4d25813e28beb542` | |
| 3 | `97bc3b64fd219668` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10, open_play_pct_of_ticks = 91.41, shots_total = 52.67, ticks_simulated = 39388.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 3 | 2.67 | **2.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 74.74 | 76.06 | **75.40** |
| possession_pct | 56.46 | 43.54 | **50** |
| shots | 39.67 | 13 | **26.33** |
| shots_on_target | 28 | 8 | **18** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 39.67 | 13 | **26.33** |
| goals_per_shot | 0.07 | 0.20 | **0.14** |
| mean_distance_m | 13.22 | 11.01 | **12.11** |
| outside_box_pct | 54.02 | 50.87 | **52.44** |
| penalties | 0 | 0 | **0** |
| per_10min | 39.67 | 13 | **26.33** |
| sot_pct | 72.10 | 61.14 | **66.62** |
| xg | 5.80 | 2.80 | **4.30** |
| xg_per_10min | 5.80 | 2.80 | **4.30** |
| xg_per_shot | 0.15 | 0.21 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 138.3 | 134.3 | **136.3** |
| clearances_per_10min | 7 | 17.67 | **12.33** |
| completion.ground_pct | 74.33 | 84.18 | **79.26** |
| completion.lofted_pct | 45.96 | 19.90 | **32.93** |
| completion.switch_pct | 100 | 32.94 | **66.47** |
| completion.through_pct | 81.84 | 85.38 | **83.61** |
| completion_pct | 71.23 | 71.39 | **71.31** |
| forward_share_pct | 56.70 | 62.40 | **59.55** |
| ground_share_pct | 51.83 | 55.07 | **53.45** |
| intercepted_pct | 16.37 | 24.13 | **20.25** |
| lofted_share_pct | 19.13 | 19.76 | **19.44** |
| mean_length_m | 12.17 | 13.00 | **12.59** |
| restart_passes_per_10min | 15.67 | 28 | **21.83** |
| switch_share_pct | 1.09 | 4.20 | **2.65** |
| through_share_pct | 29.04 | 25.17 | **27.11** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 31 | 21.67 | **26.33** |
| interceptions_per_10min | 32.33 | 22.67 | **27.50** |
| tackle_attempts_per_10min | 29.67 | 8.33 | **19** |
| tackle_success_pct | 60.05 | 83.02 | **71.54** |
| tackles_won_per_10min | 18 | 7 | **12.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.34 | **0.28** |
| closing_down_median_s | 0.13 | 0.03 | **0.08** |
| closing_down_unpressed_pct | 26.51 | 48.76 | **37.63** |
| pressure_share_pct | 55.17 | 26.30 | **40.73** |
| receptions_per_10min | 155.3 | 171 | **163.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.14 | 27.30 | **17.22** |
| goals_within_10s_per_10min | 2.33 | 2 | **2.17** |
| high_turnovers_won_per_10min | 30 | 7 | **18.50** |
| shot_pct_of_high_turnovers | 57.02 | 66.03 | **61.52** |
| shots_within_10s_per_10min | 19.67 | 5 | **12.33** |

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
| carrier_episodes_per_10min | 23.33 | 141.3 | **82.33** |
| controlled_player_episodes_per_10min | 204.3 | 191.3 | **197.8** |
| episodes_per_10min | 254 | 254 | **254** |
| initiated_per_10min | 196.7 | 57.33 | **127** |
| off_ball_episodes_per_10min | 89.33 | 89.33 | **89.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 47.62 | 69.09 | **58.35** |
| catches | 2.67 | 19.67 | **11.17** |
| claims_non_save | 11 | 2.67 | **6.83** |
| dive.count | 6.67 | 22.33 | **14.50** |
| dive.down_max_ticks | 42.67 | 33.33 | **38** |
| dive.down_mean_ticks | 24.79 | 22.10 | **23.45** |
| dive.duration_max_ticks | 67.67 | 44 | **55.83** |
| dive.duration_mean_ticks | 35.86 | 28.31 | **32.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 96.67 | 231.7 | **164.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 99.33 | 241 | **170.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 5.33 | **2.67** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13 | 46.67 | **29.83** |
| dive.live_ball_down_ticks | 112.3 | 293 | **202.7** |
| dive.live_ball_down_ticks_per_10min | 112.3 | 293 | **202.7** |
| dive.per_10min | 6.67 | 22.33 | **14.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 72.15 | 56.89 | **64.52** |
| excursion_mean_s | 0.92 | 0.80 | **0.86** |
| excursions_gt1s_per_10min | 1.67 | 0.33 | **1** |
| gathers | 13.67 | 22.33 | **18** |
| goals_conceded | 2.67 | 3 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.70 | 1.79 | **1.75** |
| hands.hold_mean_s | 1.35 | 1.11 | **1.23** |
| hands.holds | 3 | 21 | **12** |
| line_dist_at_conceded_shot_mean_m | 2.64 | 3.19 | **2.92** |
| line_dist_max_m | 9.45 | 7.08 | **8.27** |
| line_dist_mean_m | 3.06 | 2.95 | **3.01** |
| parries | 2.67 | 9.33 | **6** |
| parry_central_rest_pct | 16.67 | 0 | **8.33** |
| pct_outside_6yd | 0.76 | 0.16 | **0.46** |
| pct_outside_box | 0.01 | 0 | **0.01** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 0.67 | **2.83** |
| rush_per_10min | 5 | 0.67 | **2.83** |
| saves | 5.33 | 29 | **17.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.42 | 9.61 | **9.52** |
| attacking.anchor_dist_m.forward | 12.15 | 15.70 | **13.92** |
| attacking.anchor_dist_m.goalkeeper | 1.30 | 1.42 | **1.36** |
| attacking.anchor_dist_m.midfielder | 15.69 | 14.42 | **15.06** |
| attacking.anchor_dist_shape_m.defender | 8.04 | 7.91 | **7.97** |
| attacking.anchor_dist_shape_m.forward | 9.92 | 9.90 | **9.91** |
| attacking.anchor_dist_shape_m.midfielder | 11.71 | 9.69 | **10.70** |
| attacking.bbox_area_m2 | 420.0 | 351.0 | **385.5** |
| attacking.bbox_depth_m | 21.70 | 19.01 | **20.35** |
| attacking.bbox_width_m | 18.92 | 17.34 | **18.13** |
| attacking.length_m | 21.70 | 19.01 | **20.35** |
| attacking.nearest_mate_mean_m | 11.70 | 10.62 | **11.16** |
| attacking.nearest_mate_p10_m | 4.07 | 3.77 | **3.92** |
| attacking.pct_of_open_play | 54.95 | 45.05 | **50** |
| attacking.stretch_m | 10.75 | 9.61 | **10.18** |
| attacking.width_m | 18.92 | 17.34 | **18.13** |
| defending.anchor_dist_m.defender | 7.84 | 9.33 | **8.58** |
| defending.anchor_dist_m.forward | 13.14 | 15.63 | **14.38** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.54 | **1.43** |
| defending.anchor_dist_m.midfielder | 14.43 | 13.09 | **13.76** |
| defending.anchor_dist_shape_m.defender | 7.78 | 9.28 | **8.53** |
| defending.anchor_dist_shape_m.forward | 9.37 | 11.09 | **10.23** |
| defending.anchor_dist_shape_m.midfielder | 10.06 | 9.42 | **9.74** |
| defending.bbox_area_m2 | 413.2 | 291.9 | **352.5** |
| defending.bbox_depth_m | 23.78 | 16.85 | **20.31** |
| defending.bbox_width_m | 17.39 | 17.01 | **17.20** |
| defending.length_m | 23.78 | 16.85 | **20.31** |
| defending.line_x_std_m | 7.34 | 4.79 | **6.06** |
| defending.line_x_variance_m2 | 76.62 | 36.56 | **56.59** |
| defending.nearest_mate_mean_m | 11.97 | 9.77 | **10.87** |
| defending.nearest_mate_p10_m | 4.81 | 3.60 | **4.20** |
| defending.pct_of_open_play | 45.05 | 54.95 | **50** |
| defending.pct_outfield_behind_ball | 71.19 | 62.23 | **66.71** |
| defending.stretch_m | 10.91 | 8.92 | **9.92** |
| defending.swarm2_pct | 0.81 | 1.01 | **0.91** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.39 | 17.01 | **17.20** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.33 | 51.67 | **47.50** |
| counterpress_pct | 68.39 | 49.18 | **58.79** |
| forward_recovery_speed_mps_0_5s | 6.82 | 6.29 | **6.55** |
| forward_sprint_share_0_5s | 66.62 | 58.18 | **62.40** |
| forward_sprint_share_0_5s_7mps | 55.13 | 44.14 | **49.63** |
| forwards_staying_high_mean | 0.59 | 0.56 | **0.57** |
| in_shape_at_turnover_pct | 86.86 | 58.28 | **72.57** |
| mid_recovery_speed_mps_0_5s | 6.53 | 6.20 | **6.37** |
| mid_sprint_share_0_5s | 63.58 | 58.84 | **61.21** |
| mid_sprint_share_0_5s_7mps | 51.43 | 44.92 | **48.17** |
| outfield_stamina_end_permille | 854.5 | 825.5 | **840** |
| pct_outfield_behind_ball_at_3s | 63.13 | 59.67 | **61.40** |
| pct_outfield_behind_ball_at_6s | 71.67 | 63.47 | **67.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.05 | 37.92 | **28.48** |
| time_to_shape_s | 0.33 | 0.80 | **0.57** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.25 | 45.56 | **35.40** |
| time_to_shape_static_s | 0.09 | 0.39 | **0.24** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.97 | 15.29 | **18.63** |
| cluster_pct | 6.61 | 8.63 | **7.62** |
| depth_m | 21.48 | 20.27 | **20.88** |
| forward_options_mean | 0.27 | 0.39 | **0.33** |
| nearest_option_dist_m | 12.88 | 13.22 | **13.05** |
| open_options_mean | 1.32 | 0.93 | **1.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.74 | 40.74 | **54.24** |
| passes_completed_tracked | 93 | 82 | **87.50** |
| release_pass_completed_pct | 46.67 | 66.67 | **56.67** |
| releases_per_10min | 4.67 | 3.67 | **4.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 9 | 4 | **6.50** |
| ticks_with_le1_option_pct | 53.80 | 66.08 | **59.94** |
| width_m | 17.41 | 16.21 | **16.81** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.93 | 11.69 | **11.81** |
| accel_gt10_pct | 50.90 | 53.84 | **52.37** |
| accel_mean_mps2 | 11.89 | 11.57 | **11.73** |
| class_time_pct.0 | 15.94 | 11.83 | **13.88** |
| class_time_pct.1 | 9.44 | 8.11 | **8.77** |
| class_time_pct.2 | 62.19 | 67.60 | **64.90** |
| class_time_pct.3 | 12.43 | 12.46 | **12.45** |
| dspeed_max_mps_per_tick | 4.20 | 5.65 | **4.93** |
| heading_change_p95_deg_per_tick_gt3mps | 3.72 | 3.47 | **3.60** |
| heading_change_pct.0_10 | 99.08 | 99.31 | **99.19** |
| heading_change_pct.10_45 | 0.91 | 0.67 | **0.79** |
| heading_change_pct.45_90 | 0.01 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 28.81 | 16.26 | **22.53** |
| lateral_accel_mean_mps2 | 8.66 | 8.49 | **8.58** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 291.3 | 103.6 | **197.5** |
| side_flips_by_class.0_share_pct | 65.09 | 34.59 | **49.84** |
| side_flips_by_class.1_per_player_min | 113.0 | 41.85 | **77.44** |
| side_flips_by_class.1_share_pct | 14.97 | 9.60 | **12.29** |
| side_flips_by_class.2_per_player_min | 18.39 | 23.83 | **21.11** |
| side_flips_by_class.2_share_pct | 16.06 | 45.42 | **30.74** |
| side_flips_by_class.3_per_player_min | 22.21 | 29.44 | **25.82** |
| side_flips_by_class.3_share_pct | 3.87 | 10.38 | **7.13** |
| side_flips_cause.desired_per_player_min | 57.68 | 13.52 | **35.60** |
| side_flips_cause.filter_per_player_min | 10.36 | 17.85 | **14.10** |
| side_flips_cause.limiter_per_player_min | 2.28 | 2.03 | **2.16** |
| side_flips_cause.sampler_per_player_min | 0.96 | 2.05 | **1.51** |
| side_flips_per_player_min | 71.28 | 35.45 | **53.36** |
| side_flips_schmitt_per_player_min | 37.43 | 39.35 | **38.39** |
| side_flips_speed_ge3_per_player_min | 96.74 | 44.68 | **70.71** |
| side_flips_speed_lt3_per_player_min | 12.67 | 13.29 | **12.98** |
| speed_oscillation_pct | 4.42 | 4.37 | **4.40** |
| turn_rate_mean_deg_per_s | 101.7 | 104.4 | **103.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.53 | 0.53 | **0.53** |
| any.stuck_mean_ticks | 5.56 | 5.56 | **5.56** |
| any.stuck_pairs | 1 | 1 | **1** |
| any.ticks_gt1cm_per_min | 0.80 | 0.80 | **0.80** |
| any.ticks_per_min | 2.93 | 2.93 | **2.93** |
| correction_vel_corrected_p50_mps | 2.78 | 0.78 | **1.78** |
| correction_vel_corrected_p99_mps | 12.38 | 12.17 | **12.27** |
| correction_vel_corrected_pct | 0.16 | 0.13 | **0.14** |
| correction_vel_max_mps | 13.74 | 12.95 | **13.34** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.13 | 0.11 | **0.12** |
| opponent.depth_max_m | 0.07 | 0.07 | **0.07** |
| opponent.depth_mean_m | 0.04 | 0.04 | **0.04** |
| opponent.events_per_min | 0.50 | 0.50 | **0.50** |
| opponent.stuck_mean_ticks | 5.56 | 5.56 | **5.56** |
| opponent.stuck_pairs | 1 | 1 | **1** |
| opponent.ticks_gt1cm_per_min | 0.80 | 0.80 | **0.80** |
| opponent.ticks_per_min | 2.90 | 2.90 | **2.90** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 221 | 221 | **221** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 3.74 | 3.74 | **3.74** |
| depth.onset_closing_speed_deep_mean_mps | -0.45 | -0.45 | **-0.45** |
| depth.onset_closing_speed_mean_mps | 3.39 | 3.39 | **3.39** |
| depth.onset_closing_speed_shallow_mean_mps | 4.60 | 4.60 | **4.60** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.43 | 41.69 | **40.56** |
| dual_chaser_pct_of_loose | 15.95 | 18.19 | **17.07** |
| dual_chaser_ticks_per_min | 319.5 | 364.2 | **341.8** |
| engagers3_pct_of_carrier_ticks | 0.25 | 0.02 | **0.13** |
| engagers3_ticks_per_min | 1.77 | 0.13 | **0.95** |
| mark_steal_per_defender_min | 0.13 | 0.03 | **0.08** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.67 | 9 | **9.83** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 8 | 6.67 | **7.33** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 7 | 17.67 | **12.33** |
| jumps_outfield | 29.33 | 21 | **25.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.35 | 20.31 | 31-46 |
| width_m | 18.13 | 17.20 | 35-48 |
| stretch_m | 10.18 | 9.92 | 7-16 |
| nearest_mate_mean_m | 11.16 | 10.87 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.92 | 4.20 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs autopilot-professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --away-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `aa58b7c39711e92c` | |
| 2 | `f4c3624b0e44c3b2` | |
| 3 | `66b1cf2529d764e5` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.02, open_play_pct_of_ticks = 90.79, shots_total = 52.33, ticks_simulated = 39752.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 2.67 | 4.33 | **3.50** |
| offsides | 0 | 2.67 | **1.33** |
| passes_completed_pct | 72.62 | 79.48 | **76.05** |
| possession_pct | 41.31 | 58.69 | **50** |
| shots | 9.33 | 43 | **26.17** |
| shots_on_target | 6.33 | 32 | **19.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.33 | 43 | **26.17** |
| goals_per_shot | 0.31 | 0.10 | **0.20** |
| mean_distance_m | 10.97 | 12.66 | **11.81** |
| outside_box_pct | 52.90 | 55.26 | **54.08** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.32 | 42.94 | **26.13** |
| sot_pct | 70.24 | 74.68 | **72.46** |
| xg | 1.91 | 6.58 | **4.24** |
| xg_per_10min | 1.90 | 6.57 | **4.24** |
| xg_per_shot | 0.21 | 0.15 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 114.1 | 165.4 | **139.8** |
| clearances_per_10min | 16.65 | 8.32 | **12.48** |
| completion.ground_pct | 80.24 | 82.71 | **81.48** |
| completion.lofted_pct | 10.65 | 53.17 | **31.91** |
| completion.switch_pct | 48.06 | 87.50 | **67.78** |
| completion.through_pct | 82.11 | 91.01 | **86.56** |
| completion_pct | 67.85 | 78.30 | **73.07** |
| forward_share_pct | 64.17 | 54.89 | **59.53** |
| ground_share_pct | 53.00 | 48.95 | **50.98** |
| intercepted_pct | 28.98 | 11.88 | **20.43** |
| lofted_share_pct | 18.93 | 22.70 | **20.81** |
| mean_length_m | 13.37 | 13.44 | **13.41** |
| restart_passes_per_10min | 28.95 | 12.65 | **20.80** |
| switch_share_pct | 4.61 | 0.98 | **2.80** |
| through_share_pct | 28.07 | 28.36 | **28.21** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.97 | 32.62 | **25.29** |
| interceptions_per_10min | 19.64 | 33.29 | **26.46** |
| tackle_attempts_per_10min | 6.33 | 30.29 | **18.31** |
| tackle_success_pct | 68.52 | 66.49 | **67.50** |
| tackles_won_per_10min | 4.66 | 20.30 | **12.48** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.19 | **0.20** |
| closing_down_median_s | 0 | 0.12 | **0.06** |
| closing_down_unpressed_pct | 55.54 | 25.61 | **40.57** |
| pressure_share_pct | 26.86 | 57.60 | **42.23** |
| receptions_per_10min | 202.7 | 140.4 | **171.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.11 | 10.96 | **11.03** |
| goals_within_10s_per_10min | 1 | 4.00 | **2.50** |
| high_turnovers_won_per_10min | 6.32 | 37.95 | **22.14** |
| shot_pct_of_high_turnovers | 46.56 | 62.19 | **54.37** |
| shots_within_10s_per_10min | 2.66 | 25.63 | **14.15** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 172.7 | 20.64 | **96.66** |
| controlled_player_episodes_per_10min | 230.3 | 244.6 | **237.4** |
| episodes_per_10min | 290.2 | 290.2 | **290.2** |
| initiated_per_10min | 56.59 | 233.6 | **145.1** |
| off_ball_episodes_per_10min | 96.84 | 96.84 | **96.84** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 55.26 | 61.11 | **58.19** |
| catches | 18.67 | 2.33 | **10.50** |
| claims_non_save | 1.33 | 12 | **6.67** |
| dive.count | 24.33 | 4.67 | **14.50** |
| dive.down_max_ticks | 49.33 | 31.67 | **40.50** |
| dive.down_mean_ticks | 21.64 | 24.53 | **23.09** |
| dive.duration_max_ticks | 74.33 | 40.67 | **57.50** |
| dive.duration_mean_ticks | 29.31 | 31.47 | **30.39** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.45 | 16.67 | **11.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 283.5 | 57.29 | **170.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 295.2 | 58.62 | **176.9** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 66.56 | 2.33 | **34.45** |
| dive.live_ball_down_ticks | 362.3 | 61 | **211.7** |
| dive.live_ball_down_ticks_per_10min | 361.7 | 60.95 | **211.3** |
| dive.per_10min | 24.30 | 4.66 | **14.48** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.12 | 66.56 | **62.34** |
| excursion_mean_s | 0.81 | 0.88 | **0.85** |
| excursions_gt1s_per_10min | 0 | 1.66 | **0.83** |
| gathers | 20 | 14.33 | **17.17** |
| goals_conceded | 4.33 | 2.67 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.13 | 1.51 | **1.82** |
| hands.hold_mean_s | 1.08 | 1.14 | **1.11** |
| hands.holds | 20.33 | 2.67 | **11.50** |
| line_dist_at_conceded_shot_mean_m | 2.71 | 3.13 | **2.92** |
| line_dist_max_m | 7.57 | 9.54 | **8.55** |
| line_dist_mean_m | 2.94 | 3.11 | **3.03** |
| parries | 14.67 | 1.33 | **8** |
| parry_central_rest_pct | 2.08 | 0 | **1.04** |
| pct_outside_6yd | 0.24 | 1.15 | **0.70** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 7.67 | **4.67** |
| rush_per_10min | 1.67 | 7.65 | **4.66** |
| saves | 33.33 | 3.67 | **18.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.96 | 8.85 | **8.90** |
| attacking.anchor_dist_m.forward | 16.55 | 11.51 | **14.03** |
| attacking.anchor_dist_m.goalkeeper | 1.50 | 1.28 | **1.39** |
| attacking.anchor_dist_m.midfielder | 14.16 | 13.48 | **13.82** |
| attacking.anchor_dist_shape_m.defender | 8.00 | 7.39 | **7.70** |
| attacking.anchor_dist_shape_m.forward | 9.74 | 9.99 | **9.87** |
| attacking.anchor_dist_shape_m.midfielder | 8.88 | 9.35 | **9.11** |
| attacking.bbox_area_m2 | 322.2 | 458.2 | **390.2** |
| attacking.bbox_depth_m | 18.76 | 22.26 | **20.51** |
| attacking.bbox_width_m | 16.35 | 20.31 | **18.33** |
| attacking.length_m | 18.76 | 22.26 | **20.51** |
| attacking.nearest_mate_mean_m | 10.34 | 12.33 | **11.33** |
| attacking.nearest_mate_p10_m | 3.77 | 4.53 | **4.15** |
| attacking.pct_of_open_play | 41.82 | 58.18 | **50** |
| attacking.stretch_m | 9.28 | 11.23 | **10.25** |
| attacking.width_m | 16.35 | 20.31 | **18.33** |
| defending.anchor_dist_m.defender | 8.52 | 7.24 | **7.88** |
| defending.anchor_dist_m.forward | 15.58 | 12.41 | **13.99** |
| defending.anchor_dist_m.goalkeeper | 1.55 | 1.28 | **1.42** |
| defending.anchor_dist_m.midfielder | 12.03 | 14.50 | **13.26** |
| defending.anchor_dist_shape_m.defender | 9.01 | 7.60 | **8.31** |
| defending.anchor_dist_shape_m.forward | 10.77 | 9.36 | **10.07** |
| defending.anchor_dist_shape_m.midfielder | 8.44 | 9.33 | **8.88** |
| defending.bbox_area_m2 | 285.1 | 434.9 | **360.0** |
| defending.bbox_depth_m | 16.86 | 24.90 | **20.88** |
| defending.bbox_width_m | 16.85 | 17.50 | **17.17** |
| defending.length_m | 16.86 | 24.90 | **20.88** |
| defending.line_x_std_m | 5.13 | 8.35 | **6.74** |
| defending.line_x_variance_m2 | 41.76 | 97.50 | **69.63** |
| defending.nearest_mate_mean_m | 9.84 | 12.29 | **11.06** |
| defending.nearest_mate_p10_m | 3.82 | 4.85 | **4.34** |
| defending.pct_of_open_play | 58.18 | 41.82 | **50** |
| defending.pct_outfield_behind_ball | 64.49 | 72.50 | **68.50** |
| defending.stretch_m | 8.85 | 11.24 | **10.04** |
| defending.swarm2_pct | 0.92 | 1.44 | **1.18** |
| defending.swarm3_pct | 0 | 0.21 | **0.11** |
| defending.width_m | 16.85 | 17.50 | **17.17** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 57.58 | 39.95 | **48.77** |
| counterpress_pct | 42.83 | 75.96 | **59.39** |
| forward_recovery_speed_mps_0_5s | 6.20 | 6.71 | **6.46** |
| forward_sprint_share_0_5s | 55.88 | 64.89 | **60.38** |
| forward_sprint_share_0_5s_7mps | 42.75 | 51.32 | **47.04** |
| forwards_staying_high_mean | 0.60 | 0.46 | **0.53** |
| in_shape_at_turnover_pct | 54.44 | 86.59 | **70.51** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.71 | **6.44** |
| mid_sprint_share_0_5s | 58.76 | 65.79 | **62.28** |
| mid_sprint_share_0_5s_7mps | 44.93 | 54.37 | **49.65** |
| outfield_stamina_end_permille | 867.4 | 876.1 | **871.8** |
| pct_outfield_behind_ball_at_3s | 59.13 | 66.91 | **63.02** |
| pct_outfield_behind_ball_at_6s | 65.65 | 73.81 | **69.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 34.02 | 21.95 | **27.99** |
| time_to_shape_s | 0.86 | 0.24 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 44.53 | 22.43 | **33.48** |
| time_to_shape_static_s | 0.43 | 0.27 | **0.35** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.12 | 21.41 | **17.26** |
| cluster_pct | 6.65 | 4.51 | **5.58** |
| depth_m | 20.57 | 22.22 | **21.40** |
| forward_options_mean | 0.34 | 0.36 | **0.35** |
| nearest_option_dist_m | 12.72 | 13.09 | **12.90** |
| open_options_mean | 0.86 | 1.38 | **1.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 47.21 | 70.65 | **58.93** |
| passes_completed_tracked | 71.33 | 121.7 | **96.50** |
| release_pass_completed_pct | 66.67 | 69.48 | **68.07** |
| releases_per_10min | 3.66 | 7.32 | **5.49** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.00 | 10.32 | **6.66** |
| ticks_with_le1_option_pct | 69.28 | 50.78 | **60.03** |
| width_m | 14.89 | 18.48 | **16.69** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.87 | 12.16 | **12.02** |
| accel_gt10_pct | 55.17 | 51.82 | **53.50** |
| accel_mean_mps2 | 11.70 | 12.12 | **11.91** |
| class_time_pct.0 | 11.52 | 16.52 | **14.02** |
| class_time_pct.1 | 8.62 | 8.09 | **8.36** |
| class_time_pct.2 | 67.08 | 61.69 | **64.38** |
| class_time_pct.3 | 12.77 | 13.70 | **13.24** |
| dspeed_max_mps_per_tick | 6.51 | 3.99 | **5.25** |
| heading_change_p95_deg_per_tick_gt3mps | 3.42 | 3.77 | **3.60** |
| heading_change_pct.0_10 | 99.32 | 99.01 | **99.16** |
| heading_change_pct.10_45 | 0.65 | 0.97 | **0.81** |
| heading_change_pct.45_90 | 0.03 | 0.01 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.56 | 27.77 | **22.16** |
| lateral_accel_mean_mps2 | 8.54 | 8.91 | **8.72** |
| reversals_per_player_min | 0.04 | 0.02 | **0.03** |
| side_flips_by_class.0_per_player_min | 102.3 | 297.4 | **199.8** |
| side_flips_by_class.0_share_pct | 33.18 | 66.08 | **49.63** |
| side_flips_by_class.1_per_player_min | 41.67 | 125.0 | **83.35** |
| side_flips_by_class.1_share_pct | 10.15 | 13.61 | **11.88** |
| side_flips_by_class.2_per_player_min | 24.10 | 19.28 | **21.69** |
| side_flips_by_class.2_share_pct | 45.61 | 16.04 | **30.82** |
| side_flips_by_class.3_per_player_min | 30.69 | 23.11 | **26.90** |
| side_flips_by_class.3_share_pct | 11.07 | 4.26 | **7.67** |
| side_flips_cause.desired_per_player_min | 12.98 | 59.93 | **36.46** |
| side_flips_cause.filter_per_player_min | 18.04 | 10.96 | **14.50** |
| side_flips_cause.limiter_per_player_min | 2.29 | 2.22 | **2.26** |
| side_flips_cause.sampler_per_player_min | 2.16 | 1.17 | **1.67** |
| side_flips_per_player_min | 35.48 | 74.28 | **54.88** |
| side_flips_schmitt_per_player_min | 38.74 | 37.13 | **37.93** |
| side_flips_speed_ge3_per_player_min | 44.06 | 101.8 | **72.95** |
| side_flips_speed_lt3_per_player_min | 14.90 | 13.01 | **13.96** |
| speed_oscillation_pct | 4.36 | 4.60 | **4.48** |
| turn_rate_mean_deg_per_s | 106.1 | 105.1 | **105.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.18 | 0.18 | **0.18** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.83 | 0.83 | **0.83** |
| any.stuck_mean_ticks | 23.67 | 23.67 | **23.67** |
| any.stuck_pairs | 1 | 1 | **1** |
| any.ticks_gt1cm_per_min | 1.30 | 1.30 | **1.30** |
| any.ticks_per_min | 5.76 | 5.76 | **5.76** |
| correction_vel_corrected_p50_mps | 0.88 | 1.63 | **1.25** |
| correction_vel_corrected_p99_mps | 13.08 | 8.30 | **10.69** |
| correction_vel_corrected_pct | 0.14 | 0.23 | **0.18** |
| correction_vel_max_mps | 13.76 | 12.74 | **13.25** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.12 | 0.19 | **0.15** |
| opponent.depth_max_m | 0.18 | 0.18 | **0.18** |
| opponent.depth_mean_m | 0.02 | 0.02 | **0.02** |
| opponent.events_per_min | 0.80 | 0.80 | **0.80** |
| opponent.stuck_mean_ticks | 23.67 | 23.67 | **23.67** |
| opponent.stuck_pairs | 1 | 1 | **1** |
| opponent.ticks_gt1cm_per_min | 1.30 | 1.30 | **1.30** |
| opponent.ticks_per_min | 5.76 | 5.76 | **5.76** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 10.50 | 10.50 | **10.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 221.1 | 221.1 | **221.1** |
| depth.max_cm | 18.04 | 18.04 | **18.04** |
| depth.mean_cm | 1.80 | 1.80 | **1.80** |
| depth.onset_closing_speed_deep_mean_mps | 0.64 | 0.64 | **0.64** |
| depth.onset_closing_speed_mean_mps | 3.21 | 3.21 | **3.21** |
| depth.onset_closing_speed_shallow_mean_mps | 4.37 | 4.37 | **4.37** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt5cm_per_10min | 2.99 | 2.99 | **2.99** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 2.99 | 2.99 | **2.99** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.12 | 36.33 | **38.22** |
| dual_chaser_pct_of_loose | 18.27 | 14.36 | **16.32** |
| dual_chaser_ticks_per_min | 390.4 | 307.4 | **348.9** |
| engagers3_pct_of_carrier_ticks | 0.16 | 0.37 | **0.27** |
| engagers3_ticks_per_min | 1.37 | 2.10 | **1.73** |
| mark_steal_per_defender_min | 0.28 | 0.10 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.33 | 14 | **11.17** |
| headers_clear | 2.33 | 1 | **1.67** |
| headers_pass | 6 | 11 | **8.50** |
| headers_shot | 0 | 2 | **1** |
| jumps_gk | 20.33 | 5.33 | **12.83** |
| jumps_outfield | 20.67 | 36.67 | **28.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.51 | 20.88 | 31-46 |
| width_m | 18.33 | 17.17 | 35-48 |
| stretch_m | 10.25 | 10.04 | 7-16 |
| nearest_mate_mean_m | 11.33 | 11.06 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.15 | 4.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `490963febe7c25f6` | |
| 2 | `49d471d0a933a2c7` | |
| 3 | `0ad32048c8718e91` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.84, shots_total = 50.33, ticks_simulated = 39645.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0 | **0.67** |
| goals | 4.67 | 1.67 | **3.17** |
| offsides | 1.67 | 0 | **0.83** |
| passes_completed_pct | 78.53 | 78.43 | **78.48** |
| possession_pct | 59.37 | 40.63 | **50** |
| shots | 41.33 | 9 | **25.17** |
| shots_on_target | 32 | 6.67 | **19.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 41.33 | 9 | **25.17** |
| goals_per_shot | 0.11 | 0.18 | **0.15** |
| mean_distance_m | 13.34 | 11.98 | **12.66** |
| outside_box_pct | 72.70 | 54.29 | **63.49** |
| penalties | 0 | 0 | **0** |
| per_10min | 41.33 | 9.00 | **25.17** |
| sot_pct | 77.64 | 73.81 | **75.72** |
| xg | 5.82 | 1.55 | **3.68** |
| xg_per_10min | 5.82 | 1.55 | **3.68** |
| xg_per_shot | 0.14 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 164.3 | 135.3 | **149.8** |
| clearances_per_10min | 6.67 | 16.67 | **11.67** |
| completion.ground_pct | 80.39 | 85.91 | **83.15** |
| completion.lofted_pct | 54.15 | 22.85 | **38.50** |
| completion.switch_pct | 60 | 44.37 | **52.19** |
| completion.through_pct | 89.86 | 85 | **87.43** |
| completion_pct | 77.74 | 75.36 | **76.55** |
| forward_share_pct | 53.45 | 64.24 | **58.84** |
| ground_share_pct | 55.26 | 53.89 | **54.58** |
| intercepted_pct | 10.13 | 20.48 | **15.30** |
| lofted_share_pct | 19.15 | 16.24 | **17.70** |
| mean_length_m | 12.44 | 14.11 | **13.28** |
| restart_passes_per_10min | 14.67 | 31.00 | **22.83** |
| switch_share_pct | 1.37 | 4.98 | **3.17** |
| through_share_pct | 25.58 | 29.87 | **27.72** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.33 | 15.67 | **21.00** |
| interceptions_per_10min | 27.67 | 16.67 | **22.17** |
| tackle_attempts_per_10min | 47.66 | 13.00 | **30.33** |
| tackle_success_pct | 48.62 | 68.13 | **58.37** |
| tackles_won_per_10min | 23.33 | 8.67 | **16.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.18 | 0.23 | **0.20** |
| closing_down_median_s | 0.08 | 0 | **0.04** |
| closing_down_unpressed_pct | 35.62 | 50.82 | **43.22** |
| pressure_share_pct | 47.18 | 26.23 | **36.71** |
| receptions_per_10min | 159.0 | 197.3 | **178.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.71 | 14.70 | **13.70** |
| goals_within_10s_per_10min | 4.00 | 1.00 | **2.50** |
| high_turnovers_won_per_10min | 30.33 | 8.33 | **19.33** |
| shot_pct_of_high_turnovers | 67.07 | 48.48 | **57.78** |
| shots_within_10s_per_10min | 21.33 | 4.00 | **12.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| fouls | 1.33 | 0 | **0.67** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0 | **0.67** |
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
| carrier_episodes_per_10min | 27.00 | 146.0 | **86.50** |
| controlled_player_episodes_per_10min | 213.0 | 192.7 | **202.8** |
| episodes_per_10min | 267.7 | 267.7 | **267.7** |
| initiated_per_10min | 212.0 | 55.66 | **133.8** |
| off_ball_episodes_per_10min | 94.66 | 94.66 | **94.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 68.33 | 62.42 | **65.38** |
| catches | 3.33 | 22 | **12.67** |
| claims_non_save | 14.33 | 2.33 | **8.33** |
| dive.count | 9 | 29.67 | **19.33** |
| dive.down_max_ticks | 46.67 | 40.33 | **43.50** |
| dive.down_mean_ticks | 28.46 | 22.49 | **25.47** |
| dive.duration_max_ticks | 69.33 | 56.67 | **63** |
| dive.duration_mean_ticks | 40.05 | 30.73 | **35.39** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 4.17 | 3.13 | **3.65** |
| dive.live_ball_down.airborne_ticks_per_10min | 91.99 | 345.0 | **218.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 93.99 | 362.3 | **228.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 3.33 | **1.67** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.00 | 63.00 | **35.50** |
| dive.live_ball_down_ticks | 102 | 428.7 | **265.3** |
| dive.live_ball_down_ticks_per_10min | 102.0 | 428.6 | **265.3** |
| dive.per_10min | 9.00 | 29.67 | **19.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 76.62 | 60.78 | **68.70** |
| excursion_mean_s | 1.12 | 0.55 | **0.83** |
| excursions_gt1s_per_10min | 3.67 | 0.67 | **2.17** |
| gathers | 17.67 | 24.33 | **21** |
| goals_conceded | 1.67 | 4.67 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 2.33 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.67 | 2.23 | **1.95** |
| hands.hold_mean_s | 1.14 | 1.25 | **1.19** |
| hands.holds | 6 | 23.33 | **14.67** |
| line_dist_at_conceded_shot_mean_m | 3.12 | 2.55 | **2.83** |
| line_dist_max_m | 10.35 | 6.84 | **8.59** |
| line_dist_mean_m | 3.09 | 2.95 | **3.02** |
| parries | 1.67 | 13.33 | **7.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.15 | 0.17 | **0.66** |
| pct_outside_box | 0.03 | 0 | **0.01** |
| rebound_goals_conceded | 0 | 1 | **0.50** |
| rush_count | 6 | 1 | **3.50** |
| rush_per_10min | 6.00 | 1.00 | **3.50** |
| saves | 5 | 35.33 | **20.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 10.07 | 8.95 | **9.51** |
| attacking.anchor_dist_m.forward | 12.00 | 16.75 | **14.38** |
| attacking.anchor_dist_m.goalkeeper | 1.30 | 1.45 | **1.37** |
| attacking.anchor_dist_m.midfielder | 16.54 | 14.43 | **15.48** |
| attacking.anchor_dist_shape_m.defender | 7.92 | 7.68 | **7.80** |
| attacking.anchor_dist_shape_m.forward | 10.45 | 9.94 | **10.20** |
| attacking.anchor_dist_shape_m.midfielder | 12.77 | 9.50 | **11.13** |
| attacking.bbox_area_m2 | 411.7 | 346.6 | **379.2** |
| attacking.bbox_depth_m | 21.03 | 18.39 | **19.71** |
| attacking.bbox_width_m | 18.96 | 17.63 | **18.30** |
| attacking.length_m | 21.03 | 18.39 | **19.71** |
| attacking.nearest_mate_mean_m | 11.43 | 10.51 | **10.97** |
| attacking.nearest_mate_p10_m | 3.77 | 3.88 | **3.83** |
| attacking.pct_of_open_play | 55.77 | 44.23 | **50** |
| attacking.stretch_m | 10.53 | 9.48 | **10.01** |
| attacking.width_m | 18.96 | 17.63 | **18.30** |
| defending.anchor_dist_m.defender | 8.54 | 9.44 | **8.99** |
| defending.anchor_dist_m.forward | 12.42 | 15.48 | **13.95** |
| defending.anchor_dist_m.goalkeeper | 1.26 | 1.54 | **1.40** |
| defending.anchor_dist_m.midfielder | 16.33 | 13.29 | **14.81** |
| defending.anchor_dist_shape_m.defender | 7.97 | 9.46 | **8.71** |
| defending.anchor_dist_shape_m.forward | 9.46 | 11.09 | **10.28** |
| defending.anchor_dist_shape_m.midfielder | 11.74 | 9.85 | **10.80** |
| defending.bbox_area_m2 | 421.4 | 286.2 | **353.8** |
| defending.bbox_depth_m | 23.99 | 16.38 | **20.19** |
| defending.bbox_width_m | 17.48 | 17.09 | **17.28** |
| defending.length_m | 23.99 | 16.38 | **20.19** |
| defending.line_x_std_m | 7.69 | 4.80 | **6.25** |
| defending.line_x_variance_m2 | 85.36 | 37.46 | **61.41** |
| defending.nearest_mate_mean_m | 11.97 | 9.65 | **10.81** |
| defending.nearest_mate_p10_m | 4.60 | 3.55 | **4.07** |
| defending.pct_of_open_play | 44.23 | 55.77 | **50** |
| defending.pct_outfield_behind_ball | 70.79 | 63.24 | **67.02** |
| defending.stretch_m | 11.00 | 8.79 | **9.89** |
| defending.swarm2_pct | 0.81 | 0.93 | **0.87** |
| defending.swarm3_pct | 0 | 0.02 | **0.01** |
| defending.width_m | 17.48 | 17.09 | **17.28** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.66 | 53.00 | **47.33** |
| counterpress_pct | 62.32 | 49.40 | **55.86** |
| forward_recovery_speed_mps_0_5s | 7.01 | 6.39 | **6.70** |
| forward_sprint_share_0_5s | 70.74 | 59.87 | **65.31** |
| forward_sprint_share_0_5s_7mps | 59.76 | 45.16 | **52.46** |
| forwards_staying_high_mean | 0.75 | 0.70 | **0.73** |
| in_shape_at_turnover_pct | 86.46 | 46.71 | **66.59** |
| mid_recovery_speed_mps_0_5s | 6.63 | 6.25 | **6.44** |
| mid_sprint_share_0_5s | 65.89 | 59.80 | **62.85** |
| mid_sprint_share_0_5s_7mps | 54.55 | 45.87 | **50.21** |
| outfield_stamina_end_permille | 844.6 | 822.1 | **833.3** |
| pct_outfield_behind_ball_at_3s | 64.37 | 61.32 | **62.85** |
| pct_outfield_behind_ball_at_6s | 57.39 | 57.58 | **57.48** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.85 | 35.83 | **26.34** |
| time_to_shape_s | 0.20 | 0.71 | **0.45** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.73 | 49.32 | **35.03** |
| time_to_shape_static_s | 0.12 | 0.31 | **0.22** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.61 | 11.64 | **16.62** |
| cluster_pct | 6.77 | 7.44 | **7.11** |
| depth_m | 20.87 | 19.80 | **20.33** |
| forward_options_mean | 0.25 | 0.37 | **0.31** |
| nearest_option_dist_m | 13.17 | 13.17 | **13.17** |
| open_options_mean | 1.27 | 1.01 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.00 | 59.85 | **63.93** |
| passes_completed_tracked | 117.7 | 87.33 | **102.5** |
| release_pass_completed_pct | 82.22 | 40.48 | **61.35** |
| releases_per_10min | 3.67 | 4.33 | **4.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 9.33 | 6.67 | **8.00** |
| ticks_with_le1_option_pct | 56.89 | 65.62 | **61.25** |
| width_m | 17.13 | 16.74 | **16.94** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.98 | 11.83 | **11.91** |
| accel_gt10_pct | 50.81 | 54.11 | **52.46** |
| accel_mean_mps2 | 11.93 | 11.67 | **11.80** |
| class_time_pct.0 | 16.47 | 11.76 | **14.12** |
| class_time_pct.1 | 8.22 | 8.47 | **8.34** |
| class_time_pct.2 | 62.38 | 67.17 | **64.78** |
| class_time_pct.3 | 12.93 | 12.60 | **12.77** |
| dspeed_max_mps_per_tick | 3.69 | 6.11 | **4.90** |
| heading_change_p95_deg_per_tick_gt3mps | 3.73 | 3.45 | **3.59** |
| heading_change_pct.0_10 | 99.04 | 99.30 | **99.17** |
| heading_change_pct.10_45 | 0.94 | 0.67 | **0.81** |
| heading_change_pct.45_90 | 0.01 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 29.86 | 17.69 | **23.77** |
| lateral_accel_mean_mps2 | 8.60 | 8.37 | **8.49** |
| reversals_per_player_min | 0.01 | 0.04 | **0.02** |
| side_flips_by_class.0_per_player_min | 295.3 | 114.8 | **205.0** |
| side_flips_by_class.0_share_pct | 64.56 | 35.80 | **50.18** |
| side_flips_by_class.1_per_player_min | 130.7 | 47.79 | **89.22** |
| side_flips_by_class.1_share_pct | 14.25 | 10.73 | **12.49** |
| side_flips_by_class.2_per_player_min | 19.73 | 24.30 | **22.02** |
| side_flips_by_class.2_share_pct | 16.39 | 43.29 | **29.84** |
| side_flips_by_class.3_per_player_min | 27.76 | 30.72 | **29.24** |
| side_flips_by_class.3_share_pct | 4.79 | 10.18 | **7.49** |
| side_flips_cause.desired_per_player_min | 60.01 | 14.52 | **37.27** |
| side_flips_cause.filter_per_player_min | 11.02 | 18.09 | **14.55** |
| side_flips_cause.limiter_per_player_min | 2.75 | 2.76 | **2.75** |
| side_flips_cause.sampler_per_player_min | 1.40 | 2.34 | **1.87** |
| side_flips_per_player_min | 75.18 | 37.71 | **56.45** |
| side_flips_schmitt_per_player_min | 39.36 | 39.36 | **39.36** |
| side_flips_speed_ge3_per_player_min | 102.2 | 46.88 | **74.55** |
| side_flips_speed_lt3_per_player_min | 13.73 | 14.93 | **14.33** |
| speed_oscillation_pct | 4.54 | 4.48 | **4.51** |
| turn_rate_mean_deg_per_s | 101.8 | 103.1 | **102.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.11 | 0.11 | **0.11** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.07 | 1.07 | **1.07** |
| any.stuck_mean_ticks | 39.67 | 39.67 | **39.67** |
| any.stuck_pairs | 1.33 | 1.33 | **1.33** |
| any.ticks_gt1cm_per_min | 1.20 | 1.20 | **1.20** |
| any.ticks_per_min | 7.07 | 7.07 | **7.07** |
| correction_vel_corrected_p50_mps | 0.74 | 0.70 | **0.72** |
| correction_vel_corrected_p99_mps | 12.30 | 12.30 | **12.30** |
| correction_vel_corrected_pct | 0.21 | 0.21 | **0.21** |
| correction_vel_max_mps | 13.70 | 13.59 | **13.64** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.17 | 0.17 | **0.17** |
| opponent.depth_max_m | 0.11 | 0.11 | **0.11** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 0.97 | 0.97 | **0.97** |
| opponent.stuck_mean_ticks | 39.67 | 39.67 | **39.67** |
| opponent.stuck_pairs | 1.33 | 1.33 | **1.33** |
| opponent.ticks_gt1cm_per_min | 1.20 | 1.20 | **1.20** |
| opponent.ticks_per_min | 6.93 | 6.93 | **6.93** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 278.0 | 278.0 | **278.0** |
| depth.max_cm | 11.41 | 11.41 | **11.41** |
| depth.mean_cm | 1.02 | 1.02 | **1.02** |
| depth.onset_closing_speed_deep_mean_mps | 0.30 | 0.30 | **0.30** |
| depth.onset_closing_speed_mean_mps | 4.40 | 4.40 | **4.40** |
| depth.onset_closing_speed_shallow_mean_mps | 4.94 | 4.94 | **4.94** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.52 | 42.20 | **40.36** |
| dual_chaser_pct_of_loose | 16.50 | 16.45 | **16.48** |
| dual_chaser_ticks_per_min | 352.9 | 351.7 | **352.3** |
| engagers3_pct_of_carrier_ticks | 0.22 | 0.13 | **0.17** |
| engagers3_ticks_per_min | 1.37 | 1.13 | **1.25** |
| mark_steal_per_defender_min | 0.05 | 0.14 | **0.09** |
| max_simultaneous_chasers | 4 | 5 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.33 | 9.33 | **9.33** |
| headers_clear | 2.67 | 2 | **2.33** |
| headers_pass | 5.67 | 6.33 | **6** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 10 | 27.67 | **18.83** |
| jumps_outfield | 29.33 | 21.67 | **25.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.71 | 20.19 | 31-46 |
| width_m | 18.30 | 17.28 | 35-48 |
| stretch_m | 10.01 | 9.89 | 7-16 |
| nearest_mate_mean_m | 10.97 | 10.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.83 | 4.07 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs autopilot-world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --away-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `13e1d3a8f3197f98` | |
| 2 | `144b46899733ad71` | |
| 3 | `6c1e536756ce2225` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.76, shots_total = 48.33, ticks_simulated = 39673

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.33 | 4.67 | **3** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 79.56 | 77.54 | **78.55** |
| possession_pct | 41.76 | 58.24 | **50** |
| shots | 5 | 43.33 | **24.17** |
| shots_on_target | 3 | 31.33 | **17.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 43.33 | **24.17** |
| goals_per_shot | 0.26 | 0.11 | **0.18** |
| mean_distance_m | 12.54 | 12.73 | **12.63** |
| outside_box_pct | 72.62 | 59.59 | **66.11** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.00 | 43.33 | **24.16** |
| sot_pct | 53.57 | 72.52 | **63.04** |
| xg | 0.89 | 6.79 | **3.84** |
| xg_per_10min | 0.89 | 6.79 | **3.84** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.6 | 164.3 | **152.5** |
| clearances_per_10min | 16.33 | 6.33 | **11.33** |
| completion.ground_pct | 83.54 | 80.57 | **82.05** |
| completion.lofted_pct | 15.43 | 53.64 | **34.54** |
| completion.switch_pct | 54.17 | 83.33 | **68.75** |
| completion.through_pct | 84.48 | 86.08 | **85.28** |
| completion_pct | 72.69 | 76.36 | **74.53** |
| forward_share_pct | 55.23 | 54.36 | **54.80** |
| ground_share_pct | 55.51 | 51.95 | **53.73** |
| intercepted_pct | 22.80 | 9.18 | **15.99** |
| lofted_share_pct | 16.40 | 21.51 | **18.95** |
| mean_length_m | 13.01 | 12.68 | **12.84** |
| restart_passes_per_10min | 35.33 | 13.00 | **24.16** |
| switch_share_pct | 3.79 | 0.81 | **2.30** |
| through_share_pct | 28.09 | 26.54 | **27.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.00 | 25.66 | **20.33** |
| interceptions_per_10min | 15.00 | 31.66 | **23.33** |
| tackle_attempts_per_10min | 12.00 | 44.99 | **28.50** |
| tackle_success_pct | 72.41 | 60.40 | **66.40** |
| tackles_won_per_10min | 8.67 | 27.00 | **17.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.19 | **0.20** |
| closing_down_median_s | 0 | 0.10 | **0.05** |
| closing_down_unpressed_pct | 50.89 | 31.50 | **41.19** |
| pressure_share_pct | 28.08 | 47.59 | **37.84** |
| receptions_per_10min | 201.3 | 169.3 | **185.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.11 | 9.95 | **10.53** |
| goals_within_10s_per_10min | 0.67 | 3.33 | **2.00** |
| high_turnovers_won_per_10min | 7.33 | 34.33 | **20.83** |
| shot_pct_of_high_turnovers | 38.89 | 68.18 | **53.53** |
| shots_within_10s_per_10min | 2.67 | 26.00 | **14.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| fouls_per_yellow | NaN | 1 | **1** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 113.3 | 25.66 | **69.49** |
| controlled_player_episodes_per_10min | 171.6 | 191.3 | **181.5** |
| episodes_per_10min | 248.0 | 248.0 | **248.0** |
| initiated_per_10min | 48.99 | 199.0 | **124.0** |
| off_ball_episodes_per_10min | 109.0 | 109.0 | **109.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.13 | 50 | **47.57** |
| catches | 15 | 1 | **8** |
| claims_non_save | 3 | 13 | **8** |
| dive.count | 30.33 | 3 | **16.67** |
| dive.down_max_ticks | 42 | 24.33 | **33.17** |
| dive.down_mean_ticks | 20.85 | 18.67 | **19.76** |
| dive.duration_max_ticks | 66.33 | 32.33 | **49.33** |
| dive.duration_mean_ticks | 29.65 | 25.78 | **27.71** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.72 | 0 | **3.36** |
| dive.live_ball_down.airborne_ticks_per_10min | 360.6 | 30.33 | **195.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 377.6 | 31.66 | **204.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 56.66 | 4.67 | **30.66** |
| dive.live_ball_down_ticks | 434.3 | 36.33 | **235.3** |
| dive.live_ball_down_ticks_per_10min | 434.3 | 36.33 | **235.3** |
| dive.per_10min | 30.33 | 3.00 | **16.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.14 | 52 | **56.07** |
| excursion_mean_s | 0.59 | 0.95 | **0.77** |
| excursions_gt1s_per_10min | 0.33 | 1.33 | **0.83** |
| gathers | 18 | 14 | **16** |
| goals_conceded | 4.67 | 1.33 | **3** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.21 | 0.77 | **1.49** |
| hands.hold_mean_s | 1.32 | 1.15 | **1.23** |
| hands.holds | 16.33 | 1 | **8.67** |
| line_dist_at_conceded_shot_mean_m | 2.98 | 1.83 | **2.40** |
| line_dist_max_m | 6.98 | 10.92 | **8.95** |
| line_dist_mean_m | 2.92 | 3.10 | **3.01** |
| parries | 18.33 | 1 | **9.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.22 | 0.94 | **0.58** |
| pct_outside_box | 0 | 0.03 | **0.01** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 2.33 | 6 | **4.17** |
| rush_per_10min | 2.33 | 6.00 | **4.17** |
| saves | 33.33 | 2 | **17.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.16 | 9.83 | **9.50** |
| attacking.anchor_dist_m.forward | 17.00 | 11.78 | **14.39** |
| attacking.anchor_dist_m.goalkeeper | 1.47 | 1.28 | **1.37** |
| attacking.anchor_dist_m.midfielder | 13.97 | 14.42 | **14.20** |
| attacking.anchor_dist_shape_m.defender | 8.16 | 8.16 | **8.16** |
| attacking.anchor_dist_shape_m.forward | 10.53 | 10.23 | **10.38** |
| attacking.anchor_dist_shape_m.midfielder | 9.06 | 10.62 | **9.84** |
| attacking.bbox_area_m2 | 329.0 | 424.0 | **376.5** |
| attacking.bbox_depth_m | 17.86 | 21.53 | **19.69** |
| attacking.bbox_width_m | 17.17 | 19.21 | **18.19** |
| attacking.length_m | 17.86 | 21.53 | **19.69** |
| attacking.nearest_mate_mean_m | 10.30 | 11.67 | **10.99** |
| attacking.nearest_mate_p10_m | 3.72 | 4.05 | **3.89** |
| attacking.pct_of_open_play | 45.11 | 54.89 | **50** |
| attacking.stretch_m | 9.22 | 10.76 | **9.99** |
| attacking.width_m | 17.17 | 19.21 | **18.19** |
| defending.anchor_dist_m.defender | 9.59 | 7.93 | **8.76** |
| defending.anchor_dist_m.forward | 16.02 | 12.54 | **14.28** |
| defending.anchor_dist_m.goalkeeper | 1.57 | 1.27 | **1.42** |
| defending.anchor_dist_m.midfielder | 12.53 | 14.32 | **13.42** |
| defending.anchor_dist_shape_m.defender | 9.73 | 7.70 | **8.71** |
| defending.anchor_dist_shape_m.forward | 11.40 | 9.71 | **10.55** |
| defending.anchor_dist_shape_m.midfielder | 8.77 | 10.14 | **9.46** |
| defending.bbox_area_m2 | 265.9 | 437.3 | **351.6** |
| defending.bbox_depth_m | 15.02 | 24.31 | **19.67** |
| defending.bbox_width_m | 16.99 | 17.92 | **17.45** |
| defending.length_m | 15.02 | 24.31 | **19.67** |
| defending.line_x_std_m | 4.26 | 7.65 | **5.96** |
| defending.line_x_variance_m2 | 30.27 | 83.67 | **56.97** |
| defending.nearest_mate_mean_m | 9.26 | 12.36 | **10.81** |
| defending.nearest_mate_p10_m | 3.19 | 5.17 | **4.18** |
| defending.pct_of_open_play | 54.89 | 45.11 | **50** |
| defending.pct_outfield_behind_ball | 60.47 | 75.85 | **68.16** |
| defending.stretch_m | 8.37 | 11.13 | **9.75** |
| defending.swarm2_pct | 0.89 | 0.56 | **0.73** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.99 | 17.92 | **17.45** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 57.33 | 36.00 | **46.66** |
| counterpress_pct | 41.18 | 76.81 | **58.99** |
| forward_recovery_speed_mps_0_5s | 6.28 | 6.78 | **6.53** |
| forward_sprint_share_0_5s | 59.15 | 66.38 | **62.76** |
| forward_sprint_share_0_5s_7mps | 44.08 | 54.38 | **49.23** |
| forwards_staying_high_mean | 0.77 | 0.59 | **0.68** |
| in_shape_at_turnover_pct | 44.28 | 82.47 | **63.38** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.58 | **6.45** |
| mid_sprint_share_0_5s | 60.36 | 63.83 | **62.09** |
| mid_sprint_share_0_5s_7mps | 47.41 | 52.77 | **50.09** |
| outfield_stamina_end_permille | 849 | 831.5 | **840.2** |
| pct_outfield_behind_ball_at_3s | 48.78 | 63.88 | **56.33** |
| pct_outfield_behind_ball_at_6s | 55.42 | 70.97 | **63.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 38.88 | 14.80 | **26.84** |
| time_to_shape_s | 1.00 | 0.28 | **0.64** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 52.93 | 13.82 | **33.37** |
| time_to_shape_static_s | 0.36 | 0.34 | **0.35** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 12.36 | 20.97 | **16.66** |
| cluster_pct | 8.73 | 6.20 | **7.46** |
| depth_m | 18.37 | 21.44 | **19.91** |
| forward_options_mean | 0.36 | 0.28 | **0.32** |
| nearest_option_dist_m | 13.05 | 13.27 | **13.16** |
| open_options_mean | 1.05 | 1.22 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 53.57 | 69.70 | **61.64** |
| passes_completed_tracked | 98.67 | 117.7 | **108.2** |
| release_pass_completed_pct | 33.33 | 74.17 | **53.75** |
| releases_per_10min | 5.33 | 6.00 | **5.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 8.67 | **6.00** |
| ticks_with_le1_option_pct | 63.26 | 58.82 | **61.04** |
| width_m | 16.10 | 17.30 | **16.70** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.98 | 12.47 | **12.23** |
| accel_gt10_pct | 54.89 | 53.30 | **54.09** |
| accel_mean_mps2 | 11.80 | 12.41 | **12.11** |
| class_time_pct.0 | 11.87 | 16.61 | **14.24** |
| class_time_pct.1 | 8.31 | 7.62 | **7.97** |
| class_time_pct.2 | 67.12 | 63.11 | **65.11** |
| class_time_pct.3 | 12.71 | 12.66 | **12.68** |
| dspeed_max_mps_per_tick | 6.15 | 4.18 | **5.17** |
| heading_change_p95_deg_per_tick_gt3mps | 3.42 | 3.75 | **3.59** |
| heading_change_pct.0_10 | 99.33 | 99.01 | **99.17** |
| heading_change_pct.10_45 | 0.64 | 0.97 | **0.81** |
| heading_change_pct.45_90 | 0.03 | 0.01 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 18.52 | 30.65 | **24.58** |
| lateral_accel_mean_mps2 | 8.36 | 9.07 | **8.72** |
| reversals_per_player_min | 0.03 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.6 | 314.6 | **215.1** |
| side_flips_by_class.0_share_pct | 35.46 | 66.25 | **50.85** |
| side_flips_by_class.1_per_player_min | 45.72 | 135.9 | **90.82** |
| side_flips_by_class.1_share_pct | 9.89 | 13.14 | **11.52** |
| side_flips_by_class.2_per_player_min | 25.64 | 20.77 | **23.20** |
| side_flips_by_class.2_share_pct | 44.57 | 16.64 | **30.61** |
| side_flips_by_class.3_per_player_min | 30.57 | 24.90 | **27.73** |
| side_flips_by_class.3_share_pct | 10.09 | 3.96 | **7.03** |
| side_flips_cause.desired_per_player_min | 14.78 | 62.54 | **38.66** |
| side_flips_cause.filter_per_player_min | 18.72 | 12.01 | **15.37** |
| side_flips_cause.limiter_per_player_min | 2.65 | 3.09 | **2.87** |
| side_flips_cause.sampler_per_player_min | 2.48 | 1.16 | **1.82** |
| side_flips_per_player_min | 38.63 | 78.81 | **58.72** |
| side_flips_schmitt_per_player_min | 40.04 | 38.86 | **39.45** |
| side_flips_speed_ge3_per_player_min | 47.46 | 107.7 | **77.60** |
| side_flips_speed_lt3_per_player_min | 16.75 | 12.97 | **14.86** |
| speed_oscillation_pct | 4.44 | 4.60 | **4.52** |
| turn_rate_mean_deg_per_s | 103.3 | 105.8 | **104.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.17 | 0.17 | **0.17** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.00 | 1.00 | **1.00** |
| any.stuck_mean_ticks | 19.33 | 19.33 | **19.33** |
| any.stuck_pairs | 1.33 | 1.33 | **1.33** |
| any.ticks_gt1cm_per_min | 1.00 | 1.00 | **1.00** |
| any.ticks_per_min | 4.87 | 4.87 | **4.87** |
| correction_vel_corrected_p50_mps | 0.68 | 0.59 | **0.63** |
| correction_vel_corrected_p99_mps | 12.12 | 11.82 | **11.97** |
| correction_vel_corrected_pct | 0.20 | 0.17 | **0.19** |
| correction_vel_max_mps | 13.75 | 13.56 | **13.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.16 | 0.13 | **0.15** |
| opponent.depth_max_m | 0.17 | 0.17 | **0.17** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 0.93 | 0.93 | **0.93** |
| opponent.stuck_mean_ticks | 19.33 | 19.33 | **19.33** |
| opponent.stuck_pairs | 1.33 | 1.33 | **1.33** |
| opponent.ticks_gt1cm_per_min | 1.00 | 1.00 | **1.00** |
| opponent.ticks_per_min | 4.77 | 4.77 | **4.77** |
| teammate.depth_max_m | 0 | 0.01 | **0.00** |
| teammate.depth_mean_m | 0 | 0.01 | **0.00** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 231.6 | 231.6 | **231.6** |
| depth.max_cm | 16.95 | 16.95 | **16.95** |
| depth.mean_cm | 1.29 | 1.29 | **1.29** |
| depth.onset_closing_speed_deep_mean_mps | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 4.14 | 4.14 | **4.14** |
| depth.onset_closing_speed_shallow_mean_mps | 4.97 | 4.97 | **4.97** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt5cm_per_10min | 3.00 | 3.00 | **3.00** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 3.00 | 3.00 | **3.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.53 | 37.96 | **39.74** |
| dual_chaser_pct_of_loose | 16.69 | 14.56 | **15.62** |
| dual_chaser_ticks_per_min | 370.1 | 323.1 | **346.6** |
| engagers3_pct_of_carrier_ticks | 0.31 | 0.02 | **0.17** |
| engagers3_ticks_per_min | 2.53 | 0.13 | **1.33** |
| mark_steal_per_defender_min | 0.24 | 0.05 | **0.14** |
| max_simultaneous_chasers | 5 | 4 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9 | 8.33 | **8.67** |
| headers_clear | 3.33 | 1.67 | **2.50** |
| headers_pass | 5.67 | 4.67 | **5.17** |
| headers_shot | 0 | 2 | **1** |
| jumps_gk | 24.33 | 5 | **14.67** |
| jumps_outfield | 22 | 31.33 | **26.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.69 | 19.67 | 31-46 |
| width_m | 18.19 | 17.45 | 35-48 |
| stretch_m | 9.99 | 9.75 | 7-16 |
| nearest_mate_mean_m | 10.99 | 10.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.89 | 4.18 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `1624e3e94274faa1` | |
| 2 | `33a946d2bf22ee77` | |
| 3 | `ca0a8e3024e9e7d9` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.50, shots_total = 28.33, ticks_simulated = 37723

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0 | **0.33** |
| goals | 2.67 | 0 | **1.33** |
| offsides | 1.33 | 0 | **0.67** |
| passes_completed_pct | 80.71 | 75.27 | **77.99** |
| possession_pct | 59.70 | 40.30 | **50** |
| shots | 25.67 | 2.67 | **14.17** |
| shots_on_target | 18.33 | 1.67 | **10** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 25.67 | 2.67 | **14.17** |
| goals_per_shot | 0.12 | 0 | **0.06** |
| mean_distance_m | 17.87 | 18.45 | **18.16** |
| outside_box_pct | 51.45 | 75 | **63.23** |
| penalties | 0 | 0 | **0** |
| per_10min | 25.64 | 2.67 | **14.15** |
| sot_pct | 71.14 | 75 | **73.07** |
| xg | 2.24 | 0.20 | **1.22** |
| xg_per_10min | 2.23 | 0.20 | **1.22** |
| xg_per_shot | 0.09 | 0.07 | **0.08** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.9 | 123.9 | **143.4** |
| clearances_per_10min | 10.00 | 13.65 | **11.82** |
| completion.ground_pct | 88.80 | 85.47 | **87.14** |
| completion.lofted_pct | 52.44 | 22.96 | **37.70** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 92.29 | 86.32 | **89.31** |
| completion_pct | 78.44 | 70.50 | **74.47** |
| forward_share_pct | 49.10 | 62.76 | **55.93** |
| ground_share_pct | 40.32 | 46.90 | **43.61** |
| intercepted_pct | 13.06 | 26.88 | **19.97** |
| lofted_share_pct | 31.42 | 24.95 | **28.18** |
| mean_length_m | 16.51 | 15.99 | **16.25** |
| restart_passes_per_10min | 3.66 | 18.99 | **11.32** |
| switch_share_pct | 0.18 | 0 | **0.09** |
| through_share_pct | 28.26 | 28.14 | **28.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.65 | 21.32 | **24.48** |
| interceptions_per_10min | 33.31 | 21.32 | **27.32** |
| tackle_attempts_per_10min | 16.99 | 4.00 | **10.49** |
| tackle_success_pct | 68.42 | 75 | **71.71** |
| tackles_won_per_10min | 11.66 | 3.33 | **7.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.23 | 0.28 | **0.26** |
| closing_down_median_s | 0.11 | 0.02 | **0.06** |
| closing_down_unpressed_pct | 38.03 | 63.29 | **50.66** |
| pressure_share_pct | 45.94 | 20.47 | **33.20** |
| receptions_per_10min | 134.6 | 186.6 | **160.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.41 | 0 | **3.71** |
| goals_within_10s_per_10min | 1.67 | 0 | **0.83** |
| high_turnovers_won_per_10min | 22.98 | 5.33 | **14.16** |
| shot_pct_of_high_turnovers | 58.74 | 18.52 | **38.63** |
| shots_within_10s_per_10min | 16.32 | 1.33 | **8.82** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0.67 | 0 | **0.33** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0 | **0.33** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.32 | 73.30 | **45.31** |
| controlled_player_episodes_per_10min | 133.9 | 116.9 | **125.4** |
| episodes_per_10min | 202.9 | 202.9 | **202.9** |
| initiated_per_10min | 144.2 | 58.63 | **101.4** |
| off_ball_episodes_per_10min | 112.3 | 112.3 | **112.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 77.32 | **67.83** |
| catches | 1 | 13.67 | **7.33** |
| claims_non_save | 6 | 0.33 | **3.17** |
| dive.count | 2 | 15 | **8.50** |
| dive.down_max_ticks | 24 | 51 | **37.50** |
| dive.down_mean_ticks | 28.62 | 32.14 | **30.38** |
| dive.duration_max_ticks | 32 | 79.33 | **55.67** |
| dive.duration_mean_ticks | 38.62 | 42.83 | **40.73** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 8.76 | **4.38** |
| dive.live_ball_down.airborne_ticks_per_10min | 21 | 103.6 | **62.29** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 21.67 | 106.2 | **63.96** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 5.99 | **3.00** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 28.65 | **15.49** |
| dive.live_ball_down_ticks | 24 | 141 | **82.50** |
| dive.live_ball_down_ticks_per_10min | 24 | 140.9 | **82.44** |
| dive.per_10min | 2 | 14.99 | **8.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.12 | 83.77 | **78.45** |
| excursion_mean_s | 1.18 | 1.33 | **1.26** |
| excursions_gt1s_per_10min | 2.33 | 4.66 | **3.50** |
| gathers | 7 | 14 | **10.50** |
| goals_conceded | 0 | 2.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 2.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.21 | 2.23 | **1.72** |
| hands.hold_mean_s | 1.79 | 1.26 | **1.53** |
| hands.holds | 1 | 14 | **7.50** |
| line_dist_at_conceded_shot_mean_m | 0 | 4.62 | **2.31** |
| line_dist_max_m | 9.19 | 7.41 | **8.30** |
| line_dist_mean_m | 4.49 | 4.37 | **4.43** |
| parries | 0.67 | 3.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.74 | 1.66 | **1.20** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 7.67 | **5.67** |
| rush_per_10min | 3.66 | 7.66 | **5.66** |
| saves | 1.67 | 17.33 | **9.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.34 | 17.01 | **19.18** |
| attacking.anchor_dist_m.forward | 21.30 | 25.02 | **23.16** |
| attacking.anchor_dist_m.goalkeeper | 2.33 | 2.31 | **2.32** |
| attacking.anchor_dist_m.midfielder | 18.02 | 20.19 | **19.11** |
| attacking.anchor_dist_shape_m.defender | 17.53 | 15.20 | **16.36** |
| attacking.anchor_dist_shape_m.forward | 18.49 | 18.60 | **18.55** |
| attacking.anchor_dist_shape_m.midfielder | 13.76 | 13.25 | **13.51** |
| attacking.bbox_area_m2 | 2234.7 | 2009.3 | **2122.0** |
| attacking.bbox_depth_m | 47.85 | 43.29 | **45.57** |
| attacking.bbox_width_m | 45.97 | 44.86 | **45.41** |
| attacking.length_m | 47.85 | 43.29 | **45.57** |
| attacking.nearest_mate_mean_m | 12.96 | 12.14 | **12.55** |
| attacking.nearest_mate_p10_m | 6.69 | 5.03 | **5.86** |
| attacking.pct_of_open_play | 61.41 | 38.59 | **50** |
| attacking.stretch_m | 21.08 | 19.69 | **20.39** |
| attacking.width_m | 45.97 | 44.86 | **45.41** |
| defending.anchor_dist_m.defender | 22.10 | 18.82 | **20.46** |
| defending.anchor_dist_m.forward | 22.38 | 24.71 | **23.54** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.59 | **2.52** |
| defending.anchor_dist_m.midfielder | 17.68 | 18.49 | **18.08** |
| defending.anchor_dist_shape_m.defender | 17.47 | 16.75 | **17.11** |
| defending.anchor_dist_shape_m.forward | 19.08 | 20.56 | **19.82** |
| defending.anchor_dist_shape_m.midfielder | 12.63 | 13.21 | **12.92** |
| defending.bbox_area_m2 | 1838.6 | 1489.2 | **1663.9** |
| defending.bbox_depth_m | 45.79 | 37.56 | **41.68** |
| defending.bbox_width_m | 39.40 | 37.98 | **38.69** |
| defending.length_m | 45.79 | 37.56 | **41.68** |
| defending.line_x_std_m | 6.50 | 4.58 | **5.54** |
| defending.line_x_variance_m2 | 72.66 | 37.26 | **54.96** |
| defending.nearest_mate_mean_m | 11.53 | 10.37 | **10.95** |
| defending.nearest_mate_p10_m | 6.36 | 4.79 | **5.58** |
| defending.pct_of_open_play | 38.59 | 61.41 | **50** |
| defending.pct_outfield_behind_ball | 79.56 | 71.98 | **75.77** |
| defending.stretch_m | 18.91 | 16.26 | **17.59** |
| defending.swarm2_pct | 0.80 | 0.79 | **0.80** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.40 | 37.98 | **38.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.31 | 36.97 | **34.14** |
| counterpress_pct | 68.74 | 53.70 | **61.22** |
| forward_recovery_speed_mps_0_5s | 7.32 | 6.90 | **7.11** |
| forward_sprint_share_0_5s | 73.01 | 65.87 | **69.44** |
| forward_sprint_share_0_5s_7mps | 62.63 | 54.07 | **58.35** |
| forwards_staying_high_mean | 1.16 | 1.44 | **1.30** |
| in_shape_at_turnover_pct | 82.22 | 50.83 | **66.53** |
| mid_recovery_speed_mps_0_5s | 6.48 | 6.40 | **6.44** |
| mid_sprint_share_0_5s | 59.84 | 59.55 | **59.69** |
| mid_sprint_share_0_5s_7mps | 49.82 | 46.30 | **48.06** |
| outfield_stamina_end_permille | 902.4 | 874.6 | **888.5** |
| pct_outfield_behind_ball_at_3s | 82.13 | 67.31 | **74.72** |
| pct_outfield_behind_ball_at_6s | 88.37 | 71.24 | **79.81** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.94 | 37.66 | **25.80** |
| time_to_shape_s | 0.41 | 1.09 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.20 | 46.30 | **31.75** |
| time_to_shape_static_s | 0.34 | 0.50 | **0.42** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.00 | 10.38 | **14.69** |
| cluster_pct | 3.51 | 11.75 | **7.63** |
| depth_m | 45.72 | 41.65 | **43.69** |
| forward_options_mean | 0.68 | 0.67 | **0.68** |
| nearest_option_dist_m | 13.69 | 11.81 | **12.75** |
| open_options_mean | 3.01 | 2.48 | **2.75** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.50 | 52.83 | **63.17** |
| passes_completed_tracked | 128.3 | 78.33 | **103.3** |
| release_pass_completed_pct | 66.67 | 100 | **83.33** |
| releases_per_10min | 1.33 | 0.33 | **0.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.00 | 0.67 | **2.33** |
| ticks_with_le1_option_pct | 25.61 | 43.09 | **34.35** |
| width_m | 44.07 | 44.36 | **44.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.32 | 10.60 | **10.46** |
| accel_gt10_pct | 48.70 | 52.58 | **50.64** |
| accel_mean_mps2 | 10.31 | 10.56 | **10.43** |
| class_time_pct.0 | 7.79 | 5.21 | **6.50** |
| class_time_pct.1 | 2.98 | 3.89 | **3.44** |
| class_time_pct.2 | 67.49 | 75.43 | **71.46** |
| class_time_pct.3 | 21.75 | 15.46 | **18.61** |
| dspeed_max_mps_per_tick | 4.05 | 6.50 | **5.28** |
| heading_change_p95_deg_per_tick_gt3mps | 3.26 | 3.22 | **3.24** |
| heading_change_pct.0_10 | 99.61 | 99.67 | **99.64** |
| heading_change_pct.10_45 | 0.39 | 0.32 | **0.35** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.78 | 10.51 | **13.14** |
| lateral_accel_mean_mps2 | 7.54 | 7.89 | **7.71** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 297.6 | 102.9 | **200.3** |
| side_flips_by_class.0_share_pct | 57.79 | 22.67 | **40.23** |
| side_flips_by_class.1_per_player_min | 109.7 | 47.33 | **78.52** |
| side_flips_by_class.1_share_pct | 8.17 | 7.75 | **7.96** |
| side_flips_by_class.2_per_player_min | 14.61 | 16.94 | **15.77** |
| side_flips_by_class.2_share_pct | 24.57 | 54.01 | **39.29** |
| side_flips_by_class.3_per_player_min | 17.48 | 23.79 | **20.63** |
| side_flips_by_class.3_share_pct | 9.47 | 15.57 | **12.52** |
| side_flips_cause.desired_per_player_min | 27.69 | 6.42 | **17.06** |
| side_flips_cause.filter_per_player_min | 10.51 | 14.83 | **12.67** |
| side_flips_cause.limiter_per_player_min | 1.28 | 1.39 | **1.34** |
| side_flips_cause.sampler_per_player_min | 0.61 | 1.02 | **0.81** |
| side_flips_per_player_min | 40.09 | 23.67 | **31.88** |
| side_flips_schmitt_per_player_min | 32.92 | 34.89 | **33.91** |
| side_flips_speed_ge3_per_player_min | 48.56 | 26.10 | **37.33** |
| side_flips_speed_lt3_per_player_min | 10.93 | 13.83 | **12.38** |
| speed_oscillation_pct | 3.21 | 3.30 | **3.26** |
| turn_rate_mean_deg_per_s | 87.87 | 92.41 | **90.14** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.50 | 1.50 | **1.50** |
| any.stuck_mean_ticks | 30.02 | 30.02 | **30.02** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 5.43 | 5.43 | **5.43** |
| any.ticks_per_min | 22.86 | 22.86 | **22.86** |
| correction_vel_corrected_p50_mps | 1.00 | 1.06 | **1.03** |
| correction_vel_corrected_p99_mps | 8.87 | 11.03 | **9.95** |
| correction_vel_corrected_pct | 0.07 | 0.09 | **0.08** |
| correction_vel_max_mps | 12.81 | 13.16 | **12.99** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
| opponent.depth_max_m | 0.08 | 0.08 | **0.08** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.47 | 1.47 | **1.47** |
| opponent.stuck_mean_ticks | 30.02 | 30.02 | **30.02** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 5.43 | 5.43 | **5.43** |
| opponent.ticks_per_min | 22.83 | 22.83 | **22.83** |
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
| depth.carrier_episode_mean_ticks | 3.67 | 3.67 | **3.67** |
| depth.carrier_ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.carrier_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.jostle_pair_ticks_per_10min | 599.3 | 599.3 | **599.3** |
| depth.max_cm | 7.80 | 7.80 | **7.80** |
| depth.mean_cm | 0.76 | 0.76 | **0.76** |
| depth.onset_closing_speed_deep_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.onset_closing_speed_mean_mps | 2.76 | 2.76 | **2.76** |
| depth.onset_closing_speed_shallow_mean_mps | 2.73 | 2.73 | **2.73** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.51 | 42.89 | **42.20** |
| dual_chaser_pct_of_loose | 12.68 | 14.82 | **13.75** |
| dual_chaser_ticks_per_min | 307.6 | 359.1 | **333.3** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.07 | 0.57 | **0.32** |
| mark_steal_per_defender_min | 0.18 | 0.14 | **0.16** |
| max_simultaneous_chasers | 3.33 | 4 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.67 | 10 | **15.33** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 19 | 8.33 | **13.67** |
| headers_shot | 1.33 | 1 | **1.17** |
| jumps_gk | 3.33 | 12 | **7.67** |
| jumps_outfield | 44.67 | 24.67 | **34.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 45.57 | 41.68 | 31-46 |
| width_m | 45.41 | 38.69 | 35-48 |
| stretch_m | 20.39 (outside) | 17.59 (outside) | 7-16 |
| nearest_mate_mean_m | 12.55 | 10.95 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.58 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs autopilot-professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --away-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `12040ac774c4246a` | |
| 2 | `584fa2c3a3789fb0` | |
| 3 | `bdeafed17933f2cf` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.91, shots_total = 32, ticks_simulated = 37961.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0.33 | 1 | **0.67** |
| passes_completed_pct | 75.28 | 77.38 | **76.33** |
| possession_pct | 40.95 | 59.05 | **50** |
| shots | 5.67 | 26.33 | **16** |
| shots_on_target | 5 | 17 | **11** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 26.33 | **16** |
| goals_per_shot | 0.24 | 0.08 | **0.16** |
| mean_distance_m | 12.33 | 17.10 | **14.71** |
| outside_box_pct | 28.17 | 47.62 | **37.90** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.66 | 26.32 | **15.99** |
| sot_pct | 90.48 | 64.76 | **77.62** |
| xg | 1.15 | 2.62 | **1.89** |
| xg_per_10min | 1.15 | 2.62 | **1.89** |
| xg_per_shot | 0.20 | 0.10 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 113.3 | 150.6 | **131.9** |
| clearances_per_10min | 15.99 | 7.66 | **11.83** |
| completion.ground_pct | 82.65 | 84.99 | **83.82** |
| completion.lofted_pct | 20.86 | 54.65 | **37.76** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 82.61 | 88.32 | **85.47** |
| completion_pct | 72.09 | 76.15 | **74.12** |
| forward_share_pct | 59.20 | 46.42 | **52.81** |
| ground_share_pct | 50.57 | 45.69 | **48.13** |
| intercepted_pct | 26.41 | 17.82 | **22.11** |
| lofted_share_pct | 17.03 | 31.83 | **24.43** |
| mean_length_m | 15.92 | 16.53 | **16.22** |
| restart_passes_per_10min | 21.98 | 6.66 | **14.32** |
| switch_share_pct | 0.29 | 0 | **0.14** |
| through_share_pct | 32.40 | 22.48 | **27.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.65 | 28.32 | **27.48** |
| interceptions_per_10min | 26.65 | 29.98 | **28.32** |
| tackle_attempts_per_10min | 4.33 | 22.32 | **13.33** |
| tackle_success_pct | 79.05 | 69.31 | **74.18** |
| tackles_won_per_10min | 3.00 | 15.66 | **9.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.24 | 0.21 | **0.22** |
| closing_down_median_s | 0.01 | 0.10 | **0.06** |
| closing_down_unpressed_pct | 58.83 | 39.34 | **49.08** |
| pressure_share_pct | 27.44 | 48.77 | **38.10** |
| receptions_per_10min | 177.6 | 133.9 | **155.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 26.98 | 4.89 | **15.94** |
| goals_within_10s_per_10min | 1.33 | 1.33 | **1.33** |
| high_turnovers_won_per_10min | 5.33 | 30.65 | **17.99** |
| shot_pct_of_high_turnovers | 42.86 | 52.90 | **47.88** |
| shots_within_10s_per_10min | 2.33 | 18.66 | **10.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0 | 0.67 | **0.33** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.67 | **0.33** |
| fouls_per_yellow | NaN | 2 | **2** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 61.63 | 19.32 | **40.48** |
| controlled_player_episodes_per_10min | 107.3 | 118.3 | **112.8** |
| episodes_per_10min | 184.9 | 184.9 | **184.9** |
| initiated_per_10min | 57.30 | 127.6 | **92.45** |
| off_ball_episodes_per_10min | 103.9 | 103.9 | **103.9** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 65 | 33.33 | **49.17** |
| catches | 12.67 | 1 | **6.83** |
| claims_non_save | 0.67 | 5.67 | **3.17** |
| dive.count | 15 | 5 | **10** |
| dive.down_max_ticks | 52.33 | 40.67 | **46.50** |
| dive.down_mean_ticks | 25.53 | 25.26 | **25.40** |
| dive.duration_max_ticks | 81 | 57 | **69** |
| dive.duration_mean_ticks | 35.88 | 34.75 | **35.32** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 6.72 | 0 | **3.36** |
| dive.live_ball_down.airborne_ticks_per_10min | 164.9 | 69.29 | **117.1** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 170.9 | 71.63 | **121.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 29.66 | 18.66 | **24.16** |
| dive.live_ball_down_ticks | 205 | 90.33 | **147.7** |
| dive.live_ball_down_ticks_per_10min | 204.9 | 90.29 | **147.6** |
| dive.per_10min | 14.99 | 5.00 | **10.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.48 | 64.84 | **67.16** |
| excursion_mean_s | 1.21 | 1.32 | **1.27** |
| excursions_gt1s_per_10min | 6.00 | 2.66 | **4.33** |
| gathers | 13.33 | 6.67 | **10** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.48 | 1.12 | **1.80** |
| hands.hold_mean_s | 1.11 | 1.32 | **1.22** |
| hands.holds | 13 | 1.33 | **7.17** |
| line_dist_at_conceded_shot_mean_m | 2.67 | 3.58 | **3.12** |
| line_dist_max_m | 8.51 | 10.72 | **9.62** |
| line_dist_mean_m | 4.27 | 4.54 | **4.40** |
| parries | 7.33 | 1.67 | **4.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 2.01 | 1.02 | **1.52** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 9.67 | 4.67 | **7.17** |
| rush_per_10min | 9.66 | 4.66 | **7.16** |
| saves | 20 | 2.67 | **11.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.58 | 23.42 | **20.50** |
| attacking.anchor_dist_m.forward | 25.37 | 23.26 | **24.32** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.36 | **2.31** |
| attacking.anchor_dist_m.midfielder | 20.14 | 18.09 | **19.11** |
| attacking.anchor_dist_shape_m.defender | 16.21 | 17.26 | **16.74** |
| attacking.anchor_dist_shape_m.forward | 16.98 | 20.84 | **18.91** |
| attacking.anchor_dist_shape_m.midfielder | 11.61 | 12.03 | **11.82** |
| attacking.bbox_area_m2 | 1860.3 | 2318.5 | **2089.4** |
| attacking.bbox_depth_m | 42.50 | 48.14 | **45.32** |
| attacking.bbox_width_m | 42.85 | 47.04 | **44.94** |
| attacking.length_m | 42.50 | 48.14 | **45.32** |
| attacking.nearest_mate_mean_m | 11.77 | 13.01 | **12.39** |
| attacking.nearest_mate_p10_m | 5.09 | 6.35 | **5.72** |
| attacking.pct_of_open_play | 39.04 | 60.96 | **50** |
| attacking.stretch_m | 19.17 | 21.29 | **20.23** |
| attacking.width_m | 42.85 | 47.04 | **44.94** |
| defending.anchor_dist_m.defender | 17.71 | 24.86 | **21.29** |
| defending.anchor_dist_m.forward | 26.51 | 23.16 | **24.83** |
| defending.anchor_dist_m.goalkeeper | 2.60 | 2.45 | **2.52** |
| defending.anchor_dist_m.midfielder | 18.39 | 18.38 | **18.38** |
| defending.anchor_dist_shape_m.defender | 17.51 | 17.34 | **17.43** |
| defending.anchor_dist_shape_m.forward | 19.30 | 20.65 | **19.97** |
| defending.anchor_dist_shape_m.midfielder | 12.21 | 10.85 | **11.53** |
| defending.bbox_area_m2 | 1469.4 | 1862.5 | **1665.9** |
| defending.bbox_depth_m | 38.94 | 44.42 | **41.68** |
| defending.bbox_width_m | 36.79 | 40.87 | **38.83** |
| defending.length_m | 38.94 | 44.42 | **41.68** |
| defending.line_x_std_m | 4.58 | 7.49 | **6.04** |
| defending.line_x_variance_m2 | 40.09 | 87.46 | **63.78** |
| defending.nearest_mate_mean_m | 10.39 | 11.42 | **10.90** |
| defending.nearest_mate_p10_m | 4.96 | 5.82 | **5.39** |
| defending.pct_of_open_play | 60.96 | 39.04 | **50** |
| defending.pct_outfield_behind_ball | 72.03 | 75.17 | **73.60** |
| defending.stretch_m | 16.42 | 18.93 | **17.68** |
| defending.swarm2_pct | 0.37 | 0.86 | **0.61** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.79 | 40.87 | **38.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46.97 | 31.65 | **39.31** |
| counterpress_pct | 47.15 | 71.32 | **59.24** |
| forward_recovery_speed_mps_0_5s | 7.11 | 7.32 | **7.22** |
| forward_sprint_share_0_5s | 69.81 | 72.84 | **71.32** |
| forward_sprint_share_0_5s_7mps | 58.84 | 62.58 | **60.71** |
| forwards_staying_high_mean | 1.19 | 1.08 | **1.14** |
| in_shape_at_turnover_pct | 54.19 | 85.75 | **69.97** |
| mid_recovery_speed_mps_0_5s | 6.56 | 6.27 | **6.42** |
| mid_sprint_share_0_5s | 62.09 | 55.66 | **58.87** |
| mid_sprint_share_0_5s_7mps | 49.46 | 44.78 | **47.12** |
| outfield_stamina_end_permille | 895.4 | 907.2 | **901.3** |
| pct_outfield_behind_ball_at_3s | 68.60 | 82.07 | **75.34** |
| pct_outfield_behind_ball_at_6s | 78.35 | 88.69 | **83.52** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 31.83 | 21.23 | **26.53** |
| time_to_shape_s | 1.03 | 0.37 | **0.70** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 43.52 | 21.23 | **32.37** |
| time_to_shape_static_s | 0.71 | 0.33 | **0.52** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 11.53 | 18.13 | **14.83** |
| cluster_pct | 10.84 | 3.98 | **7.41** |
| depth_m | 41.76 | 44.56 | **43.16** |
| forward_options_mean | 0.66 | 0.73 | **0.70** |
| nearest_option_dist_m | 12.21 | 13.56 | **12.89** |
| open_options_mean | 2.42 | 2.89 | **2.66** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.47 | 74.51 | **65.49** |
| passes_completed_tracked | 73.33 | 114.3 | **93.83** |
| release_pass_completed_pct | 11.11 | 100 | **55.56** |
| releases_per_10min | 3.00 | 0.33 | **1.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.67 | 4.00 | **3.33** |
| ticks_with_le1_option_pct | 44.00 | 30.62 | **37.31** |
| width_m | 42.98 | 44.45 | **43.72** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.47 | 10.24 | **10.35** |
| accel_gt10_pct | 50.75 | 48.05 | **49.40** |
| accel_mean_mps2 | 10.40 | 10.23 | **10.32** |
| class_time_pct.0 | 5.32 | 7.73 | **6.53** |
| class_time_pct.1 | 3.83 | 3.39 | **3.61** |
| class_time_pct.2 | 76.42 | 68.46 | **72.44** |
| class_time_pct.3 | 14.43 | 20.42 | **17.42** |
| dspeed_max_mps_per_tick | 6.12 | 3.61 | **4.87** |
| heading_change_p95_deg_per_tick_gt3mps | 3.14 | 3.24 | **3.19** |
| heading_change_pct.0_10 | 99.67 | 99.62 | **99.64** |
| heading_change_pct.10_45 | 0.32 | 0.38 | **0.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.04 | 15.60 | **12.82** |
| lateral_accel_mean_mps2 | 7.70 | 7.59 | **7.64** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.60 | 302.5 | **199.6** |
| side_flips_by_class.0_share_pct | 22.45 | 57.72 | **40.09** |
| side_flips_by_class.1_per_player_min | 39.12 | 119.8 | **79.45** |
| side_flips_by_class.1_share_pct | 6.50 | 10.03 | **8.26** |
| side_flips_by_class.2_per_player_min | 17.16 | 14.44 | **15.80** |
| side_flips_by_class.2_share_pct | 57.34 | 24.42 | **40.88** |
| side_flips_by_class.3_per_player_min | 21.67 | 15.52 | **18.59** |
| side_flips_by_class.3_share_pct | 13.72 | 7.83 | **10.77** |
| side_flips_cause.desired_per_player_min | 6.27 | 28.35 | **17.31** |
| side_flips_cause.filter_per_player_min | 14.11 | 10.09 | **12.10** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.31 | **1.29** |
| side_flips_cause.sampler_per_player_min | 1.22 | 0.76 | **0.99** |
| side_flips_per_player_min | 22.87 | 40.51 | **31.69** |
| side_flips_schmitt_per_player_min | 33.44 | 32.09 | **32.77** |
| side_flips_speed_ge3_per_player_min | 26.10 | 48.86 | **37.48** |
| side_flips_speed_lt3_per_player_min | 11.41 | 11.14 | **11.28** |
| speed_oscillation_pct | 3.29 | 3.19 | **3.24** |
| turn_rate_mean_deg_per_s | 89.11 | 86.17 | **87.64** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.19 | 0.19 | **0.19** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.10 | 2.10 | **2.10** |
| any.stuck_mean_ticks | 25.40 | 25.40 | **25.40** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 4.36 | 4.36 | **4.36** |
| any.ticks_per_min | 23.21 | 23.21 | **23.21** |
| correction_vel_corrected_p50_mps | 0.88 | 0.77 | **0.82** |
| correction_vel_corrected_p99_mps | 12.34 | 9.05 | **10.70** |
| correction_vel_corrected_pct | 0.07 | 0.06 | **0.07** |
| correction_vel_max_mps | 14.00 | 13.09 | **13.54** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.19 | 0.19 | **0.19** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.07 | 2.07 | **2.07** |
| opponent.stuck_mean_ticks | 25.40 | 25.40 | **25.40** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 4.36 | 4.36 | **4.36** |
| opponent.ticks_per_min | 23.21 | 23.21 | **23.21** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2.17 | 2.17 | **2.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.jostle_pair_ticks_per_10min | 665.9 | 665.9 | **665.9** |
| depth.max_cm | 19.32 | 19.32 | **19.32** |
| depth.mean_cm | 0.83 | 0.83 | **0.83** |
| depth.onset_closing_speed_deep_mean_mps | 1.27 | 1.27 | **1.27** |
| depth.onset_closing_speed_mean_mps | 2.74 | 2.74 | **2.74** |
| depth.onset_closing_speed_shallow_mean_mps | 2.88 | 2.88 | **2.88** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.79 | 44.49 | **44.14** |
| dual_chaser_pct_of_loose | 13.69 | 11.32 | **12.50** |
| dual_chaser_ticks_per_min | 323.0 | 267.6 | **295.3** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.27 | 0 | **0.13** |
| mark_steal_per_defender_min | 0.30 | 0.12 | **0.21** |
| max_simultaneous_chasers | 4.67 | 3 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 15.67 | **12.83** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 7.33 | 13.33 | **10.33** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 13.33 | 4.67 | **9** |
| jumps_outfield | 28.33 | 42 | **35.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 45.32 | 41.68 | 31-46 |
| width_m | 44.94 | 38.83 | 35-48 |
| stretch_m | 20.23 (outside) | 17.68 (outside) | 7-16 |
| nearest_mate_mean_m | 12.39 | 10.90 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.72 | 5.39 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9ececbb6df479e94` | |
| 2 | `9cbc79aaf1763056` | |
| 3 | `8b531e6630c796f9` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 94.68, shots_total = 23.33, ticks_simulated = 38024.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 3 | **1.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.11 | 75.72 | **76.91** |
| possession_pct | 64.59 | 35.41 | **50** |
| shots | 16 | 7.33 | **11.67** |
| shots_on_target | 9.33 | 5.33 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 7.33 | **11.67** |
| goals_per_shot | 0.03 | 0.40 | **0.22** |
| mean_distance_m | 18.66 | 11.71 | **15.18** |
| outside_box_pct | 61.89 | 37.50 | **49.69** |
| penalties | 0 | 0 | **0** |
| per_10min | 16 | 7.33 | **11.67** |
| sot_pct | 57.50 | 72.62 | **65.06** |
| xg | 1.27 | 1.69 | **1.48** |
| xg_per_10min | 1.27 | 1.69 | **1.48** |
| xg_per_shot | 0.08 | 0.23 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 194.7 | 114.3 | **154.5** |
| clearances_per_10min | 8 | 10.33 | **9.17** |
| completion.ground_pct | 83.78 | 81.43 | **82.60** |
| completion.lofted_pct | 55.28 | 16.26 | **35.77** |
| completion.switch_pct | 0 | 25 | **12.50** |
| completion.through_pct | 88.54 | 83.43 | **85.99** |
| completion_pct | 77.87 | 69.82 | **73.85** |
| forward_share_pct | 46.11 | 57.55 | **51.83** |
| ground_share_pct | 50.80 | 55.38 | **53.09** |
| intercepted_pct | 13.69 | 26.65 | **20.17** |
| lofted_share_pct | 25.45 | 18.47 | **21.96** |
| mean_length_m | 17.31 | 16.23 | **16.77** |
| restart_passes_per_10min | 7.67 | 18.67 | **13.17** |
| switch_share_pct | 0.19 | 0.97 | **0.58** |
| through_share_pct | 23.75 | 26.15 | **24.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.33 | 26.33 | **24.83** |
| interceptions_per_10min | 30.67 | 26.33 | **28.50** |
| tackle_attempts_per_10min | 19 | 9.67 | **14.33** |
| tackle_success_pct | 67.63 | 72.69 | **70.16** |
| tackles_won_per_10min | 12.67 | 7 | **9.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.18 | 0.24 | **0.21** |
| closing_down_median_s | 0.04 | 0 | **0.02** |
| closing_down_unpressed_pct | 43.26 | 66.89 | **55.07** |
| pressure_share_pct | 41.43 | 19.28 | **30.35** |
| receptions_per_10min | 132.7 | 208.7 | **170.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.08 | 34.29 | **18.18** |
| goals_within_10s_per_10min | 0.33 | 2.67 | **1.50** |
| high_turnovers_won_per_10min | 23.67 | 8.33 | **16** |
| shot_pct_of_high_turnovers | 35.44 | 45.71 | **40.58** |
| shots_within_10s_per_10min | 10 | 3.67 | **6.83** |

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
| carrier_episodes_per_10min | 19 | 54 | **36.50** |
| controlled_player_episodes_per_10min | 115.7 | 108 | **111.8** |
| episodes_per_10min | 194 | 194 | **194** |
| initiated_per_10min | 124.7 | 69.33 | **97** |
| off_ball_episodes_per_10min | 121 | 121 | **121** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 82.87 | **66.44** |
| catches | 1.33 | 8.67 | **5** |
| claims_non_save | 8.33 | 1 | **4.67** |
| dive.count | 7 | 8.33 | **7.67** |
| dive.down_max_ticks | 47 | 57.67 | **52.33** |
| dive.down_mean_ticks | 33.33 | 33.27 | **33.30** |
| dive.duration_max_ticks | 69 | 73.67 | **71.33** |
| dive.duration_mean_ticks | 44.90 | 43.52 | **44.21** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 14.29 | 5.56 | **9.92** |
| dive.live_ball_down.airborne_ticks_per_10min | 72 | 61 | **66.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 73 | 63 | **68** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4 | 10.67 | **7.33** |
| dive.live_ball_down_ticks | 77 | 73.67 | **75.33** |
| dive.live_ball_down_ticks_per_10min | 77 | 73.67 | **75.33** |
| dive.per_10min | 7 | 8.33 | **7.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 88.90 | 81.93 | **85.42** |
| excursion_mean_s | 1.33 | 1.37 | **1.35** |
| excursions_gt1s_per_10min | 3 | 4.33 | **3.67** |
| gathers | 9.67 | 9.67 | **9.67** |
| goals_conceded | 3 | 0.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 0.33 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 2.05 | **1.57** |
| hands.hold_mean_s | 1.45 | 1.01 | **1.23** |
| hands.holds | 1.33 | 9.67 | **5.50** |
| line_dist_at_conceded_shot_mean_m | 3.34 | 1.57 | **2.45** |
| line_dist_max_m | 9.17 | 8.79 | **8.98** |
| line_dist_mean_m | 4.47 | 4.46 | **4.47** |
| parries | 1 | 1.67 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.88 | 1.34 | **1.11** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 6 | **5** |
| rush_per_10min | 4 | 6 | **5** |
| saves | 2.33 | 10.33 | **6.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 22.00 | 16.58 | **19.29** |
| attacking.anchor_dist_m.forward | 19.40 | 22.40 | **20.90** |
| attacking.anchor_dist_m.goalkeeper | 2.36 | 2.27 | **2.31** |
| attacking.anchor_dist_m.midfielder | 17.43 | 17.76 | **17.60** |
| attacking.anchor_dist_shape_m.defender | 18.20 | 14.94 | **16.57** |
| attacking.anchor_dist_shape_m.forward | 16.60 | 16.40 | **16.50** |
| attacking.anchor_dist_shape_m.midfielder | 12.86 | 10.83 | **11.85** |
| attacking.bbox_area_m2 | 2221.9 | 1982.1 | **2102.0** |
| attacking.bbox_depth_m | 47.26 | 43.27 | **45.27** |
| attacking.bbox_width_m | 46.16 | 44.43 | **45.30** |
| attacking.length_m | 47.26 | 43.27 | **45.27** |
| attacking.nearest_mate_mean_m | 12.96 | 12.20 | **12.58** |
| attacking.nearest_mate_p10_m | 6.58 | 5.30 | **5.94** |
| attacking.pct_of_open_play | 64.31 | 35.69 | **50.00** |
| attacking.stretch_m | 20.93 | 19.66 | **20.30** |
| attacking.width_m | 46.16 | 44.43 | **45.30** |
| defending.anchor_dist_m.defender | 21.90 | 18.42 | **20.16** |
| defending.anchor_dist_m.forward | 19.94 | 24.54 | **22.24** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.57 | **2.51** |
| defending.anchor_dist_m.midfielder | 16.32 | 16.49 | **16.40** |
| defending.anchor_dist_shape_m.defender | 17.20 | 16.51 | **16.86** |
| defending.anchor_dist_shape_m.forward | 17.61 | 20.09 | **18.85** |
| defending.anchor_dist_shape_m.midfielder | 11.67 | 10.73 | **11.20** |
| defending.bbox_area_m2 | 1884.1 | 1420.2 | **1652.1** |
| defending.bbox_depth_m | 46.00 | 36.85 | **41.42** |
| defending.bbox_width_m | 40.34 | 37.09 | **38.72** |
| defending.length_m | 46.00 | 36.85 | **41.42** |
| defending.line_x_std_m | 8.00 | 4.49 | **6.25** |
| defending.line_x_variance_m2 | 100.4 | 37.05 | **68.72** |
| defending.nearest_mate_mean_m | 11.71 | 10.16 | **10.93** |
| defending.nearest_mate_p10_m | 6.26 | 4.82 | **5.54** |
| defending.pct_of_open_play | 35.69 | 64.31 | **50.00** |
| defending.pct_outfield_behind_ball | 74.53 | 76.28 | **75.40** |
| defending.stretch_m | 19.26 | 15.81 | **17.53** |
| defending.swarm2_pct | 0.68 | 0.18 | **0.43** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 40.34 | 37.09 | **38.72** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.33 | 39 | **35.67** |
| counterpress_pct | 65.49 | 51.35 | **58.42** |
| forward_recovery_speed_mps_0_5s | 7.43 | 7.02 | **7.23** |
| forward_sprint_share_0_5s | 74.43 | 67.76 | **71.10** |
| forward_sprint_share_0_5s_7mps | 64.81 | 55.88 | **60.35** |
| forwards_staying_high_mean | 1.22 | 1.07 | **1.14** |
| in_shape_at_turnover_pct | 70.03 | 57.12 | **63.58** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.70 | **6.66** |
| mid_sprint_share_0_5s | 62.44 | 64.68 | **63.56** |
| mid_sprint_share_0_5s_7mps | 51.13 | 51.55 | **51.34** |
| outfield_stamina_end_permille | 906.1 | 886.7 | **896.4** |
| pct_outfield_behind_ball_at_3s | 77.78 | 66.89 | **72.33** |
| pct_outfield_behind_ball_at_6s | 82.78 | 84.22 | **83.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 21.93 | 29.87 | **25.90** |
| time_to_shape_s | 0.60 | 0.73 | **0.67** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.73 | 32.45 | **28.09** |
| time_to_shape_static_s | 0.48 | 0.55 | **0.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.10 | 9.29 | **13.20** |
| cluster_pct | 4.52 | 8.57 | **6.54** |
| depth_m | 45.02 | 41.81 | **43.41** |
| forward_options_mean | 0.83 | 0.62 | **0.72** |
| nearest_option_dist_m | 12.99 | 12.11 | **12.55** |
| open_options_mean | 3.25 | 2.68 | **2.96** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 77.80 | 65.00 | **71.40** |
| passes_completed_tracked | 151.3 | 72.33 | **111.8** |
| release_pass_completed_pct | 75 | 0 | **37.50** |
| releases_per_10min | 1 | 0.67 | **0.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.67 | 1 | **1.83** |
| ticks_with_le1_option_pct | 22.80 | 37.04 | **29.92** |
| width_m | 43.81 | 43.87 | **43.84** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.62 | 10.80 | **10.71** |
| accel_gt10_pct | 50.46 | 53.68 | **52.07** |
| accel_mean_mps2 | 10.59 | 10.75 | **10.67** |
| class_time_pct.0 | 7.99 | 5.06 | **6.53** |
| class_time_pct.1 | 2.86 | 4.09 | **3.47** |
| class_time_pct.2 | 67.43 | 76.07 | **71.75** |
| class_time_pct.3 | 21.72 | 14.78 | **18.25** |
| dspeed_max_mps_per_tick | 4.01 | 5.91 | **4.96** |
| heading_change_p95_deg_per_tick_gt3mps | 3.26 | 3.20 | **3.23** |
| heading_change_pct.0_10 | 99.58 | 99.70 | **99.64** |
| heading_change_pct.10_45 | 0.41 | 0.29 | **0.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.84 | 10.58 | **13.71** |
| lateral_accel_mean_mps2 | 7.79 | 8.13 | **7.96** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 283.9 | 97.43 | **190.6** |
| side_flips_by_class.0_share_pct | 55.30 | 20.60 | **37.95** |
| side_flips_by_class.1_per_player_min | 121.7 | 44.34 | **83.03** |
| side_flips_by_class.1_share_pct | 8.51 | 7.58 | **8.04** |
| side_flips_by_class.2_per_player_min | 16.16 | 17.97 | **17.06** |
| side_flips_by_class.2_share_pct | 26.60 | 57.12 | **41.86** |
| side_flips_by_class.3_per_player_min | 18.10 | 23.81 | **20.96** |
| side_flips_by_class.3_share_pct | 9.59 | 14.70 | **12.15** |
| side_flips_cause.desired_per_player_min | 27.56 | 6.10 | **16.83** |
| side_flips_cause.filter_per_player_min | 11.21 | 15.30 | **13.25** |
| side_flips_cause.limiter_per_player_min | 1.39 | 1.47 | **1.43** |
| side_flips_cause.sampler_per_player_min | 0.83 | 1.06 | **0.94** |
| side_flips_per_player_min | 40.99 | 23.92 | **32.46** |
| side_flips_schmitt_per_player_min | 34.64 | 35.12 | **34.88** |
| side_flips_speed_ge3_per_player_min | 49.14 | 26.63 | **37.89** |
| side_flips_speed_lt3_per_player_min | 11.96 | 12.91 | **12.43** |
| speed_oscillation_pct | 3.31 | 3.37 | **3.34** |
| turn_rate_mean_deg_per_s | 89.97 | 92.84 | **91.41** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.17 | 0.17 | **0.17** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.80 | 1.80 | **1.80** |
| any.stuck_mean_ticks | 26.66 | 26.66 | **26.66** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 5.13 | 5.13 | **5.13** |
| any.ticks_per_min | 21.47 | 21.47 | **21.47** |
| correction_vel_corrected_p50_mps | 0.65 | 0.76 | **0.70** |
| correction_vel_corrected_p99_mps | 11.93 | 12.41 | **12.17** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.71 | 13.57 | **13.14** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
| opponent.depth_max_m | 0.17 | 0.17 | **0.17** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.80 | 1.80 | **1.80** |
| opponent.stuck_mean_ticks | 26.66 | 26.66 | **26.66** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 5.13 | 5.13 | **5.13** |
| opponent.ticks_per_min | 21.47 | 21.47 | **21.47** |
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
| depth.carrier_episode_mean_ticks | 7 | 7 | **7** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 579.7 | 579.7 | **579.7** |
| depth.max_cm | 16.65 | 16.65 | **16.65** |
| depth.mean_cm | 0.88 | 0.88 | **0.88** |
| depth.onset_closing_speed_deep_mean_mps | 4.78 | 4.78 | **4.78** |
| depth.onset_closing_speed_mean_mps | 4.38 | 4.38 | **4.38** |
| depth.onset_closing_speed_shallow_mean_mps | 4.17 | 4.17 | **4.17** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.15 | 42.97 | **43.06** |
| dual_chaser_pct_of_loose | 12.10 | 12.05 | **12.08** |
| dual_chaser_ticks_per_min | 301.5 | 299.6 | **300.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.17 | **0.08** |
| mark_steal_per_defender_min | 0.07 | 0.27 | **0.17** |
| max_simultaneous_chasers | 3 | 4.33 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 11.33 | 11.33 | **11.33** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 9.67 | 9 | **9.33** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 5.67 | 6.33 | **6** |
| jumps_outfield | 42.33 | 27.67 | **35** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 45.27 | 41.42 | 31-46 |
| width_m | 45.30 | 38.72 | 35-48 |
| stretch_m | 20.30 (outside) | 17.53 (outside) | 7-16 |
| nearest_mate_mean_m | 12.58 | 10.93 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.94 | 5.54 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs autopilot-world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --away-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ceb994806d972f66` | |
| 2 | `d4ae4e1f7b4f564b` | |
| 3 | `cd19f3619651df90` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.00, shots_total = 27, ticks_simulated = 38716.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 1.67 | **0.83** |
| goals | 3.67 | 1 | **2.33** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 75.48 | 79.76 | **77.62** |
| possession_pct | 34.48 | 65.52 | **50** |
| shots | 6.67 | 20.33 | **13.50** |
| shots_on_target | 6 | 11.67 | **8.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 20.33 | **13.50** |
| goals_per_shot | 0.58 | 0.05 | **0.31** |
| mean_distance_m | 9.32 | 16.80 | **13.06** |
| outside_box_pct | 17.86 | 40.17 | **29.01** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 20.33 | **13.50** |
| sot_pct | 89.17 | 55.68 | **72.42** |
| xg | 1.99 | 1.90 | **1.95** |
| xg_per_10min | 1.99 | 1.90 | **1.95** |
| xg_per_shot | 0.31 | 0.09 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 105.7 | 193.7 | **149.7** |
| clearances_per_10min | 11.67 | 8 | **9.83** |
| completion.ground_pct | 86.13 | 87.53 | **86.83** |
| completion.lofted_pct | 13.86 | 49.56 | **31.71** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 85.56 | 91.20 | **88.38** |
| completion_pct | 72.00 | 77.43 | **74.71** |
| forward_share_pct | 60.78 | 44.81 | **52.80** |
| ground_share_pct | 52.42 | 48.45 | **50.43** |
| intercepted_pct | 25.17 | 13.81 | **19.49** |
| lofted_share_pct | 19.20 | 29.14 | **24.17** |
| mean_length_m | 16.41 | 16.46 | **16.43** |
| restart_passes_per_10min | 23.67 | 10.33 | **17** |
| switch_share_pct | 0.31 | 0.18 | **0.24** |
| through_share_pct | 28.38 | 22.41 | **25.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 22.67 | **22.67** |
| interceptions_per_10min | 26.67 | 26.67 | **26.67** |
| tackle_attempts_per_10min | 12 | 27.33 | **19.67** |
| tackle_success_pct | 82.09 | 81.54 | **81.82** |
| tackles_won_per_10min | 10 | 22 | **16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.27 | 0.17 | **0.22** |
| closing_down_median_s | 0 | 0.06 | **0.03** |
| closing_down_unpressed_pct | 65.17 | 41.44 | **53.31** |
| pressure_share_pct | 20.99 | 39.30 | **30.15** |
| receptions_per_10min | 214.7 | 135 | **174.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 45.45 | 2.82 | **24.14** |
| goals_within_10s_per_10min | 3.67 | 0.67 | **2.17** |
| high_turnovers_won_per_10min | 8.67 | 26 | **17.33** |
| shot_pct_of_high_turnovers | 52.19 | 40.62 | **46.40** |
| shots_within_10s_per_10min | 4.33 | 13.33 | **8.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| fouls | 0 | 1.67 | **0.83** |
| fouls.challenge_per_10min | 0 | 1.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 1.67 | **0.83** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 62.67 | 25.33 | **44** |
| controlled_player_episodes_per_10min | 121 | 124.7 | **122.8** |
| episodes_per_10min | 200 | 200 | **200** |
| initiated_per_10min | 67.67 | 132.3 | **100** |
| off_ball_episodes_per_10min | 112 | 112 | **112** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.96 | 37.50 | **48.23** |
| catches | 7.33 | 1 | **4.17** |
| claims_non_save | 0.33 | 8.33 | **4.33** |
| dive.count | 11.67 | 7.33 | **9.50** |
| dive.down_max_ticks | 54 | 41 | **47.50** |
| dive.down_mean_ticks | 26.85 | 30.59 | **28.72** |
| dive.duration_max_ticks | 82.33 | 63 | **72.67** |
| dive.duration_mean_ticks | 39.06 | 40.45 | **39.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 2.56 | 13.69 | **8.13** |
| dive.live_ball_down.airborne_ticks_per_10min | 124.7 | 76 | **100.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 129.3 | 77 | **103.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 28.33 | 9.67 | **19** |
| dive.live_ball_down_ticks | 157.7 | 86.67 | **122.2** |
| dive.live_ball_down_ticks_per_10min | 157.7 | 86.67 | **122.2** |
| dive.per_10min | 11.67 | 7.33 | **9.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.08 | 79.36 | **76.72** |
| excursion_mean_s | 1.33 | 1.10 | **1.21** |
| excursions_gt1s_per_10min | 4.67 | 1 | **2.83** |
| gathers | 7.67 | 9.33 | **8.50** |
| goals_conceded | 1 | 3.67 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 3.33 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.19 | 0.95 | **1.57** |
| hands.hold_mean_s | 1.13 | 1.23 | **1.18** |
| hands.holds | 7.67 | 1.67 | **4.67** |
| line_dist_at_conceded_shot_mean_m | 3.21 | 3.50 | **3.36** |
| line_dist_max_m | 10.26 | 7.60 | **8.93** |
| line_dist_mean_m | 4.32 | 4.44 | **4.38** |
| parries | 5.33 | 0.67 | **3** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.57 | 0.34 | **0.95** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.67 | 1.67 | **4.17** |
| rush_per_10min | 6.67 | 1.67 | **4.17** |
| saves | 12.67 | 1.67 | **7.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.86 | 21.30 | **19.08** |
| attacking.anchor_dist_m.forward | 27.61 | 21.37 | **24.49** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 19.70 | 17.98 | **18.84** |
| attacking.anchor_dist_shape_m.defender | 15.79 | 15.55 | **15.67** |
| attacking.anchor_dist_shape_m.forward | 18.77 | 18.86 | **18.82** |
| attacking.anchor_dist_shape_m.midfielder | 11.17 | 12.07 | **11.62** |
| attacking.bbox_area_m2 | 1815.2 | 2356.5 | **2085.9** |
| attacking.bbox_depth_m | 41.52 | 48.07 | **44.79** |
| attacking.bbox_width_m | 42.76 | 47.75 | **45.25** |
| attacking.length_m | 41.52 | 48.07 | **44.79** |
| attacking.nearest_mate_mean_m | 11.40 | 13.21 | **12.30** |
| attacking.nearest_mate_p10_m | 4.90 | 6.20 | **5.55** |
| attacking.pct_of_open_play | 34.60 | 65.40 | **50** |
| attacking.stretch_m | 18.73 | 21.45 | **20.09** |
| attacking.width_m | 42.76 | 47.75 | **45.25** |
| defending.anchor_dist_m.defender | 16.92 | 24.07 | **20.49** |
| defending.anchor_dist_m.forward | 27.43 | 20.91 | **24.17** |
| defending.anchor_dist_m.goalkeeper | 2.59 | 2.45 | **2.52** |
| defending.anchor_dist_m.midfielder | 17.10 | 18.92 | **18.01** |
| defending.anchor_dist_shape_m.defender | 16.92 | 15.48 | **16.20** |
| defending.anchor_dist_shape_m.forward | 20.73 | 18.64 | **19.68** |
| defending.anchor_dist_shape_m.midfielder | 11.14 | 11.03 | **11.09** |
| defending.bbox_area_m2 | 1377.9 | 1956.9 | **1667.4** |
| defending.bbox_depth_m | 37.69 | 45.21 | **41.45** |
| defending.bbox_width_m | 35.79 | 42.22 | **39.00** |
| defending.length_m | 37.69 | 45.21 | **41.45** |
| defending.line_x_std_m | 4.03 | 8.07 | **6.05** |
| defending.line_x_variance_m2 | 33.73 | 98.81 | **66.27** |
| defending.nearest_mate_mean_m | 9.92 | 11.68 | **10.80** |
| defending.nearest_mate_p10_m | 4.91 | 6.03 | **5.47** |
| defending.pct_of_open_play | 65.40 | 34.60 | **50** |
| defending.pct_outfield_behind_ball | 76.78 | 73.53 | **75.16** |
| defending.stretch_m | 15.97 | 19.19 | **17.58** |
| defending.swarm2_pct | 0.25 | 1.28 | **0.76** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.79 | 42.22 | **39.00** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42 | 32 | **37** |
| counterpress_pct | 48.97 | 66.20 | **57.58** |
| forward_recovery_speed_mps_0_5s | 6.81 | 7.17 | **6.99** |
| forward_sprint_share_0_5s | 64.75 | 70.31 | **67.53** |
| forward_sprint_share_0_5s_7mps | 52.31 | 60.16 | **56.24** |
| forwards_staying_high_mean | 1.21 | 1.58 | **1.39** |
| in_shape_at_turnover_pct | 55.46 | 85.41 | **70.44** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.39 | **6.36** |
| mid_sprint_share_0_5s | 58.63 | 58.33 | **58.48** |
| mid_sprint_share_0_5s_7mps | 45.79 | 46.84 | **46.31** |
| outfield_stamina_end_permille | 908 | 922.8 | **915.4** |
| pct_outfield_behind_ball_at_3s | 73.40 | 76.03 | **74.71** |
| pct_outfield_behind_ball_at_6s | 78.08 | 73.61 | **75.84** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 28.18 | 32.27 | **30.22** |
| time_to_shape_s | 1.01 | 0.31 | **0.66** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 38.67 | 33.94 | **36.31** |
| time_to_shape_static_s | 0.74 | 0.20 | **0.47** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 9.29 | 16.41 | **12.85** |
| cluster_pct | 10.58 | 4.09 | **7.34** |
| depth_m | 40.32 | 44.84 | **42.58** |
| forward_options_mean | 0.68 | 0.80 | **0.74** |
| nearest_option_dist_m | 12.00 | 13.08 | **12.54** |
| open_options_mean | 2.94 | 3.15 | **3.04** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.28 | 79.06 | **68.67** |
| passes_completed_tracked | 71 | 150.3 | **110.7** |
| release_pass_completed_pct | 0 | 100 | **50** |
| releases_per_10min | 0.67 | 0.33 | **0.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 2.67 | **3** |
| ticks_with_le1_option_pct | 36.42 | 25.15 | **30.79** |
| width_m | 42.61 | 45.47 | **44.04** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.78 | 10.61 | **10.70** |
| accel_gt10_pct | 52.60 | 49.68 | **51.14** |
| accel_mean_mps2 | 10.72 | 10.58 | **10.65** |
| class_time_pct.0 | 5.00 | 8.02 | **6.51** |
| class_time_pct.1 | 4.07 | 2.90 | **3.49** |
| class_time_pct.2 | 76.84 | 67.46 | **72.15** |
| class_time_pct.3 | 14.08 | 21.62 | **17.85** |
| dspeed_max_mps_per_tick | 5.63 | 4.38 | **5.01** |
| heading_change_p95_deg_per_tick_gt3mps | 3.18 | 3.27 | **3.23** |
| heading_change_pct.0_10 | 99.64 | 99.55 | **99.60** |
| heading_change_pct.10_45 | 0.34 | 0.45 | **0.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.40 | 16.16 | **13.28** |
| lateral_accel_mean_mps2 | 7.92 | 7.73 | **7.82** |
| reversals_per_player_min | 0.02 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.97 | 283.8 | **188.9** |
| side_flips_by_class.0_share_pct | 20.29 | 56.48 | **38.38** |
| side_flips_by_class.1_per_player_min | 46.16 | 126.7 | **86.44** |
| side_flips_by_class.1_share_pct | 8.11 | 9.09 | **8.60** |
| side_flips_by_class.2_per_player_min | 17.33 | 15.37 | **16.35** |
| side_flips_by_class.2_share_pct | 57.51 | 25.69 | **41.60** |
| side_flips_by_class.3_per_player_min | 23.18 | 16.40 | **19.79** |
| side_flips_by_class.3_share_pct | 14.09 | 8.75 | **11.42** |
| side_flips_cause.desired_per_player_min | 5.78 | 27.54 | **16.66** |
| side_flips_cause.filter_per_player_min | 14.94 | 10.75 | **12.84** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.25 | **1.26** |
| side_flips_cause.sampler_per_player_min | 1.18 | 0.78 | **0.98** |
| side_flips_per_player_min | 23.16 | 40.32 | **31.74** |
| side_flips_schmitt_per_player_min | 33.95 | 32.34 | **33.14** |
| side_flips_speed_ge3_per_player_min | 26.53 | 49.20 | **37.87** |
| side_flips_speed_lt3_per_player_min | 11.89 | 11.27 | **11.58** |
| speed_oscillation_pct | 3.36 | 3.25 | **3.30** |
| turn_rate_mean_deg_per_s | 92.34 | 89.23 | **90.78** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.77 | 1.77 | **1.77** |
| any.stuck_mean_ticks | 47.54 | 47.54 | **47.54** |
| any.stuck_pairs | 5 | 5 | **5** |
| any.ticks_gt1cm_per_min | 4.60 | 4.60 | **4.60** |
| any.ticks_per_min | 19.57 | 19.57 | **19.57** |
| correction_vel_corrected_p50_mps | 0.81 | 0.66 | **0.73** |
| correction_vel_corrected_p99_mps | 12.42 | 12.71 | **12.56** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.89 | 13.63 | **13.76** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.05 | 0.05 | **0.05** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.73 | 1.73 | **1.73** |
| opponent.stuck_mean_ticks | 47.54 | 47.54 | **47.54** |
| opponent.stuck_pairs | 5 | 5 | **5** |
| opponent.ticks_gt1cm_per_min | 4.57 | 4.57 | **4.57** |
| opponent.ticks_per_min | 19.50 | 19.50 | **19.50** |
| teammate.depth_max_m | 0 | 0.00 | **0.00** |
| teammate.depth_mean_m | 0 | 0.00 | **0.00** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.07 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 555.7 | 555.7 | **555.7** |
| depth.max_cm | 5.41 | 5.41 | **5.41** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_deep_mean_mps | 0.82 | 0.82 | **0.82** |
| depth.onset_closing_speed_mean_mps | 2.96 | 2.96 | **2.96** |
| depth.onset_closing_speed_shallow_mean_mps | 3.11 | 3.11 | **3.11** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.65 | 43.40 | **42.52** |
| dual_chaser_pct_of_loose | 12.27 | 12.72 | **12.49** |
| dual_chaser_ticks_per_min | 303.5 | 315.5 | **309.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.15 | 0.16 | **0.15** |
| max_simultaneous_chasers | 5 | 3.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 18.33 | **13.50** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 6 | 15.33 | **10.67** |
| headers_shot | 1.67 | 2.67 | **2.17** |
| jumps_gk | 9.33 | 6 | **7.67** |
| jumps_outfield | 28 | 48 | **38** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 44.79 | 41.45 | 31-46 |
| width_m | 45.25 | 39.00 | 35-48 |
| stretch_m | 20.09 (outside) | 17.58 (outside) | 7-16 |
| nearest_mate_mean_m | 12.30 | 10.80 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.55 | 5.47 | none published (in-possession mean near 9-10 m, estimate) |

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

