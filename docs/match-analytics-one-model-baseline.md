# Match analytics

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 8.33 | 6.33 | **1.32** | 1.32 | n/a |
| match.shots_on_target | 4 | 4 | **1** | 1 | n/a |
| match.goals | 2.33 | 2 | **1.17** | 1.17 | n/a |
| shot.xg | 1.87 | 1.44 | **1.30** | 1.30 | n/a |
| match.possession_pct | 52.01 | 47.99 | **1.08** | 1.08 | n/a |
| def.tackles_won_per_10min | 13.32 | 12.33 | **1.08** | 1.08 | n/a |
| ref.fouls_per_10min | 1.33 | 2.00 | **0.67** | 0.67 | n/a |
| def.interceptions_per_10min | 34.65 | 36.98 | **0.94** | 0.94 | n/a |
| contact.initiated_per_10min | 71.96 | 73.96 | **0.97** | 0.97 | n/a |
| contact.carrier_episodes_per_10min | 17.99 | 16.66 | **1.08** | 1.08 | n/a |
| contact.controlled_player_episodes_per_10min | 102.9 | 103.6 | **0.99** | 0.99 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 8.67 | 16.67 | **0.52** | 0.52 | n/a |
| match.shots_on_target | 4.33 | 9.33 | **0.46** | 0.46 | n/a |
| match.goals | 2 | 4.67 | **0.43** | 0.43 | n/a |
| shot.xg | 1.86 | 3.53 | **0.53** | 0.53 | n/a |
| match.possession_pct | 47.85 | 52.15 | **0.92** | 0.92 | n/a |
| def.tackles_won_per_10min | 18.33 | 24.66 | **0.74** | 0.74 | n/a |
| ref.fouls_per_10min | 0.33 | 2.67 | **0.13** | 0.13 | n/a |
| def.interceptions_per_10min | 19.66 | 17.66 | **1.11** | 1.11 | n/a |
| contact.initiated_per_10min | 65.65 | 64.99 | **1.01** | 1.01 | n/a |
| contact.carrier_episodes_per_10min | 18.00 | 24.99 | **0.72** | 0.72 | n/a |
| contact.controlled_player_episodes_per_10min | 79.98 | 87.32 | **0.92** | 0.92 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 10.33 / 12 | 65.99 **high** / 41.61 | 1 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 85.04 / 86.98 |
| 5v5_professional_vs_professional_10min_3x1 | 23 **high** / 19.67 **high** | 48.01 / 60.41 **high** | 0.33 / 2.33 **high** | 0 **low** / 0 **low** | 0 / 0 | 87.79 / 85.35 |
| 11v11_professional_vs_professional_10min_3x1 | 8.67 **high** / 7 | 44.44 **low** / 45.56 | 1.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 74.77 **low** / 73.64 **low** |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 8.67 / 16.67 **high** | 48.02 / 57.51 **high** | 0.33 / 2.67 **high** | 0 **low** / 1 **high** | 0 / 0 | 87.00 / 85.05 |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 8.33 **high** / 6.33 | 49.64 / 63.49 **high** | 1.33 / 2 | 0.33 / 0 **low** | 0 / 0 | 75.63 **low** / 75.30 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a6750cf3e5745371` | |
| 2 | `43bc111f33304784` | |
| 3 | `423d7d96091e3044` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.67, shots_total = 22.33, ticks_simulated = 38454.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 3 | 2 | **2.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 85.13 | 86.92 | **86.02** |
| possession_pct | 49.44 | 50.56 | **50** |
| shots | 10.33 | 12 | **11.17** |
| shots_on_target | 6.67 | 5 | **5.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 12 | **11.17** |
| goals_per_shot | 0.31 | 0.16 | **0.23** |
| mean_distance_m | 10.08 | 10.11 | **10.10** |
| outside_box_pct | 16.50 | 19.06 | **17.78** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 12.00 | **11.16** |
| sot_pct | 65.99 | 41.61 | **53.80** |
| xg | 2.22 | 2.51 | **2.37** |
| xg_per_10min | 2.22 | 2.51 | **2.36** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 202.3 | 214.9 | **208.6** |
| clearances_per_10min | 2.00 | 2.33 | **2.17** |
| completion.ground_pct | 89.39 | 90.40 | **89.90** |
| completion.lofted_pct | 33.86 | 53.17 | **43.52** |
| completion.switch_pct | 42.22 | 33.33 | **37.78** |
| completion.through_pct | 83.04 | 84.74 | **83.89** |
| completion_pct | 85.04 | 86.98 | **86.01** |
| forward_share_pct | 51.89 | 49.90 | **50.89** |
| ground_share_pct | 59.13 | 57.12 | **58.13** |
| intercepted_pct | 10.84 | 9.17 | **10.01** |
| lofted_share_pct | 3.79 | 3.27 | **3.53** |
| mean_length_m | 12.22 | 12.12 | **12.17** |
| restart_passes_per_10min | 14.33 | 11.66 | **13.00** |
| switch_share_pct | 1.48 | 1.09 | **1.29** |
| through_share_pct | 37.08 | 39.60 | **38.34** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 18.66 | **18.49** |
| interceptions_per_10min | 19.66 | 21.99 | **20.83** |
| tackle_attempts_per_10min | 36.65 | 40.98 | **38.82** |
| tackle_success_pct | 63.63 | 65.99 | **64.81** |
| tackles_won_per_10min | 23.33 | 26.66 | **24.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.35 | **0.33** |
| closing_down_median_s | 0.06 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 46.18 | 47.08 | **46.63** |
| pressure_share_pct | 29.93 | 31.23 | **30.58** |
| receptions_per_10min | 243.9 | 230.9 | **237.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.44 | 2.78 | **5.61** |
| goals_within_10s_per_10min | 1 | 0.33 | **0.67** |
| high_turnovers_won_per_10min | 10.33 | 14.33 | **12.33** |
| shot_pct_of_high_turnovers | 21.79 | 40.35 | **31.07** |
| shots_within_10s_per_10min | 2.33 | 5.33 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 1.00 | 1 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.17** |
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
| carrier_episodes_per_10min | 23.33 | 25.66 | **24.49** |
| controlled_player_episodes_per_10min | 85.64 | 83.97 | **84.80** |
| episodes_per_10min | 137.0 | 137.0 | **137.0** |
| initiated_per_10min | 67.64 | 69.31 | **68.48** |
| off_ball_episodes_per_10min | 87.97 | 87.97 | **87.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.29 | 33.33 | **43.81** |
| catches | 2.33 | 1.67 | **2** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 7.33 | 7.67 | **7.50** |
| dive.down_max_ticks | 55 | 50.67 | **52.83** |
| dive.down_mean_ticks | 20.69 | 20.15 | **20.42** |
| dive.duration_max_ticks | 86.67 | 76.67 | **81.67** |
| dive.duration_mean_ticks | 35.86 | 30.72 | **33.29** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.67 | **0.67** |
| dive.in_goal_scored_pct | 15.28 | 19.52 | **17.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 76.30 | 77.98 | **77.14** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 85.30 | 86.64 | **85.97** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.67 | 3.67 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.00 | 8.00 | **8.00** |
| dive.live_ball_down_ticks | 94 | 98.33 | **96.17** |
| dive.live_ball_down_ticks_per_10min | 93.96 | 98.30 | **96.13** |
| dive.per_10min | 7.33 | 7.66 | **7.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.53 | 61.56 | **67.54** |
| excursion_mean_s | 0 | 0.52 | **0.26** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 2.67 | 2.67 | **2.67** |
| goals_conceded | 2 | 3 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.99 | 1.01 | **1.50** |
| hands.hold_mean_s | 1.62 | 1.37 | **1.50** |
| hands.holds | 2.67 | 2 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.75 | 3.24 | **3.50** |
| line_dist_max_m | 5.38 | 7.57 | **6.47** |
| line_dist_mean_m | 3.07 | 3.11 | **3.09** |
| parries | 2.33 | 3.33 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.14 | **0.07** |
| pct_outside_box | 0 | 0.00 | **0.00** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1 | **0.50** |
| saves | 5 | 5.33 | **5.17** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.29 | 9.55 | **9.42** |
| attacking.anchor_dist_m.forward | 13.09 | 12.54 | **12.81** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.15 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.25 | 16.88 | **16.07** |
| attacking.anchor_dist_shape_m.defender | 6.22 | 6.00 | **6.11** |
| attacking.anchor_dist_shape_m.forward | 9.99 | 9.97 | **9.98** |
| attacking.anchor_dist_shape_m.midfielder | 9.94 | 11.54 | **10.74** |
| attacking.bbox_area_m2 | 318.6 | 326.3 | **322.4** |
| attacking.bbox_depth_m | 18.65 | 18.86 | **18.76** |
| attacking.bbox_width_m | 16.65 | 16.72 | **16.69** |
| attacking.length_m | 18.65 | 18.86 | **18.76** |
| attacking.nearest_mate_mean_m | 10.37 | 10.41 | **10.39** |
| attacking.nearest_mate_p10_m | 3.97 | 3.87 | **3.92** |
| attacking.pct_of_open_play | 48.42 | 51.58 | **50** |
| attacking.stretch_m | 9.24 | 9.31 | **9.28** |
| attacking.width_m | 16.65 | 16.72 | **16.69** |
| defending.anchor_dist_m.defender | 8.65 | 8.68 | **8.66** |
| defending.anchor_dist_m.forward | 15.17 | 14.41 | **14.79** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.36 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.43 | 15.49 | **14.96** |
| defending.anchor_dist_shape_m.defender | 8.53 | 8.20 | **8.36** |
| defending.anchor_dist_shape_m.forward | 9.59 | 9.48 | **9.54** |
| defending.anchor_dist_shape_m.midfielder | 9.03 | 10.74 | **9.89** |
| defending.bbox_area_m2 | 262.0 | 270.3 | **266.2** |
| defending.bbox_depth_m | 15.53 | 16.07 | **15.80** |
| defending.bbox_width_m | 16.09 | 16.14 | **16.11** |
| defending.length_m | 15.53 | 16.07 | **15.80** |
| defending.line_x_std_m | 4.30 | 4.53 | **4.42** |
| defending.line_x_variance_m2 | 29.37 | 31.71 | **30.54** |
| defending.nearest_mate_mean_m | 9.45 | 9.63 | **9.54** |
| defending.nearest_mate_p10_m | 3.91 | 3.70 | **3.80** |
| defending.pct_of_open_play | 51.58 | 48.42 | **50** |
| defending.pct_outfield_behind_ball | 63.13 | 65.88 | **64.50** |
| defending.stretch_m | 8.18 | 8.34 | **8.26** |
| defending.swarm2_pct | 2.27 | 2.31 | **2.29** |
| defending.swarm3_pct | 0.01 | 0 | **0.00** |
| defending.width_m | 16.09 | 16.14 | **16.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.32 | 42.65 | **42.48** |
| counterpress_pct | 48.73 | 54.75 | **51.74** |
| forward_recovery_speed_mps_0_5s | 6.36 | 6.41 | **6.39** |
| forward_sprint_share_0_5s | 55.65 | 58.58 | **57.11** |
| forward_sprint_share_0_5s_7mps | 44.81 | 45.34 | **45.08** |
| forwards_staying_high_mean | 0.87 | 0.96 | **0.91** |
| in_shape_at_turnover_pct | 41.69 | 41.81 | **41.75** |
| mid_recovery_speed_mps_0_5s | 6.49 | 6.57 | **6.53** |
| mid_sprint_share_0_5s | 58.69 | 59.68 | **59.19** |
| mid_sprint_share_0_5s_7mps | 49.54 | 50.17 | **49.85** |
| outfield_stamina_end_permille | 992.8 | 983.2 | **988** |
| pct_outfield_behind_ball_at_3s | 56.58 | 65.17 | **60.88** |
| pct_outfield_behind_ball_at_6s | 67.89 | 63.06 | **65.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.28 | 19.48 | **17.88** |
| time_to_shape_s | 0.83 | 1.01 | **0.92** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.22 | 34.20 | **32.71** |
| time_to_shape_static_s | 1.10 | 0.99 | **1.05** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.30 | 22.08 | **21.69** |
| cluster_pct | 3.97 | 4.44 | **4.20** |
| depth_m | 18.77 | 18.98 | **18.88** |
| forward_options_mean | 0.23 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.52 | 12.46 | **12.49** |
| open_options_mean | 1.25 | 1.27 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.70 | 62.37 | **63.54** |
| passes_completed_tracked | 169 | 184 | **176.5** |
| release_pass_completed_pct | 59.82 | 67.43 | **63.63** |
| releases_per_10min | 32.65 | 40.65 | **36.65** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 10.00 | **7.17** |
| ticks_with_le1_option_pct | 56.82 | 55.56 | **56.19** |
| width_m | 16.64 | 16.77 | **16.70** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.96 | 13.88 | **13.92** |
| accel_gt10_pct | 53.92 | 53.06 | **53.49** |
| accel_mean_mps2 | 13.83 | 13.75 | **13.79** |
| class_time_pct.0 | 12.73 | 12.86 | **12.80** |
| class_time_pct.1 | 9.10 | 8.66 | **8.88** |
| class_time_pct.2 | 59.65 | 59.49 | **59.57** |
| class_time_pct.3 | 18.52 | 18.99 | **18.76** |
| dspeed_max_mps_per_tick | 6.49 | 6.68 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.76 | 4.75 | **4.75** |
| heading_change_pct.0_10 | 97.86 | 97.92 | **97.89** |
| heading_change_pct.10_45 | 2.13 | 2.07 | **2.10** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.20 | 15.99 | **15.59** |
| lateral_accel_mean_mps2 | 9.39 | 9.49 | **9.44** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 104.4 | 114.8 | **109.6** |
| side_flips_by_class.0_share_pct | 37.41 | 40.42 | **38.91** |
| side_flips_by_class.1_per_player_min | 37.62 | 37.00 | **37.31** |
| side_flips_by_class.1_share_pct | 9.62 | 8.76 | **9.19** |
| side_flips_by_class.2_per_player_min | 24.60 | 24.39 | **24.50** |
| side_flips_by_class.2_share_pct | 41.32 | 39.76 | **40.54** |
| side_flips_by_class.3_per_player_min | 22.31 | 21.16 | **21.74** |
| side_flips_by_class.3_share_pct | 11.66 | 11.05 | **11.36** |
| side_flips_cause.desired_per_player_min | 15.18 | 16.19 | **15.68** |
| side_flips_cause.filter_per_player_min | 16.49 | 16.09 | **16.29** |
| side_flips_cause.limiter_per_player_min | 1.35 | 1.69 | **1.52** |
| side_flips_cause.sampler_per_player_min | 2.49 | 2.53 | **2.51** |
| side_flips_per_player_min | 35.51 | 36.50 | **36.01** |
| side_flips_schmitt_per_player_min | 47.60 | 47.76 | **47.68** |
| side_flips_speed_ge3_per_player_min | 44.15 | 45.74 | **44.94** |
| side_flips_speed_lt3_per_player_min | 15.06 | 14.96 | **15.01** |
| speed_oscillation_pct | 5.05 | 5.09 | **5.07** |
| turn_rate_mean_deg_per_s | 117.6 | 116.3 | **117.0** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.41 | **0.40** |
| correction_vel_corrected_p99_mps | 12.36 | 12.94 | **12.65** |
| correction_vel_corrected_pct | 0.12 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.84 | 13.49 | **13.66** |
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
| cruise_over72_pct | 37.54 | 36.34 | **36.94** |
| dual_chaser_pct_of_loose | 20.21 | 21.13 | **20.67** |
| dual_chaser_ticks_per_min | 403.4 | 422.2 | **412.8** |
| engagers3_pct_of_carrier_ticks | 0.31 | 0.65 | **0.48** |
| engagers3_ticks_per_min | 2.53 | 5.13 | **3.83** |
| mark_steal_per_defender_min | 0 | 0.15 | **0.08** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 5 | **5.17** |
| headers_clear | 1.67 | 0.67 | **1.17** |
| headers_pass | 1.67 | 2 | **1.83** |
| headers_shot | 2 | 2.33 | **2.17** |
| jumps_gk | 7.67 | 5.67 | **6.67** |
| jumps_outfield | 11 | 10.33 | **10.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.76 | 15.80 | 31-46 |
| width_m | 16.69 | 16.11 | 35-48 |
| stretch_m | 9.28 | 8.26 | 7-16 |
| nearest_mate_mean_m | 10.39 | 9.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.92 | 3.80 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8ef5d94389673366` | |
| 2 | `0826c191a5279bc9` | |
| 3 | `680712e704f1b8bc` | |

