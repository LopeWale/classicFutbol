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
| match.shots | 11 | 15 | **0.73** | 0.73 | n/a |
| match.shots_on_target | 5.33 | 8 | **0.67** | 0.67 | n/a |
| match.goals | 2.33 | 3 | **0.78** | 0.78 | n/a |
| shot.xg | 2.26 | 3.61 | **0.63** | 0.63 | n/a |
| match.possession_pct | 47.74 | 52.26 | **0.91** | 0.91 | n/a |
| def.tackles_won_per_10min | 24.67 | 27 | **0.91** | 0.91 | n/a |
| ref.fouls_per_10min | 1.33 | 1.67 | **0.80** | 0.80 | n/a |
| def.interceptions_per_10min | 22.33 | 18 | **1.24** | 1.24 | n/a |
| contact.initiated_per_10min | 72.67 | 75 | **0.97** | 0.97 | n/a |
| contact.carrier_episodes_per_10min | 25.67 | 22.67 | **1.13** | 1.13 | n/a |
| contact.controlled_player_episodes_per_10min | 106 | 102 | **1.04** | 1.04 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 10.33 / 16 **high** | 55.32 **high** / 66.40 **high** | 1.33 / 2 | 0.33 / 0.33 | 0 / 0 | 88.34 / 88.17 |
| 5v5_professional_vs_professional_10min_3x1 | 19.33 **high** / 17.33 **high** | 55.92 **high** / 46.73 | 1.33 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 85.38 / 83.72 |
| 11v11_professional_vs_professional_10min_3x1 | 8.67 **high** / 7 | 44.44 **low** / 45.56 | 1.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 74.77 **low** / 73.64 **low** |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 11 / 15 **high** | 49.47 / 53.63 **high** | 1.33 / 1.67 | 0.67 **high** / 0 **low** | 0 / 0 | 88.01 / 86.36 |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 8.33 **high** / 6.33 | 49.64 / 63.49 **high** | 1.33 / 2 | 0.33 / 0 **low** | 0 / 0 | 75.63 **low** / 75.30 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b60a692fbbc09b48` | |
| 2 | `91e772230b7ae737` | |
| 3 | `57a0fe053073e29e` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.27, shots_total = 26.33, ticks_simulated = 38620

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 1.33 | 4 | **2.67** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 89.99 | 89.04 | **89.51** |
| possession_pct | 49.67 | 50.33 | **50** |
| shots | 10.33 | 16 | **13.17** |
| shots_on_target | 5.67 | 11 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 16 | **13.17** |
| goals_per_shot | 0.15 | 0.26 | **0.21** |
| mean_distance_m | 9.60 | 9.83 | **9.71** |
| outside_box_pct | 17.86 | 22.75 | **20.30** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 15.99 | **13.16** |
| sot_pct | 55.32 | 66.40 | **60.86** |
| xg | 2.28 | 3.51 | **2.90** |
| xg_per_10min | 2.28 | 3.51 | **2.90** |
| xg_per_shot | 0.22 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 193.9 | 201.3 | **197.6** |
| clearances_per_10min | 3.67 | 4.67 | **4.17** |
| completion.ground_pct | 94.59 | 93.83 | **94.21** |
| completion.lofted_pct | 51.55 | 38.61 | **45.08** |
| completion.switch_pct | 44.44 | 91.67 | **68.06** |
| completion.through_pct | 87.10 | 90.69 | **88.90** |
| completion_pct | 88.34 | 88.17 | **88.25** |
| forward_share_pct | 55.23 | 54.15 | **54.69** |
| ground_share_pct | 55.86 | 54.34 | **55.10** |
| intercepted_pct | 9.48 | 8.71 | **9.10** |
| lofted_share_pct | 8.24 | 8.32 | **8.28** |
| mean_length_m | 11.56 | 11.54 | **11.55** |
| restart_passes_per_10min | 15.33 | 12.33 | **13.83** |
| switch_share_pct | 1.06 | 1.02 | **1.04** |
| through_share_pct | 35.91 | 37.35 | **36.63** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.66 | 15.33 | **15.00** |
| interceptions_per_10min | 17.66 | 18.33 | **17.99** |
| tackle_attempts_per_10min | 37.99 | 43.99 | **40.99** |
| tackle_success_pct | 64.15 | 70.61 | **67.38** |
| tackles_won_per_10min | 24.33 | 31.33 | **27.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.36 | **0.33** |
| closing_down_median_s | 0.04 | 0.09 | **0.07** |
| closing_down_unpressed_pct | 42.95 | 45.30 | **44.12** |
| pressure_share_pct | 35.14 | 29.58 | **32.36** |
| receptions_per_10min | 234.9 | 226.3 | **230.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.50 | 16.93 | **11.22** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.17** |
| high_turnovers_won_per_10min | 17.00 | 9.33 | **13.16** |
| shot_pct_of_high_turnovers | 34 | 51.46 | **42.73** |
| shots_within_10s_per_10min | 5.00 | 4.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1.33 | 1.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
| fouls_per_yellow | 3 | 4 | **3.50** |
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
| carrier_episodes_per_10min | 21.99 | 25.66 | **23.83** |
| controlled_player_episodes_per_10min | 98.64 | 98.64 | **98.64** |
| episodes_per_10min | 144.3 | 144.3 | **144.3** |
| initiated_per_10min | 75.31 | 68.98 | **72.15** |
| off_ball_episodes_per_10min | 96.64 | 96.64 | **96.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.03 | 58.33 | **56.18** |
| catches | 5.67 | 3.33 | **4.50** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 12.33 | 7 | **9.67** |
| dive.down_max_ticks | 47.67 | 38.67 | **43.17** |
| dive.down_mean_ticks | 19.32 | 21.50 | **20.41** |
| dive.duration_max_ticks | 69.67 | 56 | **62.83** |
| dive.duration_mean_ticks | 31.44 | 31.72 | **31.58** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 17.41 | 4.76 | **11.09** |
| dive.live_ball_down.airborne_ticks_per_10min | 139.0 | 70.65 | **104.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 156.3 | 72.99 | **114.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.33 | 11.33 | **17.33** |
| dive.live_ball_down_ticks | 179.7 | 84.33 | **132** |
| dive.live_ball_down_ticks_per_10min | 179.6 | 84.32 | **132.0** |
| dive.per_10min | 12.33 | 7.00 | **9.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.14 | 61.27 | **62.70** |
| excursion_mean_s | 0 | 0.06 | **0.03** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6 | 3.67 | **4.83** |
| goals_conceded | 4 | 1.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 1 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 1.79 | **1.91** |
| hands.hold_mean_s | 1.65 | 1.66 | **1.66** |
| hands.holds | 5.67 | 3.33 | **4.50** |
| line_dist_at_conceded_shot_mean_m | 3.16 | 2.12 | **2.64** |
| line_dist_max_m | 5.44 | 5.19 | **5.32** |
| line_dist_mean_m | 3.05 | 3.08 | **3.06** |
| parries | 4.33 | 1.67 | **3** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.01 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 10.33 | 5.67 | **8** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.34 | 6.70 | **6.52** |
| attacking.anchor_dist_m.forward | 13.45 | 13.45 | **13.45** |
| attacking.anchor_dist_m.goalkeeper | 1.19 | 1.12 | **1.15** |
| attacking.anchor_dist_m.midfielder | 14.81 | 15.55 | **15.18** |
| attacking.anchor_dist_shape_m.defender | 6.42 | 6.83 | **6.62** |
| attacking.anchor_dist_shape_m.forward | 9.56 | 9.71 | **9.63** |
| attacking.anchor_dist_shape_m.midfielder | 9.71 | 10.64 | **10.17** |
| attacking.bbox_area_m2 | 332.7 | 333.3 | **333.0** |
| attacking.bbox_depth_m | 20.99 | 21.02 | **21.01** |
| attacking.bbox_width_m | 15.46 | 15.47 | **15.46** |
| attacking.length_m | 20.99 | 21.02 | **21.01** |
| attacking.nearest_mate_mean_m | 10.51 | 10.52 | **10.52** |
| attacking.nearest_mate_p10_m | 3.54 | 3.35 | **3.44** |
| attacking.pct_of_open_play | 50.53 | 49.47 | **50** |
| attacking.stretch_m | 9.64 | 9.69 | **9.67** |
| attacking.width_m | 15.46 | 15.47 | **15.46** |
| defending.anchor_dist_m.defender | 7.20 | 6.74 | **6.97** |
| defending.anchor_dist_m.forward | 15.55 | 15.30 | **15.42** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.30 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.01 | 13.98 | **14.00** |
| defending.anchor_dist_shape_m.defender | 8.19 | 8.12 | **8.15** |
| defending.anchor_dist_shape_m.forward | 10.29 | 9.49 | **9.89** |
| defending.anchor_dist_shape_m.midfielder | 9.10 | 9.27 | **9.19** |
| defending.bbox_area_m2 | 256.8 | 285.8 | **271.3** |
| defending.bbox_depth_m | 16.58 | 17.46 | **17.02** |
| defending.bbox_width_m | 15.26 | 16.09 | **15.67** |
| defending.length_m | 16.58 | 17.46 | **17.02** |
| defending.line_x_std_m | 5.61 | 5.47 | **5.54** |
| defending.line_x_variance_m2 | 51.48 | 50.65 | **51.06** |
| defending.nearest_mate_mean_m | 9.29 | 9.96 | **9.63** |
| defending.nearest_mate_p10_m | 3.41 | 3.92 | **3.66** |
| defending.pct_of_open_play | 49.47 | 50.53 | **50** |
| defending.pct_outfield_behind_ball | 66.40 | 70.21 | **68.30** |
| defending.stretch_m | 8.37 | 8.81 | **8.59** |
| defending.swarm2_pct | 2.67 | 1.36 | **2.01** |
| defending.swarm3_pct | 0.08 | 0.05 | **0.06** |
| defending.width_m | 15.26 | 16.09 | **15.67** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.32 | 40.32 | **41.82** |
| counterpress_pct | 52.31 | 59.91 | **56.11** |
| forward_recovery_speed_mps_0_5s | 6.40 | 6.28 | **6.34** |
| forward_sprint_share_0_5s | 58.79 | 56.44 | **57.62** |
| forward_sprint_share_0_5s_7mps | 48.01 | 45.47 | **46.74** |
| forwards_staying_high_mean | 0.87 | 0.73 | **0.80** |
| in_shape_at_turnover_pct | 58.06 | 63.45 | **60.75** |
| mid_recovery_speed_mps_0_5s | 6.25 | 6.21 | **6.23** |
| mid_sprint_share_0_5s | 57.87 | 55.92 | **56.89** |
| mid_sprint_share_0_5s_7mps | 48.80 | 46.81 | **47.80** |
| outfield_stamina_end_permille | 904.1 | 965.4 | **934.8** |
| pct_outfield_behind_ball_at_3s | 60.97 | 69.77 | **65.37** |
| pct_outfield_behind_ball_at_6s | 65.96 | 77.78 | **71.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.34 | 14.15 | **16.75** |
| time_to_shape_s | 0.59 | 0.49 | **0.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.39 | 24.06 | **26.72** |
| time_to_shape_static_s | 0.56 | 0.49 | **0.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.15 | 22.10 | **21.63** |
| cluster_pct | 5.55 | 6.16 | **5.86** |
| depth_m | 22.46 | 22.12 | **22.29** |
| forward_options_mean | 0.23 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.22 | 12.38 | **12.30** |
| open_options_mean | 1.21 | 1.07 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.21 | 64.95 | **65.08** |
| passes_completed_tracked | 167 | 173 | **170** |
| release_pass_completed_pct | 62.64 | 73.91 | **68.27** |
| releases_per_10min | 25.66 | 19.33 | **22.49** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.66 | 4.67 | **5.17** |
| ticks_with_le1_option_pct | 59.89 | 66.32 | **63.11** |
| width_m | 14.91 | 14.88 | **14.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.41 | 14.52 | **14.47** |
| accel_gt10_pct | 49.01 | 49.19 | **49.10** |
| accel_mean_mps2 | 14.25 | 14.40 | **14.33** |
| class_time_pct.0 | 12.85 | 12.62 | **12.74** |
| class_time_pct.1 | 8.16 | 7.81 | **7.98** |
| class_time_pct.2 | 63.04 | 62.51 | **62.77** |
| class_time_pct.3 | 15.95 | 17.06 | **16.51** |
| dspeed_max_mps_per_tick | 6.06 | 6.41 | **6.24** |
| heading_change_p95_deg_per_tick_gt3mps | 5.10 | 5.16 | **5.13** |
| heading_change_pct.0_10 | 97.36 | 97.24 | **97.30** |
| heading_change_pct.10_45 | 2.63 | 2.75 | **2.69** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.81 | 15.79 | **15.80** |
| lateral_accel_mean_mps2 | 9.54 | 9.69 | **9.61** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.5 | 113.0 | **112.2** |
| side_flips_by_class.0_share_pct | 39.29 | 40.30 | **39.80** |
| side_flips_by_class.1_per_player_min | 40.07 | 34.11 | **37.09** |
| side_flips_by_class.1_share_pct | 8.98 | 7.53 | **8.25** |
| side_flips_by_class.2_per_player_min | 25.16 | 24.17 | **24.67** |
| side_flips_by_class.2_share_pct | 43.54 | 42.62 | **43.08** |
| side_flips_by_class.3_per_player_min | 18.74 | 19.69 | **19.21** |
| side_flips_by_class.3_share_pct | 8.19 | 9.54 | **8.87** |
| side_flips_cause.desired_per_player_min | 15.64 | 15.63 | **15.64** |
| side_flips_cause.filter_per_player_min | 16.49 | 15.71 | **16.10** |
| side_flips_cause.limiter_per_player_min | 1.88 | 1.67 | **1.78** |
| side_flips_cause.sampler_per_player_min | 2.44 | 2.38 | **2.41** |
| side_flips_per_player_min | 36.45 | 35.40 | **35.92** |
| side_flips_schmitt_per_player_min | 47.50 | 46.16 | **46.83** |
| side_flips_speed_ge3_per_player_min | 45.94 | 44.80 | **45.37** |
| side_flips_speed_lt3_per_player_min | 15.94 | 15.47 | **15.70** |
| speed_oscillation_pct | 5.92 | 5.85 | **5.88** |
| turn_rate_mean_deg_per_s | 120.5 | 121.8 | **121.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.35 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 12.62 | 12.35 | **12.49** |
| correction_vel_corrected_pct | 0.14 | 0.14 | **0.14** |
| correction_vel_max_mps | 13.76 | 12.49 | **13.13** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.09 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.20 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.41 | 7.41 | **7.41** |
| depth.mean_cm | 11.05 | 11.05 | **11.05** |
| depth.onset_closing_speed_mean_mps | 1.66 | 1.66 | **1.66** |
| depth.onset_closing_speed_shallow_mean_mps | 1.66 | 1.66 | **1.66** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.94 | 37.18 | **37.56** |
| dual_chaser_pct_of_loose | 23.72 | 20.89 | **22.30** |
| dual_chaser_ticks_per_min | 463.1 | 408.0 | **435.5** |
| engagers3_pct_of_carrier_ticks | 1.02 | 0.36 | **0.69** |
| engagers3_ticks_per_min | 8.53 | 2.97 | **5.75** |
| mark_steal_per_defender_min | 0.21 | 0.18 | **0.20** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.33 | 10 | **11.17** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 7.67 | 6.33 | **7** |
| headers_shot | 3.33 | 3 | **3.17** |
| jumps_gk | 11.33 | 5.67 | **8.50** |
| jumps_outfield | 25.33 | 25.33 | **25.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.01 | 17.02 | 31-46 |
| width_m | 15.46 | 15.67 | 35-48 |
| stretch_m | 9.67 | 8.59 | 7-16 |
| nearest_mate_mean_m | 10.52 | 9.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.44 | 3.66 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `db7565c8faa4511c` | |
| 2 | `1859408d8ce3c1f5` | |
| 3 | `63b2afd3e2512cb2` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.75, shots_total = 36.67, ticks_simulated = 38421.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 3 | 2.33 | **2.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 86.58 | 86.11 | **86.34** |
| possession_pct | 50.46 | 49.54 | **50** |
| shots | 19.33 | 17.33 | **18.33** |
| shots_on_target | 10.67 | 8.33 | **9.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 19.33 | 17.33 | **18.33** |
| goals_per_shot | 0.15 | 0.13 | **0.14** |
| mean_distance_m | 10.19 | 9.96 | **10.07** |
| outside_box_pct | 24.97 | 22.79 | **23.88** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 19.33 | 17.33 | **18.33** |
| sot_pct | 55.92 | 46.73 | **51.32** |
| xg | 4.05 | 3.94 | **3.99** |
| xg_per_10min | 4.05 | 3.94 | **3.99** |
| xg_per_shot | 0.21 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.3 | 175.7 | **181.0** |
| clearances_per_10min | 7.00 | 3.33 | **5.17** |
| completion.ground_pct | 93.48 | 93.67 | **93.57** |
| completion.lofted_pct | 35.34 | 37.43 | **36.38** |
| completion.switch_pct | 39.29 | 48.74 | **44.01** |
| completion.through_pct | 90.78 | 86.56 | **88.67** |
| completion_pct | 85.38 | 83.72 | **84.55** |
| forward_share_pct | 53.31 | 56.32 | **54.82** |
| ground_share_pct | 49.08 | 47.52 | **48.30** |
| intercepted_pct | 11.45 | 13.13 | **12.29** |
| lofted_share_pct | 12.14 | 13.08 | **12.61** |
| mean_length_m | 11.76 | 12.35 | **12.05** |
| restart_passes_per_10min | 12.33 | 10.00 | **11.17** |
| switch_share_pct | 2.66 | 3.28 | **2.97** |
| through_share_pct | 38.78 | 39.40 | **39.09** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.00 | 21.67 | **21.83** |
| interceptions_per_10min | 23.00 | 21.33 | **22.17** |
| tackle_attempts_per_10min | 32.33 | 30.66 | **31.50** |
| tackle_success_pct | 56.54 | 46.59 | **51.56** |
| tackles_won_per_10min | 18.33 | 14.33 | **16.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.32 | **0.32** |
| closing_down_median_s | 0.07 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 41.50 | 38.21 | **39.85** |
| pressure_share_pct | 35.35 | 35.86 | **35.60** |
| receptions_per_10min | 196.7 | 215.3 | **206.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.93 | 7.87 | **9.90** |
| goals_within_10s_per_10min | 1.33 | 1 | **1.17** |
| high_turnovers_won_per_10min | 10.33 | 12.67 | **11.50** |
| shot_pct_of_high_turnovers | 42.31 | 33.80 | **38.05** |
| shots_within_10s_per_10min | 5.00 | 4.67 | **4.83** |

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
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.00 | 19.66 | **18.83** |
| controlled_player_episodes_per_10min | 87.33 | 91.33 | **89.33** |
| episodes_per_10min | 132.3 | 132.3 | **132.3** |
| initiated_per_10min | 68.33 | 64.00 | **66.16** |
| off_ball_episodes_per_10min | 94.66 | 94.66 | **94.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.15 | 60.70 | **43.92** |
| catches | 2.33 | 7.33 | **4.83** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 10 | 13.67 | **11.83** |
| dive.down_max_ticks | 32.67 | 48.67 | **40.67** |
| dive.down_mean_ticks | 18.57 | 18.50 | **18.54** |
| dive.duration_max_ticks | 42.33 | 74 | **58.17** |
| dive.duration_mean_ticks | 26.07 | 30.54 | **28.31** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 13.00 | 9.03 | **11.01** |
| dive.live_ball_down.airborne_ticks_per_10min | 119.0 | 132.7 | **125.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 136.3 | 160.3 | **148.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.67 | 15.67 | **15.67** |
| dive.live_ball_down_ticks | 152.3 | 176 | **164.2** |
| dive.live_ball_down_ticks_per_10min | 152.3 | 176.0 | **164.2** |
| dive.per_10min | 10.00 | 13.67 | **11.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.39 | 63.50 | **57.44** |
| excursion_mean_s | 0.63 | 0 | **0.31** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3.67 | 7.67 | **5.67** |
| goals_conceded | 2.33 | 3 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.67 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.69 | 1.84 | **1.77** |
| hands.hold_mean_s | 1.39 | 1.60 | **1.50** |
| hands.holds | 3 | 7.33 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.36 | 2.58 | **2.47** |
| line_dist_max_m | 7.41 | 5.28 | **6.34** |
| line_dist_mean_m | 3.07 | 3.07 | **3.07** |
| parries | 5.33 | 4 | **4.67** |
| parry_central_rest_pct | 11.43 | 0 | **5.71** |
| pct_outside_6yd | 0.10 | 0 | **0.05** |
| pct_outside_box | 0.02 | 0 | **0.01** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 8.33 | 12 | **10.17** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.06 | 6.08 | **6.07** |
| attacking.anchor_dist_m.forward | 12.71 | 12.76 | **12.73** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.16 | **1.15** |
| attacking.anchor_dist_m.midfielder | 16.52 | 15.56 | **16.04** |
| attacking.anchor_dist_shape_m.defender | 6.35 | 6.20 | **6.28** |
| attacking.anchor_dist_shape_m.forward | 8.66 | 9.02 | **8.84** |
| attacking.anchor_dist_shape_m.midfielder | 11.50 | 10.20 | **10.85** |
| attacking.bbox_area_m2 | 359.4 | 385.6 | **372.5** |
| attacking.bbox_depth_m | 22.19 | 22.25 | **22.22** |
| attacking.bbox_width_m | 15.95 | 17.04 | **16.50** |
| attacking.length_m | 22.19 | 22.25 | **22.22** |
| attacking.nearest_mate_mean_m | 11.01 | 11.43 | **11.22** |
| attacking.nearest_mate_p10_m | 3.79 | 4.00 | **3.89** |
| attacking.pct_of_open_play | 51.15 | 48.85 | **50** |
| attacking.stretch_m | 10.14 | 10.39 | **10.26** |
| attacking.width_m | 15.95 | 17.04 | **16.50** |
| defending.anchor_dist_m.defender | 6.62 | 7.05 | **6.83** |
| defending.anchor_dist_m.forward | 16.05 | 15.98 | **16.01** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.33 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.84 | 14.49 | **15.17** |
| defending.anchor_dist_shape_m.defender | 8.12 | 8.18 | **8.15** |
| defending.anchor_dist_shape_m.forward | 9.49 | 9.94 | **9.72** |
| defending.anchor_dist_shape_m.midfielder | 10.64 | 9.04 | **9.84** |
| defending.bbox_area_m2 | 285.7 | 273.9 | **279.8** |
| defending.bbox_depth_m | 17.12 | 16.67 | **16.90** |
| defending.bbox_width_m | 16.23 | 15.99 | **16.11** |
| defending.length_m | 17.12 | 16.67 | **16.90** |
| defending.line_x_std_m | 5.57 | 5.20 | **5.39** |
| defending.line_x_variance_m2 | 51.24 | 44.51 | **47.88** |
| defending.nearest_mate_mean_m | 9.88 | 9.70 | **9.79** |
| defending.nearest_mate_p10_m | 4.00 | 4.08 | **4.04** |
| defending.pct_of_open_play | 48.85 | 51.15 | **50** |
| defending.pct_outfield_behind_ball | 66.08 | 67.16 | **66.62** |
| defending.stretch_m | 8.79 | 8.56 | **8.68** |
| defending.swarm2_pct | 0.45 | 0.59 | **0.52** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.23 | 15.99 | **16.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.33 | 40.33 | **38.83** |
| counterpress_pct | 52.79 | 52.78 | **52.79** |
| forward_recovery_speed_mps_0_5s | 6.41 | 6.57 | **6.49** |
| forward_sprint_share_0_5s | 59.33 | 60.36 | **59.85** |
| forward_sprint_share_0_5s_7mps | 47.32 | 49.28 | **48.30** |
| forwards_staying_high_mean | 0.64 | 0.73 | **0.69** |
| in_shape_at_turnover_pct | 50.12 | 55.52 | **52.82** |
| mid_recovery_speed_mps_0_5s | 6.34 | 6.49 | **6.42** |
| mid_sprint_share_0_5s | 59.74 | 61.19 | **60.47** |
| mid_sprint_share_0_5s_7mps | 49.87 | 51.64 | **50.76** |
| outfield_stamina_end_permille | 963.4 | 967.5 | **965.5** |
| pct_outfield_behind_ball_at_3s | 64.88 | 65.75 | **65.32** |
| pct_outfield_behind_ball_at_6s | 69.36 | 71.03 | **70.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.74 | 19.76 | **15.25** |
| time_to_shape_s | 0.77 | 0.70 | **0.74** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.57 | 29.64 | **26.61** |
| time_to_shape_static_s | 0.76 | 0.83 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.99 | 21.31 | **22.15** |
| cluster_pct | 4.81 | 2.76 | **3.78** |
| depth_m | 23.13 | 23.52 | **23.32** |
| forward_options_mean | 0.23 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.11 | 13.15 | **12.63** |
| open_options_mean | 1.13 | 1.12 | **1.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.98 | 60.88 | **59.43** |
| passes_completed_tracked | 157 | 140 | **148.5** |
| release_pass_completed_pct | 74.84 | 68.81 | **71.82** |
| releases_per_10min | 21.33 | 19.00 | **20.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.33 | 4.00 | **4.67** |
| ticks_with_le1_option_pct | 62.99 | 63.01 | **63.00** |
| width_m | 15.32 | 16.53 | **15.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.74 | 13.88 | **13.81** |
| accel_gt10_pct | 46.54 | 46.67 | **46.60** |
| accel_mean_mps2 | 13.66 | 13.78 | **13.72** |
| class_time_pct.0 | 12.75 | 12.61 | **12.68** |
| class_time_pct.1 | 7.26 | 7.47 | **7.37** |
| class_time_pct.2 | 62.77 | 62.54 | **62.66** |
| class_time_pct.3 | 17.22 | 17.37 | **17.30** |
| dspeed_max_mps_per_tick | 6.16 | 6.87 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 5.00 | 5.07 | **5.03** |
| heading_change_pct.0_10 | 97.40 | 97.35 | **97.37** |
| heading_change_pct.10_45 | 2.59 | 2.64 | **2.61** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.78 | 14.79 | **14.78** |
| lateral_accel_mean_mps2 | 9.15 | 9.16 | **9.15** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.6 | 105.8 | **109.7** |
| side_flips_by_class.0_share_pct | 42.78 | 40.30 | **41.54** |
| side_flips_by_class.1_per_player_min | 36.11 | 32.52 | **34.31** |
| side_flips_by_class.1_share_pct | 7.71 | 7.32 | **7.51** |
| side_flips_by_class.2_per_player_min | 22.23 | 23.09 | **22.66** |
| side_flips_by_class.2_share_pct | 41.19 | 43.56 | **42.37** |
| side_flips_by_class.3_per_player_min | 16.41 | 16.83 | **16.62** |
| side_flips_by_class.3_share_pct | 8.33 | 8.83 | **8.58** |
| side_flips_cause.desired_per_player_min | 15.77 | 14.57 | **15.17** |
| side_flips_cause.filter_per_player_min | 14.35 | 14.86 | **14.61** |
| side_flips_cause.limiter_per_player_min | 1.58 | 1.76 | **1.67** |
| side_flips_cause.sampler_per_player_min | 2.18 | 1.95 | **2.06** |
| side_flips_per_player_min | 33.88 | 33.15 | **33.51** |
| side_flips_schmitt_per_player_min | 43.82 | 43.79 | **43.81** |
| side_flips_speed_ge3_per_player_min | 43.79 | 42.05 | **42.92** |
| side_flips_speed_lt3_per_player_min | 13.52 | 14.62 | **14.07** |
| speed_oscillation_pct | 5.71 | 5.63 | **5.67** |
| turn_rate_mean_deg_per_s | 116.0 | 117.5 | **116.8** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.33 | **0.34** |
| correction_vel_corrected_p99_mps | 12.51 | 12.26 | **12.39** |
| correction_vel_corrected_pct | 0.13 | 0.12 | **0.13** |
| correction_vel_max_mps | 13.73 | 12.88 | **13.30** |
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
| depth.mean_cm | 0.78 | 0.78 | **0.78** |
| depth.onset_closing_speed_mean_mps | 6.28 | 6.28 | **6.28** |
| depth.onset_closing_speed_shallow_mean_mps | 6.28 | 6.28 | **6.28** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.11 | 35.81 | **36.46** |
| dual_chaser_pct_of_loose | 22.06 | 22.63 | **22.35** |
| dual_chaser_ticks_per_min | 420.7 | 431.6 | **426.2** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.23 | 0 | **0.12** |
| mark_steal_per_defender_min | 0.21 | 0.38 | **0.30** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.33 | 14.33 | **13.83** |
| headers_clear | 2 | 1.33 | **1.67** |
| headers_pass | 9.33 | 10.33 | **9.83** |
| headers_shot | 2 | 2.67 | **2.33** |
| jumps_gk | 7 | 11.33 | **9.17** |
| jumps_outfield | 30.33 | 27.67 | **29** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.22 | 16.90 | 31-46 |
| width_m | 16.50 | 16.11 | 35-48 |
| stretch_m | 10.26 | 8.68 | 7-16 |
| nearest_mate_mean_m | 11.22 | 9.79 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.89 | 4.04 | none published (in-possession mean near 9-10 m, estimate) |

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
| 1 | `df395bc49f29f1e5` | |
| 2 | `6994498ef36a8ef4` | |
| 3 | `72e21673b60d9eb5` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10, open_play_pct_of_ticks = 93.23, shots_total = 26, ticks_simulated = 38616

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 2.33 | 3 | **2.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 87.27 | 87.92 | **87.60** |
| possession_pct | 47.74 | 52.26 | **50** |
| shots | 11 | 15 | **13** |
| shots_on_target | 5.33 | 8 | **6.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11 | 15 | **13** |
| goals_per_shot | 0.23 | 0.19 | **0.21** |
| mean_distance_m | 10.80 | 9.27 | **10.03** |
| outside_box_pct | 31.69 | 13.23 | **22.46** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11 | 15 | **13** |
| sot_pct | 49.47 | 53.63 | **51.55** |
| xg | 2.26 | 3.61 | **2.93** |
| xg_per_10min | 2.26 | 3.61 | **2.93** |
| xg_per_shot | 0.20 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 190.3 | 210.3 | **200.3** |
| clearances_per_10min | 5.33 | 4.33 | **4.83** |
| completion.ground_pct | 92.53 | 96.76 | **94.64** |
| completion.lofted_pct | 45.88 | 30.50 | **38.19** |
| completion.switch_pct | 44.44 | 23.33 | **33.89** |
| completion.through_pct | 91.96 | 89.23 | **90.60** |
| completion_pct | 88.01 | 86.36 | **87.18** |
| forward_share_pct | 53.22 | 52.29 | **52.76** |
| ground_share_pct | 53.22 | 55.67 | **54.45** |
| intercepted_pct | 9.47 | 10.63 | **10.05** |
| lofted_share_pct | 9.70 | 11.77 | **10.73** |
| mean_length_m | 11.86 | 11.57 | **11.72** |
| restart_passes_per_10min | 13 | 14.33 | **13.67** |
| switch_share_pct | 1.98 | 1.74 | **1.86** |
| through_share_pct | 37.08 | 32.56 | **34.82** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 17.33 | **18.33** |
| interceptions_per_10min | 22.33 | 18 | **20.17** |
| tackle_attempts_per_10min | 37.67 | 38.33 | **38** |
| tackle_success_pct | 66.28 | 70.03 | **68.16** |
| tackles_won_per_10min | 24.67 | 27 | **25.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.31 | **0.32** |
| closing_down_median_s | 0.05 | 0.04 | **0.04** |
| closing_down_unpressed_pct | 47.15 | 44.86 | **46.01** |
| pressure_share_pct | 30.78 | 35.20 | **32.99** |
| receptions_per_10min | 238.7 | 224.3 | **231.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.03 | 11.57 | **7.30** |
| goals_within_10s_per_10min | 0.33 | 1.33 | **0.83** |
| high_turnovers_won_per_10min | 8.67 | 12.33 | **10.50** |
| shot_pct_of_high_turnovers | 27.61 | 39.35 | **33.48** |
| shots_within_10s_per_10min | 2.33 | 6 | **4.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 1.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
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
| carrier_episodes_per_10min | 25.67 | 22.67 | **24.17** |
| controlled_player_episodes_per_10min | 106 | 102 | **104** |
| episodes_per_10min | 147.7 | 147.7 | **147.7** |
| initiated_per_10min | 72.67 | 75 | **73.83** |
| off_ball_episodes_per_10min | 99.33 | 99.33 | **99.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.82 | 54.44 | **38.63** |
| catches | 1.67 | 2.33 | **2** |
| claims_non_save | 0.33 | 1.67 | **1** |
| dive.count | 9 | 6.67 | **7.83** |
| dive.down_max_ticks | 45.33 | 44.33 | **44.83** |
| dive.down_mean_ticks | 20.71 | 22.52 | **21.61** |
| dive.duration_max_ticks | 67.33 | 63.67 | **65.50** |
| dive.duration_mean_ticks | 28.67 | 36.99 | **32.83** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 3.70 | **7.41** |
| dive.live_ball_down.airborne_ticks_per_10min | 106 | 78.67 | **92.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 110.7 | 89.67 | **100.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.33 | 6.33 | **12.33** |
| dive.live_ball_down_ticks | 129 | 96 | **112.5** |
| dive.live_ball_down_ticks_per_10min | 129 | 96 | **112.5** |
| dive.per_10min | 9 | 6.67 | **7.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.99 | 71.25 | **64.12** |
| excursion_mean_s | 0.19 | 0.12 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 4 | **3** |
| goals_conceded | 3 | 2.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 2 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.73 | 1.92 | **1.82** |
| hands.hold_mean_s | 1.59 | 1.54 | **1.57** |
| hands.holds | 2 | 3 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.65 | 3.24 | **2.95** |
| line_dist_max_m | 5.50 | 5.34 | **5.42** |
| line_dist_mean_m | 3.05 | 3.04 | **3.05** |
| parries | 5.33 | 1.33 | **3.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.02 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 7 | 4.33 | **5.67** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.34 | 6.47 | **6.41** |
| attacking.anchor_dist_m.forward | 13.57 | 13.19 | **13.38** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 15.70 | 15.26 | **15.48** |
| attacking.anchor_dist_shape_m.defender | 6.61 | 6.48 | **6.54** |
| attacking.anchor_dist_shape_m.forward | 9.44 | 9.62 | **9.53** |
| attacking.anchor_dist_shape_m.midfielder | 10.51 | 10.23 | **10.37** |
| attacking.bbox_area_m2 | 344.9 | 358.2 | **351.5** |
| attacking.bbox_depth_m | 20.72 | 21.34 | **21.03** |
| attacking.bbox_width_m | 16.39 | 16.32 | **16.36** |
| attacking.length_m | 20.72 | 21.34 | **21.03** |
| attacking.nearest_mate_mean_m | 10.69 | 10.90 | **10.80** |
| attacking.nearest_mate_p10_m | 3.54 | 3.40 | **3.47** |
| attacking.pct_of_open_play | 49.28 | 50.72 | **50** |
| attacking.stretch_m | 9.84 | 9.98 | **9.91** |
| attacking.width_m | 16.39 | 16.32 | **16.36** |
| defending.anchor_dist_m.defender | 6.84 | 6.77 | **6.80** |
| defending.anchor_dist_m.forward | 15.84 | 15.58 | **15.71** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.36 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.61 | 14.15 | **14.38** |
| defending.anchor_dist_shape_m.defender | 8.28 | 8.29 | **8.28** |
| defending.anchor_dist_shape_m.forward | 10.02 | 9.90 | **9.96** |
| defending.anchor_dist_shape_m.midfielder | 9.92 | 9.09 | **9.51** |
| defending.bbox_area_m2 | 266.5 | 281.8 | **274.1** |
| defending.bbox_depth_m | 16.34 | 16.99 | **16.66** |
| defending.bbox_width_m | 16.03 | 16.01 | **16.02** |
| defending.length_m | 16.34 | 16.99 | **16.66** |
| defending.line_x_std_m | 5.07 | 5.47 | **5.27** |
| defending.line_x_variance_m2 | 44.27 | 50.62 | **47.44** |
| defending.nearest_mate_mean_m | 9.63 | 9.82 | **9.72** |
| defending.nearest_mate_p10_m | 3.77 | 3.55 | **3.66** |
| defending.pct_of_open_play | 50.72 | 49.28 | **50** |
| defending.pct_outfield_behind_ball | 69.16 | 65.92 | **67.54** |
| defending.stretch_m | 8.48 | 8.64 | **8.56** |
| defending.swarm2_pct | 1.94 | 2.41 | **2.17** |
| defending.swarm3_pct | 0.17 | 0.00 | **0.09** |
| defending.width_m | 16.03 | 16.01 | **16.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.67 | 37 | **37.33** |
| counterpress_pct | 48.49 | 52.05 | **50.27** |
| forward_recovery_speed_mps_0_5s | 6.24 | 6.59 | **6.41** |
| forward_sprint_share_0_5s | 56.14 | 59.45 | **57.80** |
| forward_sprint_share_0_5s_7mps | 43.94 | 49.75 | **46.84** |
| forwards_staying_high_mean | 0.77 | 0.77 | **0.77** |
| in_shape_at_turnover_pct | 46.71 | 48.64 | **47.68** |
| mid_recovery_speed_mps_0_5s | 6.29 | 6.44 | **6.37** |
| mid_sprint_share_0_5s | 57.76 | 60.19 | **58.98** |
| mid_sprint_share_0_5s_7mps | 48.29 | 51.23 | **49.76** |
| outfield_stamina_end_permille | 933 | 962.5 | **947.8** |
| pct_outfield_behind_ball_at_3s | 67.30 | 57.55 | **62.42** |
| pct_outfield_behind_ball_at_6s | 73.02 | 71.21 | **72.12** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.21 | 16.65 | **14.43** |
| time_to_shape_s | 0.74 | 0.77 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.97 | 28.82 | **27.39** |
| time_to_shape_static_s | 0.74 | 0.56 | **0.65** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.03 | 21.69 | **20.86** |
| cluster_pct | 5.09 | 6.11 | **5.60** |
| depth_m | 22.46 | 22.36 | **22.41** |
| forward_options_mean | 0.24 | 0.23 | **0.23** |
| nearest_option_dist_m | 12.19 | 12.39 | **12.29** |
| open_options_mean | 1.13 | 1.16 | **1.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.20 | 65.55 | **64.88** |
| passes_completed_tracked | 166.7 | 178.3 | **172.5** |
| release_pass_completed_pct | 78.40 | 65.51 | **71.95** |
| releases_per_10min | 20.67 | 16.33 | **18.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.67 | 3.33 | **4** |
| ticks_with_le1_option_pct | 61.79 | 62.54 | **62.17** |
| width_m | 15.89 | 15.64 | **15.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.56 | 14.75 | **14.65** |
| accel_gt10_pct | 49.80 | 49.99 | **49.89** |
| accel_mean_mps2 | 14.43 | 14.63 | **14.53** |
| class_time_pct.0 | 12.36 | 13.30 | **12.83** |
| class_time_pct.1 | 8.20 | 7.40 | **7.80** |
| class_time_pct.2 | 63.16 | 61.77 | **62.46** |
| class_time_pct.3 | 16.28 | 17.54 | **16.91** |
| dspeed_max_mps_per_tick | 6.36 | 6.52 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 5.11 | 5.19 | **5.15** |
| heading_change_pct.0_10 | 97.28 | 97.18 | **97.23** |
| heading_change_pct.10_45 | 2.71 | 2.81 | **2.76** |
| heading_change_pct.45_90 | 0.01 | 0.02 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.06 | 16.11 | **16.09** |
| lateral_accel_mean_mps2 | 9.51 | 9.63 | **9.57** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 124.3 | 111.4 | **117.8** |
| side_flips_by_class.0_share_pct | 42.04 | 40.52 | **41.28** |
| side_flips_by_class.1_per_player_min | 34.65 | 40.46 | **37.55** |
| side_flips_by_class.1_share_pct | 7.78 | 8.18 | **7.98** |
| side_flips_by_class.2_per_player_min | 24.79 | 24.78 | **24.78** |
| side_flips_by_class.2_share_pct | 42.84 | 41.89 | **42.37** |
| side_flips_by_class.3_per_player_min | 16.40 | 19.59 | **18.00** |
| side_flips_by_class.3_share_pct | 7.34 | 9.41 | **8.37** |
| side_flips_cause.desired_per_player_min | 16.81 | 15.88 | **16.34** |
| side_flips_cause.filter_per_player_min | 15.73 | 16.25 | **15.99** |
| side_flips_cause.limiter_per_player_min | 1.80 | 1.72 | **1.76** |
| side_flips_cause.sampler_per_player_min | 2.21 | 2.68 | **2.45** |
| side_flips_per_player_min | 36.54 | 36.53 | **36.54** |
| side_flips_schmitt_per_player_min | 45.28 | 45.66 | **45.47** |
| side_flips_speed_ge3_per_player_min | 46.54 | 45.98 | **46.26** |
| side_flips_speed_lt3_per_player_min | 15.19 | 16.30 | **15.75** |
| speed_oscillation_pct | 5.89 | 5.87 | **5.88** |
| turn_rate_mean_deg_per_s | 120.9 | 122.5 | **121.7** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.34 | **0.33** |
| correction_vel_corrected_p99_mps | 12.57 | 12.60 | **12.58** |
| correction_vel_corrected_pct | 0.13 | 0.14 | **0.14** |
| correction_vel_max_mps | 13.30 | 14.25 | **13.78** |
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
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0 | 0.08 | **0.04** |
| teammate.depth_mean_m | 0 | 0.04 | **0.02** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.52 | 7.52 | **7.52** |
| depth.mean_cm | 4.21 | 4.21 | **4.21** |
| depth.onset_closing_speed_mean_mps | 7.76 | 7.76 | **7.76** |
| depth.onset_closing_speed_shallow_mean_mps | 7.76 | 7.76 | **7.76** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.98 | 37.14 | **36.56** |
| dual_chaser_pct_of_loose | 22.48 | 21.82 | **22.15** |
| dual_chaser_ticks_per_min | 461.2 | 447.5 | **454.4** |
| engagers3_pct_of_carrier_ticks | 0.69 | 1.13 | **0.91** |
| engagers3_ticks_per_min | 5.67 | 8.53 | **7.10** |
| mark_steal_per_defender_min | 0.22 | 0.33 | **0.28** |
| max_simultaneous_chasers | 4.67 | 4.33 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 15.67 | **13** |
| headers_clear | 1.67 | 0.67 | **1.17** |
| headers_pass | 7.67 | 13 | **10.33** |
| headers_shot | 1 | 2 | **1.50** |
| jumps_gk | 5.67 | 5.67 | **5.67** |
| jumps_outfield | 28.33 | 27.67 | **28** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.03 | 16.66 | 31-46 |
| width_m | 16.36 | 16.02 | 35-48 |
| stretch_m | 9.91 | 8.56 | 7-16 |
| nearest_mate_mean_m | 10.80 | 9.72 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.47 | 3.66 | none published (in-possession mean near 9-10 m, estimate) |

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