Match meta (mean over seeds): goals_total = 6.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.33, shots_total = 42.67, ticks_simulated = 39068

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2.33 | **1.33** |
| goals | 3 | 3.67 | **3.33** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 88.60 | 85.86 | **87.23** |
| possession_pct | 50.01 | 49.99 | **50** |
| shots | 23 | 19.67 | **21.33** |
| shots_on_target | 11 | 12 | **11.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23 | 19.67 | **21.33** |
| goals_per_shot | 0.13 | 0.19 | **0.16** |
| mean_distance_m | 10.50 | 9.96 | **10.23** |
| outside_box_pct | 29.97 | 25.34 | **27.65** |
| penalties | 0 | 0 | **0** |
| per_10min | 22.97 | 19.65 | **21.31** |
| sot_pct | 48.01 | 60.41 | **54.21** |
| xg | 4.50 | 4.31 | **4.40** |
| xg_per_10min | 4.50 | 4.30 | **4.40** |
| xg_per_shot | 0.20 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 169.1 | 182.7 | **175.9** |
| clearances_per_10min | 3.33 | 1.67 | **2.50** |
| completion.ground_pct | 93.23 | 93.72 | **93.48** |
| completion.lofted_pct | 55.83 | 51.99 | **53.91** |
| completion.switch_pct | 16.67 | 77.78 | **47.22** |
| completion.through_pct | 81.31 | 76.95 | **79.13** |
| completion_pct | 87.79 | 85.35 | **86.57** |
| forward_share_pct | 58.93 | 57.44 | **58.19** |
| ground_share_pct | 60.33 | 56.81 | **58.57** |
| intercepted_pct | 10.85 | 12.48 | **11.66** |
| lofted_share_pct | 3.58 | 4.96 | **4.27** |
| mean_length_m | 12.22 | 12.94 | **12.58** |
| restart_passes_per_10min | 15.32 | 12.32 | **13.82** |
| switch_share_pct | 1.60 | 2.38 | **1.99** |
| through_share_pct | 36.09 | 38.23 | **37.16** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.30 | 17.97 | **20.14** |
| interceptions_per_10min | 22.63 | 18.31 | **20.47** |
| tackle_attempts_per_10min | 27.30 | 32.63 | **29.96** |
| tackle_success_pct | 60.20 | 60.00 | **60.10** |
| tackles_won_per_10min | 16.31 | 19.64 | **17.98** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.31 | **0.29** |
| closing_down_median_s | 0.05 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 45.83 | 43.02 | **44.43** |
| pressure_share_pct | 35.59 | 38.74 | **37.16** |
| receptions_per_10min | 212.0 | 205.7 | **208.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.89 | 6.07 | **7.98** |
| goals_within_10s_per_10min | 1.33 | 1.00 | **1.17** |
| high_turnovers_won_per_10min | 11.99 | 15.32 | **13.65** |
| shot_pct_of_high_turnovers | 64.16 | 51.04 | **57.60** |
| shots_within_10s_per_10min | 7.99 | 9.66 | **8.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2.33 | **1.33** |
| fouls.challenge_per_10min | 0 | 1.66 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2.33 | **1.33** |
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
| carrier_episodes_per_10min | 20.30 | 15.97 | **18.14** |
| controlled_player_episodes_per_10min | 64.56 | 66.89 | **65.73** |
| episodes_per_10min | 99.84 | 99.84 | **99.84** |
| initiated_per_10min | 46.59 | 53.24 | **49.92** |
| off_ball_episodes_per_10min | 63.56 | 63.56 | **63.56** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 32.84 | 34.68 | **33.76** |
| catches | 3.33 | 4 | **3.67** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 13 | 14 | **13.50** |
| dive.down_max_ticks | 35 | 35.67 | **35.33** |
| dive.down_mean_ticks | 15.11 | 15.32 | **15.22** |
| dive.duration_max_ticks | 47.67 | 54 | **50.83** |
| dive.duration_mean_ticks | 24.71 | 25.26 | **24.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 14.21 | 7.69 | **10.95** |
| dive.live_ball_down.airborne_ticks_per_10min | 140.2 | 161.5 | **150.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 168.5 | 200.4 | **184.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 42.61 | 28.30 | **35.46** |
| dive.live_ball_down_ticks | 215.7 | 229 | **222.3** |
| dive.live_ball_down_ticks_per_10min | 215.5 | 228.7 | **222.1** |
| dive.per_10min | 12.99 | 13.98 | **13.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.92 | 46.59 | **48.25** |
| excursion_mean_s | 0.28 | 0.54 | **0.41** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 3.33 | 4.67 | **4** |
| goals_conceded | 3.67 | 3 | **3.33** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.33 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.52 | 1.58 | **1.55** |
| hands.hold_mean_s | 1.28 | 1.24 | **1.26** |
| hands.holds | 3.33 | 4.33 | **3.83** |
| line_dist_at_conceded_shot_mean_m | 2.94 | 2.63 | **2.78** |
| line_dist_max_m | 5.66 | 6.67 | **6.17** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 7.33 | 5.67 | **6.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.05 | 0.09 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 11.67 | 11.67 | **11.67** |
| tips_over | 1 | 2 | **1.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.75 | 9.33 | **9.04** |
| attacking.anchor_dist_m.forward | 12.47 | 12.24 | **12.35** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.24 | 14.54 | **14.89** |
| attacking.anchor_dist_shape_m.defender | 5.21 | 5.16 | **5.19** |
| attacking.anchor_dist_shape_m.forward | 8.70 | 8.87 | **8.78** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 8.31 | **8.91** |
| attacking.bbox_area_m2 | 336.4 | 365.5 | **350.9** |
| attacking.bbox_depth_m | 20.04 | 20.05 | **20.05** |
| attacking.bbox_width_m | 16.73 | 18.18 | **17.46** |
| attacking.length_m | 20.04 | 20.05 | **20.05** |
| attacking.nearest_mate_mean_m | 10.90 | 11.37 | **11.13** |
| attacking.nearest_mate_p10_m | 4.59 | 4.81 | **4.70** |
| attacking.pct_of_open_play | 49.16 | 50.84 | **50** |
| attacking.stretch_m | 9.64 | 9.98 | **9.81** |
| attacking.width_m | 16.73 | 18.18 | **17.46** |
| defending.anchor_dist_m.defender | 8.29 | 8.69 | **8.49** |
| defending.anchor_dist_m.forward | 14.86 | 14.69 | **14.77** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.27 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.17 | 13.54 | **13.85** |
| defending.anchor_dist_shape_m.defender | 7.35 | 7.52 | **7.43** |
| defending.anchor_dist_shape_m.forward | 8.59 | 8.87 | **8.73** |
| defending.anchor_dist_shape_m.midfielder | 7.99 | 7.55 | **7.77** |
| defending.bbox_area_m2 | 279.9 | 276.6 | **278.2** |
| defending.bbox_depth_m | 16.49 | 16.29 | **16.39** |
| defending.bbox_width_m | 16.47 | 16.44 | **16.45** |
| defending.length_m | 16.49 | 16.29 | **16.39** |
| defending.line_x_std_m | 4.55 | 4.60 | **4.57** |
| defending.line_x_variance_m2 | 31.59 | 31.62 | **31.61** |
| defending.nearest_mate_mean_m | 10.02 | 9.88 | **9.95** |
| defending.nearest_mate_p10_m | 4.89 | 4.55 | **4.72** |
| defending.pct_of_open_play | 50.84 | 49.16 | **50** |
| defending.pct_outfield_behind_ball | 64.42 | 63.72 | **64.07** |
| defending.stretch_m | 8.52 | 8.47 | **8.50** |
| defending.swarm2_pct | 0.51 | 0.32 | **0.42** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.47 | 16.44 | **16.45** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.94 | 42.28 | **42.61** |
| counterpress_pct | 54.44 | 48.03 | **51.23** |
| forward_recovery_speed_mps_0_5s | 6.21 | 6.30 | **6.25** |
| forward_sprint_share_0_5s | 54.38 | 56.89 | **55.64** |
| forward_sprint_share_0_5s_7mps | 43.86 | 44.53 | **44.19** |
| forwards_staying_high_mean | 0.86 | 0.90 | **0.88** |
| in_shape_at_turnover_pct | 45.87 | 50 | **47.93** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.48 | **6.40** |
| mid_sprint_share_0_5s | 55.91 | 58.69 | **57.30** |
| mid_sprint_share_0_5s_7mps | 46.50 | 48.58 | **47.54** |
| outfield_stamina_end_permille | 968.6 | 984.7 | **976.6** |
| pct_outfield_behind_ball_at_3s | 63.19 | 60.86 | **62.03** |
| pct_outfield_behind_ball_at_6s | 62.32 | 61.15 | **61.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.86 | 11.81 | **14.34** |
| time_to_shape_s | 0.80 | 0.85 | **0.83** |
| time_to_shape_static_capped_pct | 1.19 | 0 | **0.60** |
| time_to_shape_static_excluded_pct | 36.49 | 28.35 | **32.42** |
| time_to_shape_static_s | 0.91 | 0.90 | **0.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.71 | 23.48 | **23.59** |
| cluster_pct | 1.59 | 1.43 | **1.51** |
| depth_m | 19.97 | 19.93 | **19.95** |
| forward_options_mean | 0.21 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.98 | 12.76 | **12.87** |
| open_options_mean | 1.17 | 1.25 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.14 | 60.73 | **60.44** |
| passes_completed_tracked | 145 | 152.7 | **148.8** |
| release_pass_completed_pct | 55.60 | 54.84 | **55.22** |
| releases_per_10min | 21.63 | 29.95 | **25.79** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.32 | 7.65 | **7.49** |
| ticks_with_le1_option_pct | 59.39 | 56.58 | **57.98** |
| width_m | 16.89 | 18.38 | **17.63** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.94 | 13.00 | **12.97** |
| accel_gt10_pct | 49.62 | 49.50 | **49.56** |
| accel_mean_mps2 | 12.82 | 12.91 | **12.86** |
| class_time_pct.0 | 12.34 | 12.59 | **12.47** |
| class_time_pct.1 | 7.50 | 7.38 | **7.44** |
| class_time_pct.2 | 61.19 | 60.64 | **60.92** |
| class_time_pct.3 | 18.97 | 19.38 | **19.18** |
| dspeed_max_mps_per_tick | 6.02 | 6.77 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.59 | 4.67 | **4.63** |
| heading_change_pct.0_10 | 98.00 | 98.08 | **98.04** |
| heading_change_pct.10_45 | 1.99 | 1.91 | **1.95** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.81 | 12.88 | **12.84** |
| lateral_accel_mean_mps2 | 8.81 | 8.89 | **8.85** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 104.5 | 102.6 | **103.6** |
| side_flips_by_class.0_share_pct | 41.52 | 41.49 | **41.50** |
| side_flips_by_class.1_per_player_min | 24.49 | 29.34 | **26.91** |
| side_flips_by_class.1_share_pct | 5.91 | 6.98 | **6.44** |
| side_flips_by_class.2_per_player_min | 21.39 | 21.61 | **21.50** |
| side_flips_by_class.2_share_pct | 42.13 | 42.18 | **42.16** |
| side_flips_by_class.3_per_player_min | 17.03 | 15.02 | **16.03** |
| side_flips_by_class.3_share_pct | 10.45 | 9.35 | **9.90** |
| side_flips_cause.desired_per_player_min | 14.05 | 14.04 | **14.04** |
| side_flips_cause.filter_per_player_min | 13.81 | 14.15 | **13.98** |
| side_flips_cause.limiter_per_player_min | 1.17 | 1.16 | **1.17** |
| side_flips_cause.sampler_per_player_min | 2.03 | 1.78 | **1.90** |
| side_flips_per_player_min | 31.05 | 31.12 | **31.09** |
| side_flips_schmitt_per_player_min | 42.87 | 43.17 | **43.02** |
| side_flips_speed_ge3_per_player_min | 39.55 | 39.15 | **39.35** |
| side_flips_speed_lt3_per_player_min | 12.45 | 13.28 | **12.87** |
| speed_oscillation_pct | 4.83 | 4.81 | **4.82** |
| turn_rate_mean_deg_per_s | 111.4 | 110.6 | **111.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.37** |
| correction_vel_corrected_p99_mps | 12.77 | 12.31 | **12.54** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.24 | 13.32 | **13.28** |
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
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 5.02 | 5.02 | **5.02** |
| depth.onset_closing_speed_mean_mps | 5.88 | 5.88 | **5.88** |
| depth.onset_closing_speed_shallow_mean_mps | 5.88 | 5.88 | **5.88** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.59 | 35.55 | **35.57** |
| dual_chaser_pct_of_loose | 19.78 | 18.87 | **19.32** |
| dual_chaser_ticks_per_min | 364.6 | 347.6 | **356.1** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.27 | 0 | **0.13** |
| mark_steal_per_defender_min | 0.17 | 0.10 | **0.14** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8 | 7 | **7.50** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 2.33 | 4 | **3.17** |
| headers_shot | 5 | 1.67 | **3.33** |
| jumps_gk | 9 | 9 | **9** |
| jumps_outfield | 12.67 | 16 | **14.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.05 | 16.39 | 31-46 |
| width_m | 17.46 | 16.45 | 35-48 |
| stretch_m | 9.81 | 8.50 | 7-16 |
| nearest_mate_mean_m | 11.13 | 9.95 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.70 | 4.72 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `423f24514e0e104a` | |
| 2 | `0b365b50cc18fbdb` | |
| 3 | `a32fdd183f3b090d` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.76, shots_total = 15.67, ticks_simulated = 37209.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.33 | **1** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.21 | 76.88 | **77.55** |
| possession_pct | 51.59 | 48.41 | **50** |
| shots | 8.67 | 7 | **7.83** |
| shots_on_target | 4 | 3 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 7 | **7.83** |
| goals_per_shot | 0.14 | 0.16 | **0.15** |
| mean_distance_m | 10.48 | 11.71 | **11.10** |
| outside_box_pct | 0 | 3.33 | **1.67** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.67 | 7 | **7.83** |
| sot_pct | 44.44 | 45.56 | **45** |
| xg | 1.84 | 1.44 | **1.64** |
| xg_per_10min | 1.84 | 1.44 | **1.64** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 171 | **163.3** |
| clearances_per_10min | 7.67 | 7.33 | **7.50** |
| completion.ground_pct | 91.71 | 92.73 | **92.22** |
| completion.lofted_pct | 26.77 | 28.85 | **27.81** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 86.93 | 86.95 | **86.94** |
| completion_pct | 74.77 | 73.64 | **74.21** |
| forward_share_pct | 63.34 | 61.75 | **62.54** |
| ground_share_pct | 39.74 | 39.21 | **39.47** |
| intercepted_pct | 22.83 | 23.01 | **22.92** |
| lofted_share_pct | 23.45 | 26.50 | **24.97** |
| mean_length_m | 14.95 | 15.93 | **15.44** |
| restart_passes_per_10min | 4.67 | 7.67 | **6.17** |
| switch_share_pct | 0.19 | 0.39 | **0.29** |
| through_share_pct | 36.82 | 34.29 | **35.55** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 32.33 | 30 | **31.17** |
| interceptions_per_10min | 39 | 35.33 | **37.17** |
| tackle_attempts_per_10min | 20.67 | 18.67 | **19.67** |
| tackle_success_pct | 57.15 | 53.30 | **55.22** |
| tackles_won_per_10min | 12 | 9.67 | **10.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.27 | **0.28** |
| closing_down_median_s | 0.02 | 0.01 | **0.01** |
| closing_down_unpressed_pct | 52.28 | 47.30 | **49.79** |
| pressure_share_pct | 29.53 | 35.70 | **32.62** |
| receptions_per_10min | 190.7 | 178.3 | **184.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.22 | 2.38 | **2.30** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 16 | 12.67 | **14.33** |
| shot_pct_of_high_turnovers | 24.56 | 24.76 | **24.66** |
| shots_within_10s_per_10min | 4.33 | 3 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.33 | **1** |
| fouls.challenge_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.33 | **1** |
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
| carrier_episodes_per_10min | 12 | 13.67 | **12.83** |
| controlled_player_episodes_per_10min | 96 | 97 | **96.50** |
| episodes_per_10min | 133.3 | 133.3 | **133.3** |
| initiated_per_10min | 68.67 | 64.67 | **66.67** |
| off_ball_episodes_per_10min | 107.7 | 107.7 | **107.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 31.67 | **26.94** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 3.33 | 5 | **4.17** |
| dive.down_max_ticks | 25.33 | 32.67 | **29** |
| dive.down_mean_ticks | 11.12 | 18.07 | **14.59** |
| dive.duration_max_ticks | 35 | 49.67 | **42.33** |
| dive.duration_mean_ticks | 26.38 | 24.17 | **25.27** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 10.83 | **8.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.33 | 54 | **46.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 60.33 | 64.33 | **62.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.67 | 15.67 | **11.17** |
| dive.live_ball_down_ticks | 67 | 80 | **73.50** |
| dive.live_ball_down_ticks_per_10min | 67 | 80 | **73.50** |
| dive.per_10min | 3.33 | 5 | **4.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 43.73 | 50.50 | **47.12** |
| excursion_mean_s | 0.87 | 1.08 | **0.97** |
| excursions_gt1s_per_10min | 1.67 | 2.67 | **2.17** |
| gathers | 0.67 | 1.67 | **1.17** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.52 | 1.59 | **1.06** |
| hands.hold_mean_s | 1.01 | 1.15 | **1.08** |
| hands.holds | 0.67 | 1.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.89 | 2.50 | **3.20** |
| line_dist_max_m | 8.51 | 7.57 | **8.04** |
| line_dist_mean_m | 4.56 | 4.61 | **4.59** |
| parries | 2 | 2.33 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.68 | 1.00 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.67 | 5.67 | **5.17** |
| rush_per_10min | 4.67 | 5.67 | **5.17** |
| saves | 3.67 | 3.67 | **3.67** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.53 | 20.19 | **19.36** |
| attacking.anchor_dist_m.forward | 23.88 | 24.74 | **24.31** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.22 | **2.22** |
| attacking.anchor_dist_m.midfielder | 16.72 | 16.03 | **16.38** |
| attacking.anchor_dist_shape_m.defender | 15.09 | 15.82 | **15.46** |
| attacking.anchor_dist_shape_m.forward | 18.38 | 19.62 | **19.00** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 8.98 | **9.65** |
| attacking.bbox_area_m2 | 1744.3 | 1855.6 | **1799.9** |
| attacking.bbox_depth_m | 39.64 | 39.81 | **39.73** |
| attacking.bbox_width_m | 43.03 | 45.18 | **44.10** |
| attacking.length_m | 39.64 | 39.81 | **39.73** |
| attacking.nearest_mate_mean_m | 11.55 | 11.93 | **11.74** |
| attacking.nearest_mate_p10_m | 5.90 | 5.71 | **5.80** |
| attacking.pct_of_open_play | 49.34 | 50.66 | **50** |
| attacking.stretch_m | 18.43 | 18.85 | **18.64** |
| attacking.width_m | 43.03 | 45.18 | **44.10** |
| defending.anchor_dist_m.defender | 17.01 | 19.25 | **18.13** |
| defending.anchor_dist_m.forward | 26.38 | 26.71 | **26.55** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.47 | **2.45** |
| defending.anchor_dist_m.midfielder | 17.15 | 16.67 | **16.91** |
| defending.anchor_dist_shape_m.defender | 15.57 | 16.72 | **16.14** |
| defending.anchor_dist_shape_m.forward | 18.74 | 20.16 | **19.45** |
| defending.anchor_dist_shape_m.midfielder | 10.10 | 9.46 | **9.78** |
| defending.bbox_area_m2 | 1433.0 | 1492.2 | **1462.6** |
| defending.bbox_depth_m | 36.74 | 36.48 | **36.61** |
| defending.bbox_width_m | 37.53 | 39.04 | **38.29** |
| defending.length_m | 36.74 | 36.48 | **36.61** |
| defending.line_x_std_m | 5.13 | 5.65 | **5.39** |
| defending.line_x_variance_m2 | 47.79 | 54.03 | **50.91** |
| defending.nearest_mate_mean_m | 10.56 | 10.71 | **10.63** |
| defending.nearest_mate_p10_m | 5.84 | 5.67 | **5.75** |
| defending.pct_of_open_play | 50.66 | 49.34 | **50** |
| defending.pct_outfield_behind_ball | 73.09 | 67.77 | **70.43** |
| defending.stretch_m | 16.56 | 16.71 | **16.63** |
| defending.swarm2_pct | 0.49 | 0.26 | **0.37** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.53 | 39.04 | **38.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.33 | 37 | **36.17** |
| counterpress_pct | 58.10 | 66.96 | **62.53** |
| forward_recovery_speed_mps_0_5s | 7.00 | 7.19 | **7.10** |
| forward_sprint_share_0_5s | 65.51 | 68.03 | **66.77** |
| forward_sprint_share_0_5s_7mps | 57.28 | 62.04 | **59.66** |
| forwards_staying_high_mean | 1.57 | 1.55 | **1.56** |
| in_shape_at_turnover_pct | 67.05 | 44.74 | **55.89** |
| mid_recovery_speed_mps_0_5s | 6.55 | 6.49 | **6.52** |
| mid_sprint_share_0_5s | 60.94 | 59.12 | **60.03** |
| mid_sprint_share_0_5s_7mps | 51.45 | 48.95 | **50.20** |
| outfield_stamina_end_permille | 896.8 | 897.2 | **897.0** |
| pct_outfield_behind_ball_at_3s | 77.12 | 67.13 | **72.12** |
| pct_outfield_behind_ball_at_6s | 75.02 | 74.68 | **74.85** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.66 | 13.48 | **9.57** |
| time_to_shape_s | 0.65 | 1.32 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.51 | 31.20 | **24.85** |
| time_to_shape_static_s | 0.42 | 0.89 | **0.66** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.30 | 17.91 | **18.61** |
| cluster_pct | 4.06 | 5.25 | **4.66** |
| depth_m | 39.17 | 37.94 | **38.55** |
| forward_options_mean | 0.46 | 0.64 | **0.55** |
| nearest_option_dist_m | 13.45 | 12.95 | **13.20** |
| open_options_mean | 2.92 | 3.47 | **3.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.38 | 64.93 | **61.66** |
| passes_completed_tracked | 119 | 128.3 | **123.7** |
| release_pass_completed_pct | 30 | 55 | **42.50** |
| releases_per_10min | 3.33 | 5.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 1 | **1.17** |
| ticks_with_le1_option_pct | 33.45 | 25.26 | **29.36** |
| width_m | 42.20 | 44.37 | **43.29** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.23 | 11.14 | **11.19** |
| accel_gt10_pct | 42.12 | 41.47 | **41.80** |
| accel_mean_mps2 | 11.20 | 11.11 | **11.16** |
| class_time_pct.0 | 6.19 | 6.25 | **6.22** |
| class_time_pct.1 | 2.97 | 2.92 | **2.95** |
| class_time_pct.2 | 70.78 | 70.65 | **70.71** |
| class_time_pct.3 | 20.06 | 20.17 | **20.11** |
| dspeed_max_mps_per_tick | 6.46 | 6.41 | **6.43** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.05 | **4.07** |
| heading_change_pct.0_10 | 98.62 | 98.57 | **98.59** |
| heading_change_pct.10_45 | 1.37 | 1.43 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.89 | 6.54 | **6.71** |
| lateral_accel_mean_mps2 | 7.16 | 6.97 | **7.07** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 99.96 | 102.5 | **101.3** |
| side_flips_by_class.0_share_pct | 34.61 | 36.64 | **35.62** |
| side_flips_by_class.1_per_player_min | 36.11 | 32.35 | **34.23** |
| side_flips_by_class.1_share_pct | 6.03 | 5.47 | **5.75** |
| side_flips_by_class.2_per_player_min | 11.92 | 11.09 | **11.50** |
| side_flips_by_class.2_share_pct | 47.18 | 45.12 | **46.15** |
| side_flips_by_class.3_per_player_min | 10.86 | 11.03 | **10.95** |
| side_flips_by_class.3_share_pct | 12.18 | 12.77 | **12.48** |
| side_flips_cause.desired_per_player_min | 6.59 | 6.61 | **6.60** |
| side_flips_cause.filter_per_player_min | 9.64 | 9.26 | **9.45** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.82 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.72 | **0.77** |
| side_flips_per_player_min | 17.88 | 17.42 | **17.65** |
| side_flips_schmitt_per_player_min | 37.16 | 35.33 | **36.25** |
| side_flips_speed_ge3_per_player_min | 19.63 | 19.04 | **19.33** |
| side_flips_speed_lt3_per_player_min | 10.97 | 11.03 | **11.00** |
| speed_oscillation_pct | 3.62 | 3.66 | **3.64** |
| turn_rate_mean_deg_per_s | 87.19 | 85.29 | **86.24** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.65 | 11.91 | **12.28** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.35 | 12.75 | **13.05** |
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
| cruise_over72_pct | 44.97 | 46.11 | **45.54** |
| dual_chaser_pct_of_loose | 17.12 | 17.59 | **17.36** |
| dual_chaser_ticks_per_min | 384.4 | 395.0 | **389.7** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.07 | **0.08** |
| engagers3_ticks_per_min | 0.60 | 0.47 | **0.53** |
| mark_steal_per_defender_min | 0.30 | 0.17 | **0.23** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 22.33 | **22.50** |
| headers_clear | 1.67 | 1.33 | **1.50** |
| headers_pass | 19.67 | 19.67 | **19.67** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 2.67 | 2.67 | **2.67** |
| jumps_outfield | 51 | 56.33 | **53.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.73 | 36.61 | 31-46 |
| width_m | 44.10 | 38.29 | 35-48 |
| stretch_m | 18.64 (outside) | 16.63 (outside) | 7-16 |
| nearest_mate_mean_m | 11.74 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.80 | 5.75 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0260c0cb889c9d7f` | |
| 2 | `5f83834da9efea81` | |
| 3 | `40fe6cd9dff0cf38` | |

Match meta (mean over seeds): goals_total = 6.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.15, shots_total = 25.33, ticks_simulated = 39083

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2.67 | **1.50** |
| goals | 2 | 4.67 | **3.33** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 87.55 | 85.59 | **86.57** |
| possession_pct | 47.85 | 52.15 | **50** |
| shots | 8.67 | 16.67 | **12.67** |
| shots_on_target | 4.33 | 9.33 | **6.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 16.67 | **12.67** |
| goals_per_shot | 0.23 | 0.31 | **0.27** |
| mean_distance_m | 10.55 | 10.18 | **10.37** |
| outside_box_pct | 28.17 | 26.83 | **27.50** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 8.67 | 16.66 | **12.66** |
| sot_pct | 48.02 | 57.51 | **52.76** |
| xg | 1.86 | 3.53 | **2.70** |
| xg_per_10min | 1.86 | 3.53 | **2.70** |
| xg_per_shot | 0.22 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 215.3 | 192.6 | **204.0** |
| clearances_per_10min | 2.33 | 2 | **2.17** |
| completion.ground_pct | 89.36 | 88.73 | **89.04** |
| completion.lofted_pct | 56.67 | 51.43 | **54.05** |
| completion.switch_pct | 56.11 | 57.14 | **56.63** |
| completion.through_pct | 85.86 | 80.87 | **83.36** |
| completion_pct | 87.00 | 85.05 | **86.02** |
| forward_share_pct | 52.33 | 48.01 | **50.17** |
| ground_share_pct | 59.44 | 58.16 | **58.80** |
| intercepted_pct | 8.20 | 10.28 | **9.24** |
| lofted_share_pct | 3.09 | 4.61 | **3.85** |
| mean_length_m | 12.58 | 12.65 | **12.61** |
| restart_passes_per_10min | 17.66 | 12.00 | **14.83** |
| switch_share_pct | 4.02 | 2.97 | **3.50** |
| through_share_pct | 37.47 | 37.23 | **37.35** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.66 | 13.66 | **15.16** |
| interceptions_per_10min | 19.66 | 17.66 | **18.66** |
| tackle_attempts_per_10min | 31.99 | 36.33 | **34.16** |
| tackle_success_pct | 56.60 | 68.06 | **62.33** |
| tackles_won_per_10min | 18.33 | 24.66 | **21.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.32 | **0.33** |
| closing_down_median_s | 0.07 | 0.12 | **0.09** |
| closing_down_unpressed_pct | 46.20 | 47.85 | **47.03** |
| pressure_share_pct | 33.12 | 29.33 | **31.23** |
| receptions_per_10min | 215.3 | 242.3 | **228.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.17 | 16.36 | **10.27** |
| goals_within_10s_per_10min | 0.33 | 2.00 | **1.17** |
| high_turnovers_won_per_10min | 6.33 | 14.00 | **10.17** |
| shot_pct_of_high_turnovers | 38.10 | 48.18 | **43.14** |
| shots_within_10s_per_10min | 2.00 | 7.33 | **4.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2.67 | **1.50** |
| fouls.challenge_per_10min | 0.33 | 2.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2.67 | **1.50** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 1 | **0.50** |
| yellow_cards_per_10min | 0 | 1.00 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.00 | 24.99 | **21.50** |
| controlled_player_episodes_per_10min | 79.98 | 87.32 | **83.65** |
| episodes_per_10min | 130.6 | 130.6 | **130.6** |
| initiated_per_10min | 65.65 | 64.99 | **65.32** |
| off_ball_episodes_per_10min | 87.65 | 87.65 | **87.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 48.15 | 33.33 | **40.74** |
| catches | 2.33 | 1.67 | **2** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 11 | 5.67 | **8.33** |
| dive.down_max_ticks | 56.67 | 49 | **52.83** |
| dive.down_mean_ticks | 25.78 | 22.53 | **24.15** |
| dive.duration_max_ticks | 91.67 | 74.33 | **83** |
| dive.duration_mean_ticks | 37.67 | 38.66 | **38.17** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0.67 | **0.83** |
| dive.in_goal_scored_pct | 29.23 | 19.17 | **24.20** |
| dive.live_ball_down.airborne_ticks_per_10min | 110.6 | 66.99 | **88.82** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 123.0 | 80.66 | **101.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.00 | 1.67 | **5.83** |
| dive.live_ball_down_ticks | 133 | 82.33 | **107.7** |
| dive.live_ball_down_ticks_per_10min | 133.0 | 82.32 | **107.6** |
| dive.per_10min | 11.00 | 5.67 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 76.84 | 73.86 | **75.35** |
| excursion_mean_s | 0.26 | 0 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 2.33 | **2.67** |
| goals_conceded | 4.67 | 2 | **3.33** |
| goals_conceded_gk_gt3m_off_line | 4 | 1.67 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.53 | 1.44 | **1.49** |
| hands.hold_mean_s | 1.67 | 1.54 | **1.60** |
| hands.holds | 2.33 | 1.67 | **2** |
| line_dist_at_conceded_shot_mean_m | 4.08 | 3.17 | **3.62** |
| line_dist_max_m | 5.54 | 5.36 | **5.45** |
| line_dist_mean_m | 3.06 | 3.12 | **3.09** |
| parries | 3 | 1.33 | **2.17** |
| parry_central_rest_pct | 10 | 0 | **5** |
| pct_outside_6yd | 0.06 | 0 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1.00 | 0 | **0.50** |
| saves | 6 | 3.67 | **4.83** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.74 | 10.61 | **9.67** |
| attacking.anchor_dist_m.forward | 12.64 | 11.67 | **12.15** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.10 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.21 | 14.77 | **14.99** |
| attacking.anchor_dist_shape_m.defender | 5.92 | 6.36 | **6.14** |
| attacking.anchor_dist_shape_m.forward | 9.60 | 9.75 | **9.68** |
| attacking.anchor_dist_shape_m.midfielder | 9.98 | 8.77 | **9.38** |
| attacking.bbox_area_m2 | 327.8 | 337.6 | **332.7** |
| attacking.bbox_depth_m | 18.95 | 19.23 | **19.09** |
| attacking.bbox_width_m | 16.84 | 16.99 | **16.91** |
| attacking.length_m | 18.95 | 19.23 | **19.09** |
| attacking.nearest_mate_mean_m | 10.45 | 10.76 | **10.61** |
| attacking.nearest_mate_p10_m | 4.04 | 4.15 | **4.10** |
| attacking.pct_of_open_play | 50.05 | 49.95 | **50** |
| attacking.stretch_m | 9.35 | 9.45 | **9.40** |
| attacking.width_m | 16.84 | 16.99 | **16.91** |
| defending.anchor_dist_m.defender | 8.40 | 8.22 | **8.31** |
| defending.anchor_dist_m.forward | 15.82 | 14.03 | **14.93** |
| defending.anchor_dist_m.goalkeeper | 1.47 | 1.33 | **1.40** |
| defending.anchor_dist_m.midfielder | 13.99 | 13.09 | **13.54** |
| defending.anchor_dist_shape_m.defender | 8.78 | 7.75 | **8.26** |
| defending.anchor_dist_shape_m.forward | 9.69 | 9.46 | **9.57** |
| defending.anchor_dist_shape_m.midfielder | 8.69 | 7.64 | **8.17** |
| defending.bbox_area_m2 | 249.6 | 277.9 | **263.8** |
| defending.bbox_depth_m | 15.13 | 16.45 | **15.79** |
| defending.bbox_width_m | 15.90 | 16.20 | **16.05** |
| defending.length_m | 15.13 | 16.45 | **15.79** |
| defending.line_x_std_m | 4.15 | 4.87 | **4.51** |
| defending.line_x_variance_m2 | 27.45 | 36.03 | **31.74** |
| defending.nearest_mate_mean_m | 9.28 | 9.84 | **9.56** |
| defending.nearest_mate_p10_m | 3.62 | 4.18 | **3.90** |
| defending.pct_of_open_play | 49.95 | 50.05 | **50** |
| defending.pct_outfield_behind_ball | 59.97 | 69.83 | **64.90** |
| defending.stretch_m | 8.07 | 8.45 | **8.26** |
| defending.swarm2_pct | 2.56 | 1.63 | **2.09** |
| defending.swarm3_pct | 0.16 | 0 | **0.08** |
| defending.width_m | 15.90 | 16.20 | **16.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.99 | 35.66 | **37.33** |
| counterpress_pct | 41.21 | 40.71 | **40.96** |
| forward_recovery_speed_mps_0_5s | 6.22 | 6.43 | **6.33** |
| forward_sprint_share_0_5s | 53.83 | 57.73 | **55.78** |
| forward_sprint_share_0_5s_7mps | 43.06 | 46.17 | **44.61** |
| forwards_staying_high_mean | 0.93 | 0.98 | **0.95** |
| in_shape_at_turnover_pct | 42.65 | 48.17 | **45.41** |
| mid_recovery_speed_mps_0_5s | 6.60 | 6.48 | **6.54** |
| mid_sprint_share_0_5s | 60.01 | 56.88 | **58.45** |
| mid_sprint_share_0_5s_7mps | 50.98 | 48.44 | **49.71** |
| outfield_stamina_end_permille | 966.6 | 991.1 | **978.8** |
| pct_outfield_behind_ball_at_3s | 58.49 | 70.09 | **64.29** |
| pct_outfield_behind_ball_at_6s | 65.04 | 65.87 | **65.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.34 | 10.36 | **14.35** |
| time_to_shape_s | 0.99 | 0.65 | **0.82** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 38.78 | 16.49 | **27.63** |
| time_to_shape_static_s | 1.05 | 0.96 | **1.01** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.60 | 22.74 | **21.67** |
| cluster_pct | 4.80 | 4.33 | **4.56** |
| depth_m | 18.91 | 19.44 | **19.17** |
| forward_options_mean | 0.29 | 0.19 | **0.24** |
| nearest_option_dist_m | 12.30 | 12.88 | **12.59** |
| open_options_mean | 1.38 | 1.24 | **1.31** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.26 | 60.52 | **62.39** |
| passes_completed_tracked | 184.7 | 159.7 | **172.2** |
| release_pass_completed_pct | 62.02 | 64.50 | **63.26** |
| releases_per_10min | 27.66 | 38.66 | **33.16** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 4.67 | 5.00 | **4.83** |
| ticks_with_le1_option_pct | 51.65 | 57.44 | **54.54** |
| width_m | 16.62 | 16.90 | **16.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.07 | 13.83 | **13.95** |
| accel_gt10_pct | 54.61 | 53.24 | **53.92** |
| accel_mean_mps2 | 13.96 | 13.75 | **13.86** |
| class_time_pct.0 | 12.59 | 12.59 | **12.59** |
| class_time_pct.1 | 9.34 | 8.45 | **8.89** |
| class_time_pct.2 | 60.67 | 59.90 | **60.28** |
| class_time_pct.3 | 17.40 | 19.07 | **18.23** |
| dspeed_max_mps_per_tick | 6.11 | 6.51 | **6.31** |
| heading_change_p95_deg_per_tick_gt3mps | 4.75 | 4.75 | **4.75** |
| heading_change_pct.0_10 | 97.95 | 97.95 | **97.95** |
| heading_change_pct.10_45 | 2.04 | 2.05 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.62 | 15.18 | **15.90** |
| lateral_accel_mean_mps2 | 9.44 | 9.44 | **9.44** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 127.1 | 115.3 | **121.2** |
| side_flips_by_class.0_share_pct | 42.13 | 40.76 | **41.45** |
| side_flips_by_class.1_per_player_min | 33.73 | 37.12 | **35.42** |
| side_flips_by_class.1_share_pct | 8.29 | 8.81 | **8.55** |
| side_flips_by_class.2_per_player_min | 25.70 | 23.89 | **24.79** |
| side_flips_by_class.2_share_pct | 41.02 | 40.24 | **40.63** |
| side_flips_by_class.3_per_player_min | 18.81 | 18.98 | **18.89** |
| side_flips_by_class.3_share_pct | 8.56 | 10.19 | **9.37** |
| side_flips_cause.desired_per_player_min | 18.06 | 15.17 | **16.61** |
| side_flips_cause.filter_per_player_min | 16.36 | 16.57 | **16.46** |
| side_flips_cause.limiter_per_player_min | 1.42 | 1.41 | **1.41** |
| side_flips_cause.sampler_per_player_min | 2.16 | 2.39 | **2.28** |
| side_flips_per_player_min | 38.00 | 35.54 | **36.77** |
| side_flips_schmitt_per_player_min | 47.10 | 47.55 | **47.33** |
| side_flips_speed_ge3_per_player_min | 47.79 | 44.99 | **46.39** |
| side_flips_speed_lt3_per_player_min | 14.47 | 13.85 | **14.16** |
| speed_oscillation_pct | 5.13 | 5.06 | **5.10** |
| turn_rate_mean_deg_per_s | 116.8 | 115.8 | **116.3** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 12.39 | 12.07 | **12.23** |
| correction_vel_corrected_pct | 0.12 | 0.11 | **0.12** |
| correction_vel_max_mps | 13.03 | 13.37 | **13.20** |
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
| cruise_over72_pct | 38.04 | 36.11 | **37.07** |
| dual_chaser_pct_of_loose | 20.02 | 18.71 | **19.36** |
| dual_chaser_ticks_per_min | 399.8 | 373.4 | **386.6** |
| engagers3_pct_of_carrier_ticks | 1.21 | 0.40 | **0.80** |
| engagers3_ticks_per_min | 10.30 | 3.10 | **6.70** |
| mark_steal_per_defender_min | 0.07 | 0.12 | **0.09** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 6.33 | **5.17** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 2 | 1.33 | **1.67** |
| headers_shot | 1.67 | 4 | **2.83** |
| jumps_gk | 6 | 4.33 | **5.17** |
| jumps_outfield | 9.67 | 11 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.09 | 15.79 | 31-46 |
| width_m | 16.91 | 16.05 | 35-48 |
| stretch_m | 9.40 | 8.26 | 7-16 |
| nearest_mate_mean_m | 10.61 | 9.56 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.10 | 3.90 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ee1eb761202fc7b5` | |
| 2 | `42dd854041935e8d` | |
| 3 | `781af1d251f0e717` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.34, shots_total = 14.67, ticks_simulated = 37785.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 2.33 | 2 | **2.17** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 79.65 | 78.90 | **79.28** |
| possession_pct | 52.01 | 47.99 | **50** |
| shots | 8.33 | 6.33 | **7.33** |
| shots_on_target | 4 | 4 | **4** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 6.33 | **7.33** |
| goals_per_shot | 0.26 | 0.32 | **0.29** |
| mean_distance_m | 11.06 | 11.99 | **11.53** |
| outside_box_pct | 0 | 11.11 | **5.56** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 8.33 | 6.33 | **7.33** |
| sot_pct | 49.64 | 63.49 | **56.57** |
| xg | 1.87 | 1.44 | **1.65** |
| xg_per_10min | 1.87 | 1.44 | **1.65** |
| xg_per_shot | 0.22 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 166.9 | 164.6 | **165.7** |
| clearances_per_10min | 6.66 | 5.00 | **5.83** |
| completion.ground_pct | 93.32 | 91.88 | **92.60** |
| completion.lofted_pct | 28.92 | 40.73 | **34.83** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 92.03 | 87.14 | **89.58** |
| completion_pct | 75.63 | 75.30 | **75.46** |
| forward_share_pct | 68.34 | 65.19 | **66.77** |
| ground_share_pct | 32.98 | 32.19 | **32.59** |
| intercepted_pct | 22.13 | 21.07 | **21.60** |
| lofted_share_pct | 26.69 | 28.72 | **27.71** |
| mean_length_m | 15.29 | 15.96 | **15.63** |
| restart_passes_per_10min | 5.66 | 5.66 | **5.66** |
| switch_share_pct | 0.20 | 0.41 | **0.30** |
| through_share_pct | 40.33 | 39.09 | **39.71** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.32 | 29.65 | **28.98** |
| interceptions_per_10min | 34.65 | 36.98 | **35.81** |
| tackle_attempts_per_10min | 19.32 | 21.32 | **20.32** |
| tackle_success_pct | 69.94 | 56.67 | **63.30** |
| tackles_won_per_10min | 13.32 | 12.33 | **12.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.37 | **0.34** |
| closing_down_median_s | 0.03 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 52.67 | 51.54 | **52.11** |
| pressure_share_pct | 29.16 | 28.74 | **28.95** |
| receptions_per_10min | 181.6 | 187.9 | **184.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.38 | 11.45 | **10.91** |
| goals_within_10s_per_10min | 1.67 | 1.33 | **1.50** |
| high_turnovers_won_per_10min | 15.33 | 13.99 | **14.66** |
| shot_pct_of_high_turnovers | 27.47 | 23.37 | **25.42** |
| shots_within_10s_per_10min | 4.33 | 3.33 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1.00 | 1.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.99 | 16.66 | **17.32** |
| controlled_player_episodes_per_10min | 102.9 | 103.6 | **103.3** |
| episodes_per_10min | 145.9 | 145.9 | **145.9** |
| initiated_per_10min | 71.96 | 73.96 | **72.96** |
| off_ball_episodes_per_10min | 111.3 | 111.3 | **111.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 22.22 | **19.44** |
| catches | 0.33 | 0.67 | **0.50** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 3.33 | 4 | **3.67** |
| dive.down_max_ticks | 33 | 36.67 | **34.83** |
| dive.down_mean_ticks | 19.53 | 20.96 | **20.24** |
| dive.duration_max_ticks | 42.33 | 50 | **46.17** |
| dive.duration_mean_ticks | 26.81 | 29.86 | **28.33** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 30.56 | 6.67 | **18.61** |
| dive.live_ball_down.airborne_ticks_per_10min | 35.31 | 41.32 | **38.32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.30 | 44.32 | **43.31** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.33 | 8.32 | **11.32** |
| dive.live_ball_down_ticks | 56.67 | 52.67 | **54.67** |
| dive.live_ball_down_ticks_per_10min | 56.63 | 52.64 | **54.64** |
| dive.per_10min | 3.33 | 4.00 | **3.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.81 | 58.44 | **56.62** |
| excursion_mean_s | 0.90 | 0.98 | **0.94** |
| excursions_gt1s_per_10min | 1.00 | 2.00 | **1.50** |
| gathers | 0.67 | 1.67 | **1.17** |
| goals_conceded | 2 | 2.33 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.67 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.53 | 1.31 | **0.92** |
| hands.hold_mean_s | 1.13 | 1.29 | **1.21** |
| hands.holds | 0.67 | 1.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.28 | 2.96 | **2.62** |
| line_dist_max_m | 7.14 | 7.72 | **7.43** |
| line_dist_mean_m | 4.62 | 4.60 | **4.61** |
| parries | 1.67 | 1.67 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.30 | 0.86 | **0.58** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 2.33 | 5.33 | **3.83** |
| rush_per_10min | 2.33 | 5.33 | **3.83** |
| saves | 2 | 2.33 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.79 | 17.77 | **17.28** |
| attacking.anchor_dist_m.forward | 23.23 | 23.07 | **23.15** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 15.74 | 15.54 | **15.64** |
| attacking.anchor_dist_shape_m.defender | 12.78 | 13.53 | **13.16** |
| attacking.anchor_dist_shape_m.forward | 17.90 | 18.23 | **18.06** |
| attacking.anchor_dist_shape_m.midfielder | 9.29 | 9.36 | **9.33** |
| attacking.bbox_area_m2 | 1785.1 | 1792.5 | **1788.8** |
| attacking.bbox_depth_m | 39.77 | 38.65 | **39.21** |
| attacking.bbox_width_m | 43.72 | 44.81 | **44.27** |
| attacking.length_m | 39.77 | 38.65 | **39.21** |
| attacking.nearest_mate_mean_m | 11.75 | 11.92 | **11.84** |
| attacking.nearest_mate_p10_m | 6.03 | 5.94 | **5.98** |
| attacking.pct_of_open_play | 50.42 | 49.58 | **50** |
| attacking.stretch_m | 18.71 | 18.58 | **18.65** |
| attacking.width_m | 43.72 | 44.81 | **44.27** |
| defending.anchor_dist_m.defender | 14.69 | 16.29 | **15.49** |
| defending.anchor_dist_m.forward | 26.23 | 26.41 | **26.32** |
| defending.anchor_dist_m.goalkeeper | 2.42 | 2.45 | **2.43** |
| defending.anchor_dist_m.midfielder | 15.68 | 16.30 | **15.99** |
| defending.anchor_dist_shape_m.defender | 13.64 | 14.46 | **14.05** |
| defending.anchor_dist_shape_m.forward | 18.75 | 19.07 | **18.91** |
| defending.anchor_dist_shape_m.midfielder | 8.84 | 9.05 | **8.94** |
| defending.bbox_area_m2 | 1397.1 | 1361.1 | **1379.1** |
| defending.bbox_depth_m | 35.87 | 34.52 | **35.19** |
| defending.bbox_width_m | 37.49 | 37.55 | **37.52** |
| defending.length_m | 35.87 | 34.52 | **35.19** |
| defending.line_x_std_m | 4.91 | 4.45 | **4.68** |
| defending.line_x_variance_m2 | 45.69 | 38.29 | **41.99** |
| defending.nearest_mate_mean_m | 10.49 | 10.34 | **10.42** |
| defending.nearest_mate_p10_m | 6.06 | 5.66 | **5.86** |
| defending.pct_of_open_play | 49.58 | 50.42 | **50** |
| defending.pct_outfield_behind_ball | 74.30 | 71.08 | **72.69** |
| defending.stretch_m | 16.41 | 16.00 | **16.21** |
| defending.swarm2_pct | 0.43 | 0.25 | **0.34** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.49 | 37.55 | **37.52** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.65 | 34.98 | **32.81** |
| counterpress_pct | 59.29 | 55.87 | **57.58** |
| forward_recovery_speed_mps_0_5s | 7.01 | 7.05 | **7.03** |
| forward_sprint_share_0_5s | 65.56 | 66.07 | **65.81** |
| forward_sprint_share_0_5s_7mps | 56.67 | 59.27 | **57.97** |
| forwards_staying_high_mean | 1.57 | 1.47 | **1.52** |
| in_shape_at_turnover_pct | 68.25 | 54.31 | **61.28** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.46 | **6.48** |
| mid_sprint_share_0_5s | 60.07 | 57.71 | **58.89** |
| mid_sprint_share_0_5s_7mps | 50.52 | 47.53 | **49.03** |
| outfield_stamina_end_permille | 906.8 | 896.1 | **901.5** |
| pct_outfield_behind_ball_at_3s | 73.65 | 69.54 | **71.60** |
| pct_outfield_behind_ball_at_6s | 71.16 | 74.06 | **72.61** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.09 | 15.96 | **12.03** |
| time_to_shape_s | 0.84 | 1.16 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.21 | 27.43 | **22.32** |
| time_to_shape_static_s | 0.53 | 0.70 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.28 | 16.68 | **17.48** |
| cluster_pct | 3.91 | 4.38 | **4.14** |
| depth_m | 39.20 | 37.06 | **38.13** |
| forward_options_mean | 0.53 | 0.59 | **0.56** |
| nearest_option_dist_m | 13.18 | 13.29 | **13.24** |
| open_options_mean | 3.28 | 3.41 | **3.34** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.94 | 66.34 | **68.14** |
| passes_completed_tracked | 130 | 124.3 | **127.2** |
| release_pass_completed_pct | 33.33 | 11.11 | **22.22** |
| releases_per_10min | 1 | 3.33 | **2.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0.67 | **1.00** |
| ticks_with_le1_option_pct | 26.41 | 24.95 | **25.68** |
| width_m | 43.18 | 44.36 | **43.77** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.40 | 11.39 | **11.40** |
| accel_gt10_pct | 42.38 | 42.50 | **42.44** |
| accel_mean_mps2 | 11.37 | 11.36 | **11.36** |
| class_time_pct.0 | 6.32 | 6.18 | **6.25** |
| class_time_pct.1 | 2.77 | 2.96 | **2.87** |
| class_time_pct.2 | 68.81 | 70.05 | **69.43** |
| class_time_pct.3 | 22.09 | 20.82 | **21.45** |
| dspeed_max_mps_per_tick | 6.48 | 6.55 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.14 | **4.12** |
| heading_change_pct.0_10 | 98.54 | 98.51 | **98.52** |
| heading_change_pct.10_45 | 1.46 | 1.49 | **1.47** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.94 | 6.71 | **6.83** |
| lateral_accel_mean_mps2 | 7.19 | 7.19 | **7.19** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 110.6 | 104.2 | **107.4** |
| side_flips_by_class.0_share_pct | 38.58 | 36.65 | **37.62** |
| side_flips_by_class.1_per_player_min | 32.83 | 30.52 | **31.68** |
| side_flips_by_class.1_share_pct | 5.02 | 5.14 | **5.08** |
| side_flips_by_class.2_per_player_min | 11.73 | 11.34 | **11.54** |
| side_flips_by_class.2_share_pct | 44.56 | 45.29 | **44.92** |
| side_flips_by_class.3_per_player_min | 9.71 | 10.91 | **10.31** |
| side_flips_by_class.3_share_pct | 11.84 | 12.92 | **12.38** |
| side_flips_cause.desired_per_player_min | 6.93 | 6.38 | **6.65** |
| side_flips_cause.filter_per_player_min | 9.49 | 9.41 | **9.45** |
| side_flips_cause.limiter_per_player_min | 0.89 | 0.87 | **0.88** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.89 | **0.85** |
| side_flips_per_player_min | 18.12 | 17.55 | **17.84** |
| side_flips_schmitt_per_player_min | 37.18 | 36.00 | **36.59** |
| side_flips_speed_ge3_per_player_min | 20.13 | 19.16 | **19.65** |
| side_flips_speed_lt3_per_player_min | 10.80 | 11.43 | **11.12** |
| speed_oscillation_pct | 3.56 | 3.62 | **3.59** |
| turn_rate_mean_deg_per_s | 88.84 | 89.40 | **89.12** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.41 | **0.38** |
| correction_vel_corrected_p99_mps | 12.54 | 11.79 | **12.16** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.32 | 12.63 | **12.98** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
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
| depth.max_cm | 0.01 | 0.01 | **0.01** |
| depth.mean_cm | 0.03 | 0.03 | **0.03** |
| depth.onset_closing_speed_mean_mps | 5.38 | 5.38 | **5.38** |
| depth.onset_closing_speed_shallow_mean_mps | 5.38 | 5.38 | **5.38** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.51 | 42.99 | **42.25** |
| dual_chaser_pct_of_loose | 16.05 | 18.32 | **17.19** |
| dual_chaser_ticks_per_min | 373.1 | 425.5 | **399.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0.08 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.57 | **0.28** |
| mark_steal_per_defender_min | 0.16 | 0.18 | **0.17** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 25 | **24.67** |
| headers_clear | 1.33 | 1.33 | **1.33** |
| headers_pass | 22 | 22.67 | **22.33** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 2 | 3.33 | **2.67** |
| jumps_outfield | 62 | 58 | **60** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.21 | 35.19 | 31-46 |
| width_m | 44.27 | 37.52 | 35-48 |
| stretch_m | 18.65 (outside) | 16.21 (outside) | 7-16 |
| nearest_mate_mean_m | 11.84 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.86 | none published (in-possession mean near 9-10 m, estimate) |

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

