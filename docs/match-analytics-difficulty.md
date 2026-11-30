## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6f4efc66c8355c45` | 1-2 |
| 2 | `4213df94be060b1d` | 4-2 |
| 3 | `401110ad9dec749a` | 4-4 |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.72, shots_total = 33.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 3 | 2.67 | **2.83** |
| interceptions | 12 | 9.67 | **10.83** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 89.91 | 88.70 | **89.30** |
| possession_pct | 49.02 | 50.98 | **50** |
| shot_dist_mean_m | 10.55 | 10.65 | **10.60** |
| shot_in_box_pct | 72.11 | 73.11 | **72.61** |
| shots | 16 | 17.67 | **16.83** |
| shots_on_target | 9.67 | 12 | **10.83** |
| tackles_won | 13.67 | 11 | **12.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 29.96 | 55.65 | **42.80** |
| catches | 4.33 | 5.67 | **5** |
| claims_non_save | 2.33 | 2 | **2.17** |
| dive.count | 11.67 | 11.33 | **11.50** |
| dive.down_max_ticks | 46 | 42 | **44** |
| dive.down_mean_ticks | 18.86 | 18.07 | **18.46** |
| dive.duration_max_ticks | 68 | 61 | **64.50** |
| dive.duration_mean_ticks | 30.23 | 29.48 | **29.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.66 | 7.21 | **9.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 175.4 | 142.7 | **159.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 197.1 | 149.0 | **173.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 27.28 | 19.61 | **23.44** |
| dive.live_ball_down_ticks | 224.7 | 169 | **196.8** |
| dive.live_ball_down_ticks_per_10min | 224.3 | 168.6 | **196.5** |
| dive.per_10min | 11.65 | 11.31 | **11.48** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.39 | 59.04 | **58.22** |
| excursion_mean_s | 0 | 0.24 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6.67 | 7.67 | **7.17** |
| goals_conceded | 2.67 | 3 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.71 | 2.79 | **3.25** |
| line_dist_max_m | 5.36 | 5.79 | **5.57** |
| line_dist_mean_m | 3.03 | 3.07 | **3.05** |
| parries | 7 | 5 | **6** |
| parry_central_rest_pct | 4.76 | 10.32 | **7.54** |
| pct_outside_6yd | 0 | 0.07 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 12.33 | 10.67 | **11.50** |
| tips_over | 1 | 0 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.95 | 7.73 | **7.34** |
| attacking.anchor_dist_m.forward | 13.82 | 13.73 | **13.78** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 17.70 | 16.99 | **17.34** |
| attacking.anchor_dist_shape_m.defender | 7.04 | 7.73 | **7.38** |
| attacking.anchor_dist_shape_m.forward | 9.74 | 9.67 | **9.70** |
| attacking.anchor_dist_shape_m.midfielder | 12.38 | 11.16 | **11.77** |
| attacking.bbox_area_m2 | 374.8 | 344.2 | **359.5** |
| attacking.bbox_depth_m | 21.77 | 21.38 | **21.58** |
| attacking.bbox_width_m | 16.74 | 15.53 | **16.14** |
| attacking.length_m | 21.77 | 21.38 | **21.58** |
| attacking.nearest_mate_mean_m | 11.12 | 10.60 | **10.86** |
| attacking.nearest_mate_p10_m | 3.80 | 3.64 | **3.72** |
| attacking.pct_of_open_play | 51.47 | 48.53 | **50** |
| attacking.stretch_m | 10.22 | 9.79 | **10.01** |
| attacking.width_m | 16.74 | 15.53 | **16.14** |
| defending.anchor_dist_m.defender | 7.10 | 7.50 | **7.30** |
| defending.anchor_dist_m.forward | 17.35 | 16.58 | **16.96** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.39 | **1.40** |
| defending.anchor_dist_m.midfielder | 15.73 | 14.80 | **15.26** |
| defending.anchor_dist_shape_m.defender | 8.85 | 8.85 | **8.85** |
| defending.anchor_dist_shape_m.forward | 10.37 | 9.60 | **9.98** |
| defending.anchor_dist_shape_m.midfielder | 10.73 | 9.28 | **10.00** |
| defending.bbox_area_m2 | 272.6 | 287.7 | **280.2** |
| defending.bbox_depth_m | 16.80 | 17.52 | **17.16** |
| defending.bbox_width_m | 15.68 | 15.62 | **15.65** |
| defending.length_m | 16.80 | 17.52 | **17.16** |
| defending.line_x_std_m | 5.14 | 5.23 | **5.18** |
| defending.line_x_variance_m2 | 45.91 | 47.16 | **46.53** |
| defending.nearest_mate_mean_m | 9.49 | 9.72 | **9.61** |
| defending.nearest_mate_p10_m | 3.65 | 3.71 | **3.68** |
| defending.pct_of_open_play | 48.53 | 51.47 | **50** |
| defending.pct_outfield_behind_ball | 66.05 | 67.59 | **66.82** |
| defending.stretch_m | 8.58 | 8.73 | **8.66** |
| defending.swarm2_pct | 0.63 | 0.62 | **0.63** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.68 | 15.62 | **15.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.29 | 27.62 | **25.45** |
| counterpress_pct | 44.09 | 39.37 | **41.73** |
| forward_recovery_speed_mps_0_5s | 6.52 | 6.40 | **6.46** |
| forward_sprint_share_0_5s | 62.64 | 60.58 | **61.61** |
| forward_sprint_share_0_5s_7mps | 48.61 | 45.20 | **46.91** |
| forwards_staying_high_mean | 0.74 | 0.75 | **0.74** |
| in_shape_at_turnover_pct | 57.64 | 59.53 | **58.59** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.21 | **6.26** |
| mid_sprint_share_0_5s | 60.74 | 58.65 | **59.70** |
| mid_sprint_share_0_5s_7mps | 48.45 | 46.45 | **47.45** |
| outfield_stamina_end_permille | 801.8 | 842.8 | **822.3** |
| pct_outfield_behind_ball_at_3s | 59.03 | 66.27 | **62.65** |
| pct_outfield_behind_ball_at_6s | 73.21 | 71.21 | **72.21** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.27 | 12.22 | **12.75** |
| time_to_shape_s | 0.84 | 0.97 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.75 | 20.68 | **21.21** |
| time_to_shape_static_s | 0.63 | 0.91 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.13 | 20.72 | **20.42** |
| cluster_pct | 5.51 | 5.85 | **5.68** |
| depth_m | 22.56 | 22.29 | **22.43** |
| forward_options_mean | 0.25 | 0.21 | **0.23** |
| nearest_option_dist_m | 13.14 | 12.52 | **12.83** |
| open_options_mean | 1.39 | 1.26 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.00 | 74.96 | **74.48** |
| passes_completed_tracked | 159 | 151.7 | **155.3** |
| release_pass_completed_pct | 82.31 | 73.97 | **78.14** |
| releases_per_10min | 19.64 | 22.96 | **21.30** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 3.00 | 6.00 | **4.50** |
| ticks_with_le1_option_pct | 52.24 | 57.12 | **54.68** |
| width_m | 16.35 | 15.58 | **15.97** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.29 | 11.49 | **11.39** |
| accel_gt10_pct | 52.83 | 53.76 | **53.29** |
| accel_mean_mps2 | 11.23 | 11.42 | **11.33** |
| class_time_pct.0 | 12.44 | 12.38 | **12.41** |
| class_time_pct.1 | 7.58 | 7.66 | **7.62** |
| class_time_pct.2 | 65.14 | 65.36 | **65.25** |
| class_time_pct.3 | 14.84 | 14.59 | **14.71** |
| dspeed_max_mps_per_tick | 4.28 | 4.47 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.46 | 3.49 | **3.48** |
| heading_change_pct.0_10 | 99.38 | 99.33 | **99.35** |
| heading_change_pct.10_45 | 0.60 | 0.64 | **0.62** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 20.36 | 20.85 | **20.61** |
| lateral_accel_mean_mps2 | 8.53 | 8.69 | **8.61** |
| reversals_per_player_min | 0 | 0.03 | **0.01** |
| side_flips_by_class.0_per_player_min | 126.6 | 125.0 | **125.8** |
| side_flips_by_class.0_share_pct | 38.26 | 37.12 | **37.69** |
| side_flips_by_class.1_per_player_min | 46.36 | 51.65 | **49.01** |
| side_flips_by_class.1_share_pct | 8.56 | 9.51 | **9.03** |
| side_flips_by_class.2_per_player_min | 28.02 | 28.46 | **28.24** |
| side_flips_by_class.2_share_pct | 44.36 | 44.57 | **44.47** |
| side_flips_by_class.3_per_player_min | 24.50 | 25.17 | **24.83** |
| side_flips_by_class.3_share_pct | 8.82 | 8.80 | **8.81** |
| side_flips_cause.desired_per_player_min | 18.13 | 17.36 | **17.75** |
| side_flips_cause.filter_per_player_min | 18.76 | 19.78 | **19.27** |
| side_flips_cause.limiter_per_player_min | 2.01 | 2.50 | **2.25** |
| side_flips_cause.sampler_per_player_min | 2.25 | 2.07 | **2.16** |
| side_flips_per_player_min | 41.15 | 41.70 | **41.43** |
| side_flips_schmitt_per_player_min | 40.91 | 42.89 | **41.90** |
| side_flips_speed_ge3_per_player_min | 53.81 | 53.89 | **53.85** |
| side_flips_speed_lt3_per_player_min | 13.70 | 15.08 | **14.39** |
| speed_oscillation_pct | 4.67 | 4.78 | **4.72** |
| turn_rate_mean_deg_per_s | 105.5 | 107.5 | **106.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.36 | 2.36 | **2.36** |
| any.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| any.stuck_pairs | 6 | 6 | **6** |
| any.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| any.ticks_per_min | 21.87 | 21.87 | **21.87** |
| correction_vel_corrected_p50_mps | 0.81 | 0.65 | **0.73** |
| correction_vel_corrected_p99_mps | 13.12 | 13.20 | **13.16** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 14.06 | 13.94 | **14.00** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.08** |
| opponent.depth_max_m | 0.06 | 0.06 | **0.06** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.33 | 2.33 | **2.33** |
| opponent.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| opponent.stuck_pairs | 6 | 6 | **6** |
| opponent.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| opponent.ticks_per_min | 21.87 | 21.87 | **21.87** |
| teammate.depth_max_m | 0.05 | 0 | **0.02** |
| teammate.depth_mean_m | 0.03 | 0 | **0.01** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.27 | 0 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 10.87 | 10.87 | **10.87** |
| depth.carrier_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.carrier_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.jostle_pair_ticks_per_10min | 836.2 | 836.2 | **836.2** |
| depth.max_cm | 6.03 | 6.03 | **6.03** |
| depth.mean_cm | 0.77 | 0.77 | **0.77** |
| depth.onset_closing_speed_deep_mean_mps | 3.39 | 3.39 | **3.39** |
| depth.onset_closing_speed_mean_mps | 1.50 | 1.50 | **1.50** |
| depth.onset_closing_speed_shallow_mean_mps | 1.45 | 1.45 | **1.45** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 2 | 2 | **2** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.93 | 35.65 | **35.79** |
| dual_chaser_pct_of_loose | 19.44 | 19.16 | **19.30** |
| dual_chaser_ticks_per_min | 397.5 | 391.4 | **394.5** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.17 | 0.57 | **0.37** |
| mark_steal_per_defender_min | 0.38 | 0.11 | **0.25** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 7 | **7.83** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 4.33 | 1.67 | **3** |
| headers_shot | 3 | 4.33 | **3.67** |
| jumps_gk | 10.67 | 10.33 | **10.50** |
| jumps_outfield | 19 | 16.67 | **17.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.58 | 17.16 | 31-46 |
| width_m | 16.14 | 15.65 | 35-48 |
| stretch_m | 10.01 | 8.66 | 7-16 |
| nearest_mate_mean_m | 10.86 | 9.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.72 | 3.68 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 9 / 6 | 7 / 11 | 10 / 4 |
| aerial.headers_clear | 2 / 1 | 1 / 1 | 1 / 1 |
| aerial.headers_pass | 6 / 0 | 2 / 4 | 5 / 1 |
| aerial.headers_shot | 1 / 5 | 4 / 6 | 4 / 2 |
| aerial.jumps_gk | 16 / 4 | 10 / 15 | 6 / 12 |
| aerial.jumps_outfield | 22 / 19 | 18 / 19 | 17 / 12 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.15 / 0.15 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 2.90 / 2.90 | 1.90 / 1.90 | 2.29 / 2.29 |
| collision.any.stuck_mean_ticks | 26.64 / 26.64 | 23 / 23 | 20 / 20 |
| collision.any.stuck_pairs | 11 / 11 | 2 / 2 | 5 / 5 |
| collision.any.ticks_gt1cm_per_min | 14.60 / 14.60 | 2.60 / 2.60 | 3.19 / 3.19 |
| collision.any.ticks_per_min | 35.80 / 35.80 | 10.59 / 10.59 | 19.22 / 19.22 |
| collision.correction_vel_corrected_p50_mps | 0.86 / 0.56 | 1.19 / 0.94 | 0.38 / 0.44 |
| collision.correction_vel_corrected_p99_mps | 12.70 / 13.60 | 13.13 / 13.26 | 13.53 / 12.74 |
| collision.correction_vel_corrected_pct | 0.14 / 0.12 | 0.06 / 0.07 | 0.08 / 0.08 |
| collision.correction_vel_max_mps | 14.58 / 14.21 | 13.38 / 14.35 | 14.23 / 13.27 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.12 / 0.10 | 0.05 / 0.06 | 0.06 / 0.07 |
| collision.opponent.depth_max_m | 0.15 / 0.15 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 2.80 / 2.80 | 1.90 / 1.90 | 2.29 / 2.29 |
| collision.opponent.stuck_mean_ticks | 26.64 / 26.64 | 23 / 23 | 20 / 20 |
| collision.opponent.stuck_pairs | 11 / 11 | 2 / 2 | 5 / 5 |
| collision.opponent.ticks_gt1cm_per_min | 14.60 / 14.60 | 2.60 / 2.60 | 3.19 / 3.19 |
| collision.opponent.ticks_per_min | 35.80 / 35.80 | 10.59 / 10.59 | 19.22 / 19.22 |
| collision.teammate.depth_max_m | 0.15 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0.08 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0.70 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0.80 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 20.60 / 20.60 | 3.50 / 3.50 | 8.50 / 8.50 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 3 / 3 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 6 / 6 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 962 / 962 | 638.4 / 638.4 | 908.2 / 908.2 |
| collisions.depth.max_cm | 14.78 / 14.78 | 1.76 / 1.76 | 1.53 / 1.53 |
| collisions.depth.mean_cm | 1.05 / 1.05 | 0.69 / 0.69 | 0.57 / 0.57 |
| collisions.depth.onset_closing_speed_deep_mean_mps | 3.39 / 3.39 | NaN / NaN | NaN / NaN |
| collisions.depth.onset_closing_speed_mean_mps | 1.28 / 1.28 | 1.29 / 1.29 | 1.93 / 1.93 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.12 / 1.12 | 1.29 / 1.29 | 1.93 / 1.93 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 3 / 3 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 6 / 6 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 3 / 3 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 6 / 6 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 39.33 / 36.34 | 34.81 / 36.02 | 33.65 / 34.57 |
| coord.dual_chaser_pct_of_loose | 19.90 / 17.23 | 18.62 / 20.80 | 19.82 / 19.44 |
| coord.dual_chaser_ticks_per_min | 411 / 356 | 380.4 / 425.1 | 400.9 / 393.3 |
| coord.engagers3_pct_of_carrier_ticks | 0.06 / 0.20 | 0 / 0 | 0 / 0.04 |
| coord.engagers3_ticks_per_min | 0.50 / 1.40 | 0 / 0 | 0 / 0.30 |
| coord.mark_steal_per_defender_min | 0.32 / 0 | 0.48 / 0.11 | 0.34 / 0.23 |
| coord.max_simultaneous_chasers | 4 / 4 | 5 / 4 | 5 / 4 |
| gk.catch_share_pct | 47.37 / 71.43 | 30 / 53.85 | 12.50 / 41.67 |
| gk.catches | 9 / 5 | 3 / 7 | 1 / 5 |
| gk.claims_non_save | 1 / 0 | 5 / 3 | 1 / 3 |
| gk.dive.count | 15 / 5 | 11 / 16 | 9 / 13 |
| gk.dive.down_max_ticks | 49 / 40 | 38 / 38 | 51 / 48 |
| gk.dive.down_mean_ticks | 18.80 / 20.40 | 17.55 / 17.44 | 20.22 / 16.38 |
| gk.dive.duration_max_ticks | 74 / 56 | 54 / 54 | 76 / 73 |
| gk.dive.duration_mean_ticks | 31.87 / 31.80 | 28.27 / 26.94 | 30.56 / 29.69 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 6.67 / 0 | 9.09 / 6.25 | 22.22 / 15.38 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 202 / 67 | 175.8 / 169.8 | 148.4 / 191.2 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 235 / 73 | 198.8 / 175.8 | 157.3 / 198.2 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 25 / 4 | 21.98 / 13.99 | 34.85 / 40.83 |
| gk.dive.live_ball_down_ticks | 260 / 77 | 221 / 190 | 193 / 240 |
| gk.dive.live_ball_down_ticks_per_10min | 260 / 77 | 220.8 / 189.8 | 192.2 / 239.0 |
| gk.dive.per_10min | 15 / 5 | 10.99 / 15.98 | 8.96 / 12.95 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 59.80 / 62.60 | 52.36 / 54.69 | 60 / 59.85 |
| gk.excursion_mean_s | 0 / 0.55 | 0 / 0 | 0 / 0.18 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.gathers | 10 / 5 | 8 / 10 | 2 / 8 |
| gk.goals_conceded | 2 / 1 | 2 / 4 | 4 / 4 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 1 | 1 / 2 | 3 / 2 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 4.01 / 3.18 | 3.99 / 2.56 | 3.14 / 2.64 |
| gk.line_dist_max_m | 5.23 / 6.42 | 5.49 / 5.32 | 5.35 / 5.62 |
| gk.line_dist_mean_m | 2.99 / 3.08 | 3.04 / 3.05 | 3.07 / 3.06 |
| gk.parries | 8 / 2 | 6 / 6 | 7 / 7 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 16.67 | 14.29 / 14.29 |
| gk.pct_outside_6yd | 0 / 0.18 | 0 / 0 | 0 / 0.03 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 1 | 0 / 0 |
| gk.rush_count | 0 / 2 | 0 / 0 | 0 / 1 |
| gk.rush_per_10min | 0 / 2 | 0 / 0 | 0 / 1.00 |
| gk.saves | 19 / 7 | 10 / 13 | 8 / 12 |
| gk.tips_over | 2 / 0 | 1 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 1 / 0 | 1 / 1 |
| match.goals | 1 / 2 | 4 / 2 | 4 / 4 |
| match.interceptions | 9 / 8 | 10 / 15 | 17 / 6 |
| match.offsides | 0 / 2 | 2 / 1 | 3 / 0 |
| match.passes_completed_pct | 90.78 / 88.32 | 89.39 / 89.90 | 89.55 / 87.86 |
| match.possession_pct | 45.42 / 54.58 | 51.77 / 48.23 | 49.85 / 50.15 |
| match.shot_dist_mean_m | 11.40 / 10.62 | 9.66 / 11.17 | 10.60 / 10.15 |
| match.shot_in_box_pct | 57.14 / 76.19 | 86.96 / 76.47 | 72.22 / 66.67 |
| match.shots | 7 / 21 | 23 / 17 | 18 / 15 |
| match.shots_on_target | 5 / 15 | 13 / 10 | 11 / 11 |
| match.tackles_won | 11 / 12 | 17 / 9 | 13 / 12 |
| move.accel_from_pos_mean_mps2 | 11.41 / 11.24 | 11.15 / 11.58 | 11.32 / 11.65 |
| move.accel_gt10_pct | 53.08 / 52.46 | 52.15 / 54.11 | 53.25 / 54.71 |
| move.accel_mean_mps2 | 11.33 / 11.19 | 11.10 / 11.50 | 11.27 / 11.58 |
| move.class_time_pct.0 | 12.08 / 12.92 | 12.95 / 11.64 | 12.28 / 12.59 |
| move.class_time_pct.1 | 8.08 / 7.23 | 7.09 / 8.27 | 7.59 / 7.49 |
| move.class_time_pct.2 | 65.62 / 64.98 | 64.49 / 65.50 | 65.30 / 65.61 |
| move.class_time_pct.3 | 14.22 / 14.87 | 15.47 / 14.58 | 14.83 / 14.32 |
| move.dspeed_max_mps_per_tick | 4.31 / 4.20 | 4.17 / 4.46 | 4.37 / 4.75 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.47 / 3.50 | 3.45 / 3.49 | 3.47 / 3.49 |
| move.heading_change_pct.0_10 | 99.32 / 99.32 | 99.44 / 99.32 | 99.37 / 99.36 |
| move.heading_change_pct.10_45 | 0.65 / 0.64 | 0.54 / 0.66 | 0.60 / 0.61 |
| move.heading_change_pct.45_90 | 0.03 / 0.03 | 0.02 / 0.02 | 0.03 / 0.03 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0 / 0 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 21.57 / 20.61 | 19.72 / 20.36 | 19.80 / 21.59 |
| move.lateral_accel_mean_mps2 | 8.46 / 8.61 | 8.50 / 8.66 | 8.61 / 8.80 |
| move.reversals_per_player_min | 0 / 0.04 | 0 / 0 | 0 / 0.04 |
| move.side_flips_by_class.0_per_player_min | 128.4 / 123.6 | 132.4 / 128.3 | 119.0 / 123.1 |
| move.side_flips_by_class.0_share_pct | 36.83 / 38.89 | 40.58 / 36.83 | 37.36 / 35.63 |
| move.side_flips_by_class.1_per_player_min | 46.55 / 48.15 | 46.28 / 52.24 | 46.26 / 54.57 |
| move.side_flips_by_class.1_share_pct | 8.94 / 8.48 | 7.77 / 10.65 | 8.97 / 9.40 |
| move.side_flips_by_class.2_per_player_min | 29.12 / 27.69 | 28.12 / 26.96 | 26.81 / 30.72 |
| move.side_flips_by_class.2_share_pct | 45.39 / 43.81 | 42.95 / 43.54 | 44.75 / 46.35 |
| move.side_flips_by_class.3_per_player_min | 26.18 / 24.37 | 23.79 / 24.96 | 23.52 / 26.18 |
| move.side_flips_by_class.3_share_pct | 8.84 / 8.82 | 8.71 / 8.97 | 8.92 / 8.62 |
| move.side_flips_cause.desired_per_player_min | 19.49 / 17.29 | 19.22 / 16.64 | 15.69 / 18.14 |
| move.side_flips_cause.filter_per_player_min | 18.11 / 19.59 | 19.20 / 19.54 | 18.98 / 20.20 |
| move.side_flips_cause.limiter_per_player_min | 2.36 / 2.14 | 1.72 / 2.38 | 1.93 / 2.97 |
| move.side_flips_cause.sampler_per_player_min | 2.14 / 2.04 | 2.10 / 2.00 | 2.51 / 2.17 |
| move.side_flips_per_player_min | 42.11 / 41.07 | 42.24 / 40.56 | 39.12 / 43.48 |
| move.side_flips_schmitt_per_player_min | 41.05 / 42.63 | 41.18 / 42.26 | 40.51 / 43.80 |
| move.side_flips_speed_ge3_per_player_min | 52.92 / 54.33 | 56.50 / 51.88 | 52.03 / 55.45 |
| move.side_flips_speed_lt3_per_player_min | 16.74 / 14.00 | 12.23 / 14.61 | 12.13 / 16.62 |
| move.speed_oscillation_pct | 4.79 / 4.76 | 4.69 / 4.73 | 4.52 / 4.86 |
| move.turn_rate_mean_deg_per_s | 104.8 / 107.1 | 104.6 / 106.7 | 107.2 / 108.8 |
| shape.attacking.anchor_dist_m.defender | 6.64 / 7.87 | 6.55 / 7.87 | 7.68 / 7.46 |
| shape.attacking.anchor_dist_m.forward | 15.53 / 12.50 | 13.22 / 14.34 | 12.72 / 14.36 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.23 / 1.13 | 1.17 / 1.18 | 1.12 / 1.17 |
| shape.attacking.anchor_dist_m.midfielder | 18.89 / 18.49 | 16.64 / 16.06 | 17.56 / 16.41 |
| shape.attacking.anchor_dist_shape_m.defender | 6.92 / 8.18 | 6.99 / 7.20 | 7.22 / 7.80 |
| shape.attacking.anchor_dist_shape_m.forward | 9.74 / 9.09 | 9.51 / 9.91 | 9.97 / 10.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 13.19 / 12.52 | 11.25 / 9.91 | 12.71 / 11.05 |
| shape.attacking.bbox_area_m2 | 362.8 / 386.8 | 399.1 / 317.7 | 362.6 / 328.1 |
| shape.attacking.bbox_depth_m | 20.78 / 23.59 | 22.85 / 20.01 | 21.68 / 20.55 |
| shape.attacking.bbox_width_m | 16.94 / 16.21 | 17.04 / 15.17 | 16.23 / 15.22 |
| shape.attacking.length_m | 20.78 / 23.59 | 22.85 / 20.01 | 21.68 / 20.55 |
| shape.attacking.nearest_mate_mean_m | 10.94 / 11.41 | 11.48 / 10.09 | 10.92 / 10.30 |
| shape.attacking.nearest_mate_p10_m | 3.95 / 3.68 | 3.77 / 3.61 | 3.67 / 3.64 |
| shape.attacking.pct_of_open_play | 51.21 / 48.79 | 53.27 / 46.73 | 49.93 / 50.07 |
| shape.attacking.stretch_m | 10.02 / 10.64 | 10.60 / 9.29 | 10.06 / 9.44 |
| shape.attacking.width_m | 16.94 / 16.21 | 17.04 / 15.17 | 16.23 / 15.22 |
| shape.defending.anchor_dist_m.defender | 7.45 / 7.61 | 6.81 / 7.38 | 7.04 / 7.52 |
| shape.defending.anchor_dist_m.forward | 19.15 / 15.56 | 16.78 / 16.56 | 16.12 / 17.60 |
| shape.defending.anchor_dist_m.goalkeeper | 1.49 / 1.31 | 1.39 / 1.42 | 1.37 / 1.45 |
| shape.defending.anchor_dist_m.midfielder | 17.40 / 14.84 | 14.40 / 15.10 | 15.38 / 14.47 |
| shape.defending.anchor_dist_shape_m.defender | 9.18 / 8.43 | 8.55 / 8.76 | 8.82 / 9.37 |
| shape.defending.anchor_dist_shape_m.forward | 10.95 / 8.58 | 10.05 / 9.79 | 10.10 / 10.42 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.28 / 8.92 | 9.28 / 9.36 | 10.63 / 9.55 |
| shape.defending.bbox_area_m2 | 231.4 / 327.7 | 307.1 / 271.8 | 279.3 / 263.6 |
| shape.defending.bbox_depth_m | 14.70 / 19.28 | 18.58 / 17.17 | 17.12 / 16.11 |
| shape.defending.bbox_width_m | 15.04 / 16.05 | 16.01 / 15.14 | 15.99 / 15.66 |
| shape.defending.length_m | 14.70 / 19.28 | 18.58 / 17.17 | 17.12 / 16.11 |
| shape.defending.line_x_std_m | 4.45 / 5.81 | 5.70 / 5.23 | 5.27 / 4.65 |
| shape.defending.line_x_variance_m2 | 36.61 / 56.61 | 53.74 / 47.23 | 47.38 / 37.63 |
| shape.defending.nearest_mate_mean_m | 8.61 / 10.31 | 10.08 / 9.53 | 9.80 / 9.31 |
| shape.defending.nearest_mate_p10_m | 3.20 / 3.98 | 3.64 / 3.80 | 4.11 / 3.35 |
| shape.defending.pct_of_open_play | 48.79 / 51.21 | 46.73 / 53.27 | 50.07 / 49.93 |
| shape.defending.pct_outfield_behind_ball | 62.57 / 71.94 | 67.15 / 65.37 | 68.41 / 65.46 |
| shape.defending.stretch_m | 7.85 / 9.34 | 9.16 / 8.55 | 8.73 / 8.31 |
| shape.defending.swarm2_pct | 0.16 / 0.29 | 0.80 / 0.72 | 0.93 / 0.86 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 15.04 / 16.05 | 16.01 / 15.14 | 15.99 / 15.66 |
| support.carrier_pct_of_open_play | 17.32 / 22.40 | 21.50 / 19.06 | 21.57 / 20.68 |
| support.cluster_pct | 4.14 / 4.77 | 4.56 / 5.33 | 7.84 / 7.45 |
| support.depth_m | 21.72 / 23.81 | 24.04 / 22.04 | 21.94 / 21.02 |
| support.forward_options_mean | 0.25 / 0.20 | 0.28 / 0.22 | 0.21 / 0.22 |
| support.nearest_option_dist_m | 13.09 / 12.71 | 13.18 / 12.38 | 13.16 / 12.48 |
| support.open_options_mean | 1.42 / 1.30 | 1.37 / 1.26 | 1.39 / 1.21 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 72.73 / 74.19 | 71.43 / 75.86 | 77.85 / 74.84 |
| support.passes_completed_tracked | 165 / 155 | 154 / 145 | 158 / 155 |
| support.release_pass_completed_pct | 90 / 85.71 | 80 / 76.19 | 76.92 / 60 |
| support.releases_per_10min | 20 / 23 | 24.98 / 20.98 | 13.94 / 24.90 |
| support.run_abandon_per_10min | 0 / 1 | 0 / 1.00 | 0 / 0 |
| support.runs_in_behind_per_10min | 1 / 10 | 5.99 / 5.99 | 1.99 / 1.99 |
| support.ticks_with_le1_option_pct | 51.15 / 54.77 | 54.07 / 55.90 | 51.51 / 60.70 |
| support.width_m | 16.64 / 16.17 | 16.58 / 15.66 | 15.84 / 14.91 |
| trans.count_per_10min | 20 / 23 | 26.97 / 29.97 | 22.90 / 29.88 |
| trans.counterpress_pct | 40 / 34.78 | 44.44 / 36.67 | 47.83 / 46.67 |
| trans.forward_recovery_speed_mps_0_5s | 6.72 / 6.55 | 6.53 / 6.21 | 6.31 / 6.44 |
| trans.forward_sprint_share_0_5s | 66.65 / 63.47 | 60.91 / 55.55 | 60.38 / 62.73 |
| trans.forward_sprint_share_0_5s_7mps | 52.99 / 49.06 | 47.06 / 40.16 | 45.78 / 46.38 |
| trans.forwards_staying_high_mean | 0.64 / 0.73 | 0.92 / 0.69 | 0.67 / 0.82 |
| trans.in_shape_at_turnover_pct | 43.75 / 78.26 | 62.50 / 69.57 | 66.67 / 30.77 |
| trans.mid_recovery_speed_mps_0_5s | 6.53 / 6.22 | 6.14 / 6.03 | 6.28 / 6.39 |
| trans.mid_sprint_share_0_5s | 64.75 / 59.25 | 57.03 / 55.19 | 60.45 / 61.50 |
| trans.mid_sprint_share_0_5s_7mps | 52.19 / 48.99 | 45.11 / 41.90 | 48.06 / 48.46 |
| trans.outfield_stamina_end_permille | 714.5 / 861 | 802 / 837.5 | 889 / 829.8 |
| trans.pct_outfield_behind_ball_at_3s | 57.14 / 76.32 | 61.11 / 60.53 | 58.82 / 61.96 |
| trans.pct_outfield_behind_ball_at_6s | 77.27 / 68.18 | 64.58 / 75 | 77.78 / 70.45 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 20 / 0 | 11.11 / 23.33 | 8.70 / 13.33 |
| trans.time_to_shape_s | 1.29 / 0.39 | 0.54 / 0.94 | 0.69 / 1.56 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 25 / 8.70 | 18.52 / 33.33 | 21.74 / 20 |
| trans.time_to_shape_static_s | 0.96 / 0.34 | 0.52 / 1.57 | 0.41 / 0.82 |

GK scenario field: not present in the public state.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2af487210a6edd01` | 0-0 |
| 2 | `05831ea3aeef2bf4` | 1-2 |
| 3 | `7306539e3bcfbbeb` | 1-2 |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 95.34, shots_total = 32, ticks_simulated = 37769.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 1.33 | **1** |
| interceptions | 16.33 | 18.33 | **17.33** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.08 | 88.68 | **87.38** |
| possession_pct | 46.83 | 53.17 | **50** |
| shot_dist_mean_m | 11.24 | 11.31 | **11.27** |
| shot_in_box_pct | 53.43 | 59.84 | **56.64** |
| shots | 14.33 | 17.67 | **16** |
| shots_on_target | 8.33 | 6.67 | **7.50** |
| tackles_won | 8.67 | 8.67 | **8.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.87 | 56.94 | **46.91** |
| catches | 3.33 | 6.67 | **5** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 9 | 10 | **9.50** |
| dive.down_max_ticks | 41 | 40.67 | **40.83** |
| dive.down_mean_ticks | 16.44 | 17.95 | **17.19** |
| dive.duration_max_ticks | 60 | 58 | **59** |
| dive.duration_mean_ticks | 29.82 | 31.17 | **30.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 6.06 | 3.70 | **4.88** |
| dive.live_ball_down.airborne_ticks_per_10min | 123.7 | 118.7 | **121.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 143 | 125.3 | **134.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.33 | 15 | **22.67** |
| dive.live_ball_down_ticks | 173.3 | 140.3 | **156.8** |
| dive.live_ball_down_ticks_per_10min | 173.3 | 140.3 | **156.8** |
| dive.per_10min | 9 | 10 | **9.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.89 | 62.35 | **60.12** |
| excursion_mean_s | 0.72 | 0.21 | **0.46** |
| excursions_gt1s_per_10min | 0.67 | 0 | **0.33** |
| gathers | 4.67 | 7 | **5.83** |
| goals_conceded | 1.33 | 0.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 1.89 | 2.30 | **2.10** |
| line_dist_max_m | 7.79 | 5.60 | **6.69** |
| line_dist_mean_m | 3.02 | 3.06 | **3.04** |
| parries | 5.67 | 3.67 | **4.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.17 | 0.04 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1 | 0.33 | **0.67** |
| saves | 9.67 | 11 | **10.33** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.20 | 7.31 | **7.25** |
| attacking.anchor_dist_m.forward | 14.36 | 13.95 | **14.15** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.17 | **1.19** |
| attacking.anchor_dist_m.midfielder | 16.60 | 16.54 | **16.57** |
| attacking.anchor_dist_shape_m.defender | 7.14 | 7.18 | **7.16** |
| attacking.anchor_dist_shape_m.forward | 10.16 | 10.28 | **10.22** |
| attacking.anchor_dist_shape_m.midfielder | 11.11 | 11.15 | **11.13** |
| attacking.bbox_area_m2 | 348.8 | 363.3 | **356.0** |
| attacking.bbox_depth_m | 21.07 | 21.63 | **21.35** |
| attacking.bbox_width_m | 16.12 | 16.42 | **16.27** |
| attacking.length_m | 21.07 | 21.63 | **21.35** |
| attacking.nearest_mate_mean_m | 10.68 | 10.89 | **10.79** |
| attacking.nearest_mate_p10_m | 3.71 | 3.83 | **3.77** |
| attacking.pct_of_open_play | 46.83 | 53.17 | **50** |
| attacking.stretch_m | 9.86 | 10.11 | **9.99** |
| attacking.width_m | 16.12 | 16.42 | **16.27** |
| defending.anchor_dist_m.defender | 7.65 | 7.07 | **7.36** |
| defending.anchor_dist_m.forward | 17.31 | 15.59 | **16.45** |
| defending.anchor_dist_m.goalkeeper | 1.45 | 1.40 | **1.42** |
| defending.anchor_dist_m.midfielder | 16.17 | 15.05 | **15.61** |
| defending.anchor_dist_shape_m.defender | 8.83 | 8.37 | **8.60** |
| defending.anchor_dist_shape_m.forward | 10.88 | 9.88 | **10.38** |
| defending.anchor_dist_shape_m.midfielder | 11.04 | 10.04 | **10.54** |
| defending.bbox_area_m2 | 281.2 | 302.0 | **291.6** |
| defending.bbox_depth_m | 16.91 | 18.60 | **17.75** |
| defending.bbox_width_m | 16.19 | 16.00 | **16.10** |
| defending.length_m | 16.91 | 18.60 | **17.75** |
| defending.line_x_std_m | 5.47 | 5.86 | **5.67** |
| defending.line_x_variance_m2 | 49.55 | 57.38 | **53.46** |
| defending.nearest_mate_mean_m | 9.61 | 10.02 | **9.82** |
| defending.nearest_mate_p10_m | 3.46 | 3.64 | **3.55** |
| defending.pct_of_open_play | 53.17 | 46.83 | **50** |
| defending.pct_outfield_behind_ball | 64.88 | 64.95 | **64.91** |
| defending.stretch_m | 8.74 | 9.17 | **8.96** |
| defending.swarm2_pct | 0.70 | 0.29 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.19 | 16.00 | **16.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 26.67 | **28.67** |
| counterpress_pct | 46.90 | 43.33 | **45.12** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.46 | **6.38** |
| forward_sprint_share_0_5s | 59.18 | 62.45 | **60.82** |
| forward_sprint_share_0_5s_7mps | 44.40 | 47.22 | **45.81** |
| forwards_staying_high_mean | 0.74 | 0.70 | **0.72** |
| in_shape_at_turnover_pct | 64.87 | 46.63 | **55.75** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.36 | **6.31** |
| mid_sprint_share_0_5s | 59.55 | 61.39 | **60.47** |
| mid_sprint_share_0_5s_7mps | 46.74 | 47.74 | **47.24** |
| outfield_stamina_end_permille | 813.6 | 795.5 | **804.5** |
| pct_outfield_behind_ball_at_3s | 65.99 | 60.89 | **63.44** |
| pct_outfield_behind_ball_at_6s | 63.84 | 67.34 | **65.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.32 | 20.44 | **17.38** |
| time_to_shape_s | 0.60 | 1.12 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.17 | 25.56 | **24.86** |
| time_to_shape_static_s | 0.61 | 0.92 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.95 | 22.21 | **21.08** |
| cluster_pct | 6.50 | 5.88 | **6.19** |
| depth_m | 21.74 | 22.13 | **21.94** |
| forward_options_mean | 0.26 | 0.21 | **0.24** |
| nearest_option_dist_m | 12.49 | 12.54 | **12.52** |
| open_options_mean | 1.32 | 1.27 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.66 | 65.35 | **66.50** |
| passes_completed_tracked | 123.7 | 146.7 | **135.2** |
| release_pass_completed_pct | 65.19 | 75.98 | **70.59** |
| releases_per_10min | 20 | 20.33 | **20.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 4.33 | **4.33** |
| ticks_with_le1_option_pct | 55.20 | 56.50 | **55.85** |
| width_m | 15.47 | 15.63 | **15.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.09 | 11.14 | **11.12** |
| accel_gt10_pct | 52.11 | 51.80 | **51.96** |
| accel_mean_mps2 | 11.04 | 11.09 | **11.06** |
| class_time_pct.0 | 11.96 | 12.76 | **12.36** |
| class_time_pct.1 | 8.24 | 7.04 | **7.64** |
| class_time_pct.2 | 66.02 | 66.22 | **66.12** |
| class_time_pct.3 | 13.78 | 13.98 | **13.88** |
| dspeed_max_mps_per_tick | 4.17 | 4.18 | **4.18** |
| heading_change_p95_deg_per_tick_gt3mps | 3.42 | 3.47 | **3.44** |
| heading_change_pct.0_10 | 99.42 | 99.38 | **99.40** |
| heading_change_pct.10_45 | 0.56 | 0.59 | **0.58** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.78 | 18.36 | **18.07** |
| lateral_accel_mean_mps2 | 8.36 | 8.49 | **8.43** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.4 | 113.0 | **114.2** |
| side_flips_by_class.0_share_pct | 36.21 | 37.43 | **36.82** |
| side_flips_by_class.1_per_player_min | 49.83 | 46.84 | **48.34** |
| side_flips_by_class.1_share_pct | 10.79 | 8.59 | **9.69** |
| side_flips_by_class.2_per_player_min | 25.42 | 26.42 | **25.92** |
| side_flips_by_class.2_share_pct | 44.01 | 45.45 | **44.73** |
| side_flips_by_class.3_per_player_min | 24.95 | 23.47 | **24.21** |
| side_flips_by_class.3_share_pct | 8.99 | 8.53 | **8.76** |
| side_flips_cause.desired_per_player_min | 15.53 | 15.81 | **15.67** |
| side_flips_cause.filter_per_player_min | 18.68 | 18.72 | **18.70** |
| side_flips_cause.limiter_per_player_min | 1.93 | 2.11 | **2.02** |
| side_flips_cause.sampler_per_player_min | 1.99 | 1.88 | **1.93** |
| side_flips_per_player_min | 38.13 | 38.52 | **38.32** |
| side_flips_schmitt_per_player_min | 40.29 | 40.15 | **40.22** |
| side_flips_speed_ge3_per_player_min | 49.70 | 50.44 | **50.07** |
| side_flips_speed_lt3_per_player_min | 12.20 | 12.27 | **12.24** |
| speed_oscillation_pct | 4.54 | 4.60 | **4.57** |
| turn_rate_mean_deg_per_s | 103.9 | 103.4 | **103.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.40 | 1.40 | **1.40** |
| any.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| any.ticks_per_min | 17.20 | 17.20 | **17.20** |
| correction_vel_corrected_p50_mps | 0.57 | 0.67 | **0.62** |
| correction_vel_corrected_p99_mps | 12.72 | 13.00 | **12.86** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.12 | 13.19 | **13.15** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.40 | 1.40 | **1.40** |
| opponent.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| opponent.ticks_per_min | 17.20 | 17.20 | **17.20** |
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
| depth.carrier_episode_mean_ticks | 19.06 | 19.06 | **19.06** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 688 | 688 | **688** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.65 | 0.65 | **0.65** |
| depth.onset_closing_speed_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.onset_closing_speed_shallow_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.84 | 37.01 | **36.43** |
| dual_chaser_pct_of_loose | 20.48 | 20.00 | **20.24** |
| dual_chaser_ticks_per_min | 408.8 | 399.9 | **404.3** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.57 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.40 | 0.35 | **0.37** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 10.33 | **10** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 5.67 | 8 | **6.83** |
| headers_shot | 3 | 1.67 | **2.33** |
| jumps_gk | 10.33 | 10.33 | **10.33** |
| jumps_outfield | 16.33 | 17.33 | **16.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.35 | 17.75 | 31-46 |
| width_m | 16.27 | 16.10 | 35-48 |
| stretch_m | 9.99 | 8.96 | 7-16 |
| nearest_mate_mean_m | 10.79 | 9.82 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.77 | 3.55 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 9 / 10 | 10 / 9 | 10 / 12 |
| aerial.headers_clear | 0 / 1 | 1 / 0 | 2 / 1 |
| aerial.headers_pass | 7 / 7 | 5 / 8 | 5 / 9 |
| aerial.headers_shot | 2 / 2 | 4 / 1 | 3 / 2 |
| aerial.jumps_gk | 9 / 9 | 9 / 13 | 13 / 9 |
| aerial.jumps_outfield | 16 / 15 | 17 / 17 | 16 / 20 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.00 / 0.00 |
| collision.any.events_per_min | 1.30 / 1.30 | 0.70 / 0.70 | 2.20 / 2.20 |
| collision.any.stuck_mean_ticks | 25.80 / 25.80 | 23 / 23 | 19.62 / 19.62 |
| collision.any.stuck_pairs | 5 / 5 | 6 / 6 | 8 / 8 |
| collision.any.ticks_gt1cm_per_min | 5.10 / 5.10 | 6 / 6 | 0.20 / 0.20 |
| collision.any.ticks_per_min | 15.80 / 15.80 | 14.20 / 14.20 | 21.60 / 21.60 |
| collision.correction_vel_corrected_p50_mps | 0.52 / 0.40 | 0.53 / 0.56 | 0.65 / 1.04 |
| collision.correction_vel_corrected_p99_mps | 13.07 / 12.78 | 12.26 / 12.72 | 12.83 / 13.50 |
| collision.correction_vel_corrected_pct | 0.09 / 0.08 | 0.09 / 0.10 | 0.05 / 0.07 |
| collision.correction_vel_max_mps | 13.39 / 12.79 | 13.13 / 12.97 | 12.83 / 13.81 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 / 0.06 | 0.07 / 0.08 | 0.04 / 0.06 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.00 / 0.00 |
| collision.opponent.events_per_min | 1.30 / 1.30 | 0.70 / 0.70 | 2.20 / 2.20 |
| collision.opponent.stuck_mean_ticks | 25.80 / 25.80 | 23 / 23 | 19.62 / 19.62 |
| collision.opponent.stuck_pairs | 5 / 5 | 6 / 6 | 8 / 8 |
| collision.opponent.ticks_gt1cm_per_min | 5.10 / 5.10 | 6 / 6 | 0.20 / 0.20 |
| collision.opponent.ticks_per_min | 15.80 / 15.80 | 14.20 / 14.20 | 21.60 / 21.60 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 3.67 / 3.67 | 38 / 38 | 15.50 / 15.50 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 707 / 707 | 500 / 500 | 857 / 857 |
| collisions.depth.max_cm | 1.78 / 1.78 | 1.76 / 1.76 | 1.78 / 1.78 |
| collisions.depth.mean_cm | 0.72 / 0.72 | 0.74 / 0.74 | 0.48 / 0.48 |
| collisions.depth.onset_closing_speed_mean_mps | 1.96 / 1.96 | 0.52 / 0.52 | 1.66 / 1.66 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.96 / 1.96 | 0.52 / 0.52 | 1.66 / 1.66 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 36.18 / 37.35 | 36.06 / 36.84 | 35.29 / 36.84 |
| coord.dual_chaser_pct_of_loose | 21.86 / 19.53 | 20.01 / 19.02 | 19.57 / 21.44 |
| coord.dual_chaser_ticks_per_min | 432.7 / 386.5 | 389.1 / 370 | 404.5 / 443.2 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0.08 / 0 | 0.13 / 0 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0.70 / 0 | 1 / 0 |
| coord.mark_steal_per_defender_min | 0.38 / 0.13 | 0.21 / 0.57 | 0.59 / 0.35 |
| coord.max_simultaneous_chasers | 4 / 4 | 5 / 4 | 4 / 5 |
| gk.catch_share_pct | 27.27 / 60 | 50 / 73.33 | 33.33 / 37.50 |
| gk.catches | 3 / 6 | 3 / 11 | 4 / 3 |
| gk.claims_non_save | 2 / 1 | 2 / 0 | 0 / 0 |
| gk.dive.count | 8 / 6 | 8 / 15 | 11 / 9 |
| gk.dive.down_max_ticks | 38 / 30 | 38 / 31 | 47 / 61 |
| gk.dive.down_mean_ticks | 13.88 / 14.33 | 16.25 / 21.73 | 19.18 / 17.78 |
| gk.dive.duration_max_ticks | 54 / 39 | 54 / 39 | 72 / 96 |
| gk.dive.duration_mean_ticks | 30.75 / 32.17 | 27.62 / 29 | 31.09 / 32.33 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 1 |
| gk.dive.in_goal_scored_pct | 0 / 0 | 0 / 0 | 18.18 / 11.11 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 122 / 70 | 110 / 160 | 139 / 126 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 159 / 76 | 114 / 164 | 156 / 136 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 15 / 5 | 52 / 23 | 24 / 17 |
| gk.dive.live_ball_down_ticks | 174 / 81 | 166 / 187 | 180 / 153 |
| gk.dive.live_ball_down_ticks_per_10min | 174 / 81 | 166 / 187 | 180 / 153 |
| gk.dive.per_10min | 8 / 6 | 8 / 15 | 11 / 9 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 54.12 / 65.50 | 53.38 / 58.33 | 66.18 / 63.22 |
| gk.excursion_mean_s | 1.20 / 0.63 | 0 / 0 | 0.95 / 0 |
| gk.excursions_gt1s_per_10min | 1 / 0 | 0 / 0 | 1 / 0 |
| gk.gathers | 5 / 7 | 5 / 11 | 4 / 3 |
| gk.goals_conceded | 0 / 0 | 2 / 1 | 2 / 1 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 0 | 1 / 0 | 1 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 0 / 0 | 2.73 / 1.99 | 2.95 / 4.93 |
| gk.line_dist_max_m | 7.69 / 6.05 | 5.35 / 5.48 | 10.31 / 5.27 |
| gk.line_dist_mean_m | 3.00 / 3.11 | 3.06 / 3.05 | 3.01 / 3.03 |
| gk.parries | 6 / 2 | 3 / 4 | 8 / 5 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.pct_outside_6yd | 0.20 / 0.11 | 0 / 0 | 0.32 / 0 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 1 / 1 | 0 / 0 | 2 / 0 |
| gk.rush_per_10min | 1 / 1 | 0 / 0 | 2 / 0 |
| gk.saves | 11 / 10 | 6 / 15 | 12 / 8 |
| gk.tips_over | 2 / 2 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 0 / 0 | 1 / 2 | 1 / 2 |
| match.interceptions | 18 / 21 | 14 / 12 | 17 / 22 |
| match.offsides | 2 / 2 | 0 / 0 | 0 / 3 |
| match.passes_completed_pct | 83.43 / 89.25 | 88.69 / 90.43 | 86.13 / 86.36 |
| match.possession_pct | 41.91 / 58.09 | 47.95 / 52.05 | 50.63 / 49.37 |
| match.shot_dist_mean_m | 11.81 / 11.25 | 10.70 / 11.74 | 11.20 / 10.95 |
| match.shot_in_box_pct | 40 / 61.11 | 63.16 / 50 | 57.14 / 68.42 |
| match.shots | 10 / 18 | 19 / 16 | 14 / 19 |
| match.shots_on_target | 5 / 6 | 15 / 7 | 5 / 7 |
| match.tackles_won | 12 / 11 | 6 / 6 | 8 / 9 |
| move.accel_from_pos_mean_mps2 | 11.37 / 11.17 | 10.79 / 11.07 | 11.11 / 11.18 |
| move.accel_gt10_pct | 53.47 / 52.35 | 50.72 / 51.15 | 52.15 / 51.91 |
| move.accel_mean_mps2 | 11.30 / 11.10 | 10.76 / 11.03 | 11.05 / 11.13 |
| move.class_time_pct.0 | 11.58 / 13.29 | 11.82 / 12.58 | 12.47 / 12.40 |
| move.class_time_pct.1 | 8.89 / 6.44 | 8.39 / 7.22 | 7.44 / 7.47 |
| move.class_time_pct.2 | 66.42 / 66.91 | 65.54 / 66.13 | 66.10 / 65.62 |
| move.class_time_pct.3 | 13.11 / 13.36 | 14.25 / 14.07 | 13.99 / 14.51 |
| move.dspeed_max_mps_per_tick | 4.61 / 4.81 | 3.58 / 4.09 | 4.33 / 3.64 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.47 / 3.46 | 3.38 / 3.49 | 3.41 / 3.45 |
| move.heading_change_pct.0_10 | 99.39 / 99.38 | 99.45 / 99.34 | 99.42 / 99.43 |
| move.heading_change_pct.10_45 | 0.59 / 0.59 | 0.53 / 0.64 | 0.56 / 0.54 |
| move.heading_change_pct.45_90 | 0.03 / 0.03 | 0.02 / 0.02 | 0.02 / 0.02 |
| move.heading_change_pct.gt90 | 0.00 / 0 | 0.00 / 0.00 | 0 / 0 |
| move.heading_sign_flips_per_player_min | 18.75 / 20.07 | 17.31 / 17.25 | 17.28 / 17.76 |
| move.lateral_accel_mean_mps2 | 8.55 / 8.74 | 8.27 / 8.27 | 8.26 / 8.47 |
| move.reversals_per_player_min | 0.02 / 0 | 0.02 / 0.02 | 0 / 0 |
| move.side_flips_by_class.0_per_player_min | 116.3 / 124.2 | 116.2 / 112.0 | 113.7 / 102.7 |
| move.side_flips_by_class.0_share_pct | 33.94 / 39.57 | 37.26 / 38.68 | 37.44 / 34.05 |
| move.side_flips_by_class.1_per_player_min | 54.46 / 49.40 | 47.97 / 39.94 | 47.07 / 51.17 |
| move.side_flips_by_class.1_share_pct | 12.20 / 7.63 | 10.92 / 7.91 | 9.25 / 10.22 |
| move.side_flips_by_class.2_per_player_min | 26.79 / 28.03 | 24.40 / 24.45 | 25.08 / 26.79 |
| move.side_flips_by_class.2_share_pct | 44.83 / 44.94 | 43.40 / 44.40 | 43.79 / 47.00 |
| move.side_flips_by_class.3_per_player_min | 27.33 / 24.57 | 21.77 / 23.33 | 25.75 / 22.50 |
| move.side_flips_by_class.3_share_pct | 9.03 / 7.87 | 8.42 / 9.01 | 9.52 / 8.73 |
| move.side_flips_cause.desired_per_player_min | 16.07 / 17.71 | 15.53 / 15.35 | 14.99 / 14.35 |
| move.side_flips_cause.filter_per_player_min | 19.45 / 19.69 | 17.95 / 17.83 | 18.62 / 18.64 |
| move.side_flips_cause.limiter_per_player_min | 2.10 / 2.44 | 1.66 / 1.46 | 2.04 / 2.42 |
| move.side_flips_cause.sampler_per_player_min | 2.06 / 1.88 | 1.70 / 1.78 | 2.20 / 1.98 |
| move.side_flips_per_player_min | 39.69 / 41.73 | 36.85 / 36.43 | 37.86 / 37.40 |
| move.side_flips_schmitt_per_player_min | 40.89 / 41.69 | 39.87 / 39.67 | 40.10 / 39.10 |
| move.side_flips_speed_ge3_per_player_min | 50.74 / 55.14 | 49.16 / 47.67 | 49.20 / 48.50 |
| move.side_flips_speed_lt3_per_player_min | 14.59 / 12.96 | 10.35 / 11.42 | 11.66 / 12.43 |
| move.speed_oscillation_pct | 4.73 / 4.75 | 4.45 / 4.51 | 4.44 / 4.53 |
| move.turn_rate_mean_deg_per_s | 107.1 / 106.0 | 101.8 / 102.7 | 102.7 / 101.6 |
| shape.attacking.anchor_dist_m.defender | 7.02 / 7.57 | 6.67 / 6.49 | 7.90 / 7.86 |
| shape.attacking.anchor_dist_m.forward | 14.55 / 12.97 | 14.00 / 14.37 | 14.52 / 14.50 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.22 / 1.15 | 1.18 / 1.20 | 1.23 / 1.17 |
| shape.attacking.anchor_dist_m.midfielder | 17.78 / 18.72 | 16.59 / 14.43 | 15.44 / 16.48 |
| shape.attacking.anchor_dist_shape_m.defender | 6.57 / 6.92 | 7.02 / 6.87 | 7.84 / 7.75 |
| shape.attacking.anchor_dist_shape_m.forward | 10.34 / 9.77 | 9.97 / 10.08 | 10.18 / 10.98 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.97 / 13.00 | 11.14 / 9.30 | 9.23 / 11.14 |
| shape.attacking.bbox_area_m2 | 353.0 / 369.8 | 363.7 / 365.6 | 329.7 / 354.5 |
| shape.attacking.bbox_depth_m | 20.46 / 22.43 | 22.77 / 21.50 | 19.97 / 20.97 |
| shape.attacking.bbox_width_m | 16.80 / 16.05 | 15.56 / 16.92 | 16.01 / 16.27 |
| shape.attacking.length_m | 20.46 / 22.43 | 22.77 / 21.50 | 19.97 / 20.97 |
| shape.attacking.nearest_mate_mean_m | 10.68 / 10.92 | 11.03 / 11.10 | 10.35 / 10.66 |
| shape.attacking.nearest_mate_p10_m | 3.70 / 3.61 | 3.93 / 4.11 | 3.49 / 3.76 |
| shape.attacking.pct_of_open_play | 43.87 / 56.13 | 47.28 / 52.72 | 49.35 / 50.65 |
| shape.attacking.stretch_m | 9.85 / 10.22 | 10.16 / 10.17 | 9.58 / 9.95 |
| shape.attacking.width_m | 16.80 / 16.05 | 15.56 / 16.92 | 16.01 / 16.27 |
| shape.defending.anchor_dist_m.defender | 7.80 / 6.97 | 7.87 / 6.97 | 7.28 / 7.26 |
| shape.defending.anchor_dist_m.forward | 18.53 / 14.36 | 15.98 / 15.97 | 17.42 / 16.45 |
| shape.defending.anchor_dist_m.goalkeeper | 1.45 / 1.32 | 1.36 / 1.48 | 1.52 / 1.41 |
| shape.defending.anchor_dist_m.midfielder | 18.63 / 15.46 | 15.89 / 13.72 | 14.01 / 15.96 |
| shape.defending.anchor_dist_shape_m.defender | 8.96 / 7.63 | 8.65 / 8.33 | 8.88 / 9.16 |
| shape.defending.anchor_dist_shape_m.forward | 11.07 / 9.83 | 10.54 / 9.80 | 11.04 / 10.03 |
| shape.defending.anchor_dist_shape_m.midfielder | 13.31 / 10.97 | 10.94 / 8.31 | 8.89 / 10.84 |
| shape.defending.bbox_area_m2 | 263.9 / 297.7 | 269.8 / 298.0 | 309.9 / 310.2 |
| shape.defending.bbox_depth_m | 15.48 / 19.09 | 17.65 / 18.24 | 17.60 / 18.46 |
| shape.defending.bbox_width_m | 16.08 / 15.37 | 15.37 / 16.06 | 17.11 / 16.58 |
| shape.defending.length_m | 15.48 / 19.09 | 17.65 / 18.24 | 17.60 / 18.46 |
| shape.defending.line_x_std_m | 5.27 / 6.17 | 5.39 / 5.68 | 5.75 / 5.72 |
| shape.defending.line_x_variance_m2 | 46.51 / 60.62 | 48.21 / 54.28 | 53.94 / 57.23 |
| shape.defending.nearest_mate_mean_m | 9.13 / 9.92 | 9.60 / 9.91 | 10.11 / 10.23 |
| shape.defending.nearest_mate_p10_m | 2.98 / 3.67 | 3.71 / 3.66 | 3.68 / 3.60 |
| shape.defending.pct_of_open_play | 56.13 / 43.87 | 52.72 / 47.28 | 50.65 / 49.35 |
| shape.defending.pct_outfield_behind_ball | 63.64 / 65.53 | 69.56 / 63.27 | 61.42 / 66.05 |
| shape.defending.stretch_m | 8.31 / 9.10 | 8.75 / 9.13 | 9.17 / 9.28 |
| shape.defending.swarm2_pct | 0.91 / 0.29 | 0.67 / 0.11 | 0.50 / 0.46 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 16.08 / 15.37 | 15.37 / 16.06 | 17.11 / 16.58 |
| support.carrier_pct_of_open_play | 18.10 / 24.91 | 21.12 / 21.36 | 20.62 / 20.36 |
| support.cluster_pct | 3.31 / 5.50 | 5.44 / 3.60 | 10.74 / 8.56 |
| support.depth_m | 21.53 / 22.83 | 23.14 / 21.93 | 20.56 / 21.64 |
| support.forward_options_mean | 0.35 / 0.20 | 0.24 / 0.25 | 0.19 / 0.19 |
| support.nearest_option_dist_m | 12.13 / 12.74 | 12.74 / 12.17 | 12.61 / 12.70 |
| support.open_options_mean | 1.33 / 1.15 | 1.24 / 1.37 | 1.39 / 1.29 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 68 / 69.01 | 66.13 / 64.54 | 68.85 / 62.50 |
| support.passes_completed_tracked | 125 / 171 | 124 / 141 | 122 / 128 |
| support.release_pass_completed_pct | 46.67 / 82.35 | 72.73 / 75 | 76.19 / 70.59 |
| support.releases_per_10min | 16 / 17 | 23 / 25 | 21 / 19 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 1 |
| support.runs_in_behind_per_10min | 3 / 5 | 5 / 2 | 5 / 6 |
| support.ticks_with_le1_option_pct | 55.33 / 62.95 | 59.97 / 50.07 | 50.31 / 56.47 |
| support.width_m | 15.72 / 15.44 | 14.80 / 16.42 | 15.88 / 15.01 |
| trans.count_per_10min | 33 / 30 | 29 / 25 | 30 / 25 |
| trans.counterpress_pct | 42.42 / 50 | 48.28 / 36 | 50 / 44 |
| trans.forward_recovery_speed_mps_0_5s | 6.20 / 6.50 | 6.16 / 6.69 | 6.55 / 6.18 |
| trans.forward_sprint_share_0_5s | 58.59 / 64.22 | 56.26 / 68.41 | 62.68 / 54.73 |
| trans.forward_sprint_share_0_5s_7mps | 42.21 / 47.92 | 41.86 / 52.29 | 49.12 / 41.47 |
| trans.forwards_staying_high_mean | 0.75 / 0.79 | 0.60 / 0.73 | 0.86 / 0.60 |
| trans.in_shape_at_turnover_pct | 61.29 / 34.62 | 66.67 / 63.16 | 66.67 / 42.11 |
| trans.mid_recovery_speed_mps_0_5s | 6.04 / 6.49 | 6.31 / 6.31 | 6.43 / 6.28 |
| trans.mid_sprint_share_0_5s | 55.44 / 64.54 | 61.10 / 62.45 | 62.13 / 57.19 |
| trans.mid_sprint_share_0_5s_7mps | 41.01 / 51.66 | 49.01 / 46.95 | 50.21 / 44.60 |
| trans.outfield_stamina_end_permille | 834 / 777.8 | 739.8 / 757.5 | 867 / 851.2 |
| trans.pct_outfield_behind_ball_at_3s | 62 / 64.58 | 69.79 / 61.84 | 66.18 / 56.25 |
| trans.pct_outfield_behind_ball_at_6s | 59.38 / 64.29 | 75 / 72.73 | 57.14 / 65 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 6.06 / 13.33 | 6.90 / 24 | 30 / 24 |
| trans.time_to_shape_s | 0.79 / 1.70 | 0.52 / 0.67 | 0.50 / 0.98 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 15.15 / 16.67 | 20.69 / 28 | 36.67 / 32 |
| trans.time_to_shape_static_s | 0.97 / 1.27 | 0.38 / 0.62 | 0.47 / 0.86 |

GK scenario field: not present in the public state.

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c44027b0343d457` | 0-2 |
| 2 | `553f085eb8c1a6db` | 0-1 |
| 3 | `9e2d4509cd3b8fec` | 0-1 |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.27, shots_total = 11, ticks_simulated = 37012

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 1.33 | **0.67** |
| interceptions | 18.33 | 23 | **20.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.97 | 82.46 | **82.22** |
| possession_pct | 50.92 | 49.08 | **50** |
| shot_dist_mean_m | 12.95 | 11.57 | **12.26** |
| shot_in_box_pct | 88.89 | 100 | **94.44** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 2.67 | **2.33** |
| tackles_won | 9.33 | 9 | **9.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 3 | 2.67 | **2.83** |
| dive.down_max_ticks | 51.67 | 39.67 | **45.67** |
| dive.down_mean_ticks | 31.44 | 24.72 | **28.08** |
| dive.duration_max_ticks | 75 | 54 | **64.50** |
| dive.duration_mean_ticks | 44.61 | 35.56 | **40.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 44.44 | 0 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.67 | 32.67 | **35.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40 | 42 | **41** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 0.33 | **0.83** |
| dive.live_ball_down_ticks | 41.33 | 42.33 | **41.83** |
| dive.live_ball_down_ticks_per_10min | 41.33 | 42.33 | **41.83** |
| dive.per_10min | 3 | 2.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.50 | 67.11 | **79.81** |
| excursion_mean_s | 0.97 | 0.93 | **0.95** |
| excursions_gt1s_per_10min | 1.67 | 0.67 | **1.17** |
| gathers | 1.67 | 2 | **1.83** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.84 | 0 | **1.92** |
| line_dist_max_m | 8.66 | 7.40 | **8.03** |
| line_dist_mean_m | 4.50 | 4.53 | **4.51** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.73 | 0.66 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.67 | 4.33 | **4.50** |
| rush_per_10min | 4.67 | 4.33 | **4.50** |
| saves | 2.33 | 2.33 | **2.33** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.67 | 21.47 | **20.57** |
| attacking.anchor_dist_m.forward | 25.83 | 23.50 | **24.66** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.69 | 16.95 | **16.82** |
| attacking.anchor_dist_shape_m.defender | 15.42 | 16.01 | **15.72** |
| attacking.anchor_dist_shape_m.forward | 19.90 | 18.49 | **19.20** |
| attacking.anchor_dist_shape_m.midfielder | 9.82 | 10.14 | **9.98** |
| attacking.bbox_area_m2 | 1861.0 | 1935.5 | **1898.3** |
| attacking.bbox_depth_m | 41.24 | 41.09 | **41.17** |
| attacking.bbox_width_m | 44.03 | 45.85 | **44.94** |
| attacking.length_m | 41.24 | 41.09 | **41.17** |
| attacking.nearest_mate_mean_m | 11.64 | 11.89 | **11.77** |
| attacking.nearest_mate_p10_m | 5.33 | 5.41 | **5.37** |
| attacking.pct_of_open_play | 50.66 | 49.34 | **50** |
| attacking.stretch_m | 19.09 | 19.45 | **19.27** |
| attacking.width_m | 44.03 | 45.85 | **44.94** |
| defending.anchor_dist_m.defender | 18.30 | 19.42 | **18.86** |
| defending.anchor_dist_m.forward | 29.00 | 27.09 | **28.04** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.90 | 18.04 | **17.97** |
| defending.anchor_dist_shape_m.defender | 16.78 | 16.82 | **16.80** |
| defending.anchor_dist_shape_m.forward | 20.93 | 19.74 | **20.33** |
| defending.anchor_dist_shape_m.midfielder | 10.17 | 10.35 | **10.26** |
| defending.bbox_area_m2 | 1459.7 | 1426.8 | **1443.2** |
| defending.bbox_depth_m | 37.25 | 35.97 | **36.61** |
| defending.bbox_width_m | 37.55 | 37.69 | **37.62** |
| defending.length_m | 37.25 | 35.97 | **36.61** |
| defending.line_x_std_m | 5.74 | 5.35 | **5.55** |
| defending.line_x_variance_m2 | 61.60 | 52.81 | **57.20** |
| defending.nearest_mate_mean_m | 10.25 | 9.99 | **10.12** |
| defending.nearest_mate_p10_m | 5.17 | 4.77 | **4.97** |
| defending.pct_of_open_play | 49.34 | 50.66 | **50** |
| defending.pct_outfield_behind_ball | 69.19 | 71.02 | **70.10** |
| defending.stretch_m | 16.55 | 16.29 | **16.42** |
| defending.swarm2_pct | 0.10 | 0.41 | **0.26** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.55 | 37.69 | **37.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.33 | 18.33 | **20.83** |
| counterpress_pct | 44.42 | 50.97 | **47.70** |
| forward_recovery_speed_mps_0_5s | 7.02 | 7.08 | **7.05** |
| forward_sprint_share_0_5s | 67.85 | 69.55 | **68.70** |
| forward_sprint_share_0_5s_7mps | 57.16 | 57.51 | **57.33** |
| forwards_staying_high_mean | 1.60 | 1.37 | **1.49** |
| in_shape_at_turnover_pct | 61.37 | 62.88 | **62.13** |
| mid_recovery_speed_mps_0_5s | 6.58 | 6.61 | **6.60** |
| mid_sprint_share_0_5s | 63.29 | 61.95 | **62.62** |
| mid_sprint_share_0_5s_7mps | 51.70 | 49.27 | **50.48** |
| outfield_stamina_end_permille | 900.9 | 903.9 | **902.4** |
| pct_outfield_behind_ball_at_3s | 66.64 | 68.44 | **67.54** |
| pct_outfield_behind_ball_at_6s | 67.89 | 78.10 | **72.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.04 | 1.85 | **4.44** |
| time_to_shape_s | 1.21 | 1.26 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.46 | 14.62 | **20.04** |
| time_to_shape_static_s | 1.07 | 1.10 | **1.08** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.27 | 16.50 | **16.89** |
| cluster_pct | 6.35 | 5.72 | **6.03** |
| depth_m | 40.26 | 39.75 | **40.01** |
| forward_options_mean | 0.55 | 0.54 | **0.55** |
| nearest_option_dist_m | 13.10 | 13.32 | **13.21** |
| open_options_mean | 3.49 | 3.26 | **3.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.71 | 70.32 | **71.01** |
| passes_completed_tracked | 121.3 | 109.3 | **115.3** |
| release_pass_completed_pct | 60 | 49.29 | **54.64** |
| releases_per_10min | 3.33 | 5.33 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.33 | 1 | **1.67** |
| ticks_with_le1_option_pct | 21.09 | 21.89 | **21.49** |
| width_m | 43.83 | 45.22 | **44.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.64 | 9.64 | **9.64** |
| accel_gt10_pct | 46.33 | 46.39 | **46.36** |
| accel_mean_mps2 | 9.61 | 9.61 | **9.61** |
| class_time_pct.0 | 6.24 | 6.04 | **6.14** |
| class_time_pct.1 | 2.83 | 3.01 | **2.92** |
| class_time_pct.2 | 70.63 | 71.93 | **71.28** |
| class_time_pct.3 | 20.30 | 19.02 | **19.66** |
| dspeed_max_mps_per_tick | 4.16 | 4.07 | **4.12** |
| heading_change_p95_deg_per_tick_gt3mps | 3.12 | 3.13 | **3.12** |
| heading_change_pct.0_10 | 99.72 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.23 | 9.92 | **10.07** |
| lateral_accel_mean_mps2 | 7.06 | 7.17 | **7.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.3 | 101.6 | **101.9** |
| side_flips_by_class.0_share_pct | 27.44 | 26.88 | **27.16** |
| side_flips_by_class.1_per_player_min | 49.47 | 50.10 | **49.78** |
| side_flips_by_class.1_share_pct | 5.98 | 6.65 | **6.32** |
| side_flips_by_class.2_per_player_min | 16.52 | 16.00 | **16.26** |
| side_flips_by_class.2_share_pct | 50.18 | 50.54 | **50.36** |
| side_flips_by_class.3_per_player_min | 18.79 | 19.07 | **18.93** |
| side_flips_by_class.3_share_pct | 16.40 | 15.93 | **16.16** |
| side_flips_cause.desired_per_player_min | 7.32 | 7.17 | **7.25** |
| side_flips_cause.filter_per_player_min | 13.87 | 13.62 | **13.75** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.05 | **1.07** |
| side_flips_cause.sampler_per_player_min | 0.97 | 0.93 | **0.95** |
| side_flips_per_player_min | 23.25 | 22.78 | **23.01** |
| side_flips_schmitt_per_player_min | 35.12 | 34.11 | **34.62** |
| side_flips_speed_ge3_per_player_min | 26.24 | 25.92 | **26.08** |
| side_flips_speed_lt3_per_player_min | 12.15 | 11.01 | **11.58** |
| speed_oscillation_pct | 3.25 | 3.23 | **3.24** |
| turn_rate_mean_deg_per_s | 82.83 | 82.88 | **82.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.67 | 1.67 | **1.67** |
| any.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| any.stuck_pairs | 7 | 7 | **7** |
| any.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| any.ticks_per_min | 19.77 | 19.77 | **19.77** |
| correction_vel_corrected_p50_mps | 0.52 | 0.55 | **0.54** |
| correction_vel_corrected_p99_mps | 13.16 | 12.96 | **13.06** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.04** |
| correction_vel_max_mps | 13.62 | 13.89 | **13.75** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.67 | 1.67 | **1.67** |
| opponent.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| opponent.stuck_pairs | 7 | 7 | **7** |
| opponent.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| opponent.ticks_per_min | 19.77 | 19.77 | **19.77** |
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
| depth.carrier_episode_mean_ticks | 12.23 | 12.23 | **12.23** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 759.3 | 759.3 | **759.3** |
| depth.max_cm | 1.72 | 1.72 | **1.72** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.onset_closing_speed_shallow_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.24 | 42.83 | **42.53** |
| dual_chaser_pct_of_loose | 14.85 | 14.76 | **14.80** |
| dual_chaser_ticks_per_min | 350.3 | 348.5 | **349.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.14 | 0.29 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.33 | 15 | **15.17** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 12.33 | 13.67 | **13** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 1.33 | 2.33 | **1.83** |
| jumps_outfield | 35 | 31.67 | **33.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.17 | 36.61 | 31-46 |
| width_m | 44.94 | 37.62 | 35-48 |
| stretch_m | 19.27 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 11.77 | 10.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.37 | 4.97 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 14 / 8 | 19 / 21 | 13 / 16 |
| aerial.headers_clear | 0 / 0 | 3 / 0 | 0 / 1 |
| aerial.headers_pass | 12 / 8 | 14 / 19 | 11 / 14 |
| aerial.headers_shot | 2 / 0 | 2 / 2 | 2 / 1 |
| aerial.jumps_gk | 1 / 0 | 1 / 4 | 2 / 3 |
| aerial.jumps_outfield | 35 / 28 | 41 / 38 | 29 / 29 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 1 / 1 | 2 / 2 | 2 / 2 |
| collision.any.stuck_mean_ticks | 18 / 18 | 21.40 / 21.40 | 26.86 / 26.86 |
| collision.any.stuck_pairs | 4 / 4 | 10 / 10 | 7 / 7 |
| collision.any.ticks_gt1cm_per_min | 2.90 / 2.90 | 6.60 / 6.60 | 5.30 / 5.30 |
| collision.any.ticks_per_min | 9 / 9 | 25.50 / 25.50 | 24.80 / 24.80 |
| collision.correction_vel_corrected_p50_mps | 0.31 / 0.45 | 0.61 / 0.61 | 0.65 / 0.58 |
| collision.correction_vel_corrected_p99_mps | 12.96 / 13.35 | 12.83 / 13.28 | 13.68 / 12.26 |
| collision.correction_vel_corrected_pct | 0.03 / 0.04 | 0.05 / 0.05 | 0.05 / 0.05 |
| collision.correction_vel_max_mps | 13.26 / 13.65 | 13.10 / 14.17 | 14.51 / 13.84 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.02 / 0.02 | 0.04 / 0.04 | 0.03 / 0.04 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 1 / 1 | 2 / 2 | 2 / 2 |
| collision.opponent.stuck_mean_ticks | 18 / 18 | 21.40 / 21.40 | 26.86 / 26.86 |
| collision.opponent.stuck_pairs | 4 / 4 | 10 / 10 | 7 / 7 |
| collision.opponent.ticks_gt1cm_per_min | 2.90 / 2.90 | 6.60 / 6.60 | 5.30 / 5.30 |
| collision.opponent.ticks_per_min | 9 / 9 | 25.50 / 25.50 | 24.80 / 24.80 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 9.20 / 9.20 | 10.14 / 10.14 | 17.33 / 17.33 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 448 / 448 | 833 / 833 | 997 / 997 |
| collisions.depth.max_cm | 1.63 / 1.63 | 1.77 / 1.77 | 1.76 / 1.76 |
| collisions.depth.mean_cm | 0.73 / 0.73 | 0.72 / 0.72 | 0.60 / 0.60 |
| collisions.depth.onset_closing_speed_mean_mps | 1.47 / 1.47 | 2.04 / 2.04 | 2.07 / 2.07 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.47 / 1.47 | 2.04 / 2.04 | 2.07 / 2.07 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 41.96 / 43.10 | 43.57 / 43.87 | 41.17 / 41.51 |
| coord.dual_chaser_pct_of_loose | 15.62 / 14.46 | 14.97 / 13.94 | 13.96 / 15.86 |
| coord.dual_chaser_ticks_per_min | 363 / 335.9 | 353.1 / 329 | 334.9 / 380.6 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0 / 0 | 0 / 0.07 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0.40 |
| coord.mark_steal_per_defender_min | 0.22 / 0.17 | 0.19 / 0.27 | 0 / 0.42 |
| coord.max_simultaneous_chasers | 4 / 5 | 4 / 4 | 4 / 4 |
| gk.catch_share_pct | 0 / 100 | 100 / 50 | 50 / 0 |
| gk.catches | 0 / 2 | 2 / 1 | 2 / 0 |
| gk.claims_non_save | 1 / 0 | 0 / 2 | 0 / 1 |
| gk.dive.count | 4 / 1 | 2 / 3 | 3 / 4 |
| gk.dive.down_max_ticks | 40 / 27 | 56 / 31 | 59 / 61 |
| gk.dive.down_mean_ticks | 25.50 / 27 | 41.50 / 20.67 | 27.33 / 26.50 |
| gk.dive.duration_max_ticks | 40 / 27 | 91 / 39 | 94 / 96 |
| gk.dive.duration_mean_ticks | 27.50 / 27 | 59 / 36.67 | 47.33 / 43 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 1 / 0 | 1 / 1 |
| gk.dive.in_goal_scored_pct | 50 / 0 | 50 / 0 | 33.33 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 36 / 2 | 19 / 33 | 61 / 63 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 37 / 2 | 19 / 49 | 64 / 75 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 1 / 0 | 0 / 1 | 3 / 0 |
| gk.dive.live_ball_down_ticks | 38 / 2 | 19 / 50 | 67 / 75 |
| gk.dive.live_ball_down_ticks_per_10min | 38 / 2 | 19 / 50 | 67 / 75 |
| gk.dive.per_10min | 4 / 1 | 2 / 3 | 3 / 4 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 59.50 / 63 | 122 / 61.33 | 96 / 77 |
| gk.excursion_mean_s | 0.86 / 1.43 | 1.07 / 0.71 | 0.99 / 0.64 |
| gk.excursions_gt1s_per_10min | 3 / 2 | 1 / 0 | 1 / 0 |
| gk.gathers | 1 / 2 | 2 / 3 | 2 / 1 |
| gk.goals_conceded | 2 / 0 | 1 / 0 | 1 / 0 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 0 | 0 / 0 | 1 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 6.58 / 0 | 1.77 / 0 | 3.17 / 0 |
| gk.line_dist_max_m | 8.07 / 7.68 | 7.45 / 7.06 | 10.47 / 7.45 |
| gk.line_dist_mean_m | 4.49 / 4.62 | 4.49 / 4.52 | 4.52 / 4.44 |
| gk.parries | 1 / 0 | 0 / 0 | 2 / 2 |
| gk.parry_central_rest_pct | 0 / NaN | NaN / NaN | 0 / 0 |
| gk.pct_outside_6yd | 1.00 / 0.96 | 0.36 / 0.59 | 0.82 / 0.43 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 7 / 4 | 2 / 5 | 5 / 4 |
| gk.rush_per_10min | 7 / 4 | 2 / 5 | 5 / 4 |
| gk.saves | 1 / 2 | 2 / 2 | 4 / 3 |
| gk.tips_over | 0 / 0 | 0 / 1 | 0 / 1 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 0 / 2 | 0 / 1 | 0 / 1 |
| match.interceptions | 24 / 20 | 17 / 21 | 14 / 28 |
| match.offsides | 0 / 1 | 0 / 0 | 1 / 0 |
| match.passes_completed_pct | 81.76 / 80.62 | 82.04 / 83.56 | 82.12 / 83.21 |
| match.possession_pct | 48.97 / 51.03 | 53.80 / 46.20 | 50 / 50 |
| match.shot_dist_mean_m | 16.31 / 10.42 | 11.96 / 13.36 | 10.58 / 10.94 |
| match.shot_in_box_pct | 66.67 / 100 | 100 / 100 | 100 / 100 |
| match.shots | 6 / 8 | 5 / 4 | 4 / 6 |
| match.shots_on_target | 1 / 3 | 2 / 3 | 3 / 2 |
| match.tackles_won | 12 / 10 | 9 / 8 | 7 / 9 |
| move.accel_from_pos_mean_mps2 | 9.64 / 9.52 | 9.74 / 9.66 | 9.53 / 9.73 |
| move.accel_gt10_pct | 46.57 / 45.57 | 46.89 / 46.54 | 45.54 / 47.08 |
| move.accel_mean_mps2 | 9.61 / 9.49 | 9.71 / 9.64 | 9.51 / 9.70 |
| move.class_time_pct.0 | 6.03 / 6.18 | 6.45 / 5.84 | 6.24 / 6.10 |
| move.class_time_pct.1 | 2.97 / 2.88 | 2.64 / 3.14 | 2.86 / 3.01 |
| move.class_time_pct.2 | 71.50 / 70.73 | 71.29 / 73.04 | 69.12 / 72.01 |
| move.class_time_pct.3 | 19.50 / 20.21 | 19.62 / 17.97 | 21.78 / 18.87 |
| move.dspeed_max_mps_per_tick | 3.85 / 3.88 | 4.58 / 3.98 | 4.05 / 4.35 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.12 / 3.13 | 3.11 / 3.10 | 3.13 / 3.15 |
| move.heading_change_pct.0_10 | 99.73 / 99.73 | 99.73 / 99.73 | 99.71 / 99.71 |
| move.heading_change_pct.10_45 | 0.26 / 0.26 | 0.26 / 0.26 | 0.29 / 0.28 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0.00 / 0 | 0 / 0.00 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 10.10 / 9.46 | 10.21 / 10.45 | 10.38 / 9.84 |
| move.lateral_accel_mean_mps2 | 7.03 / 7.06 | 7.18 / 7.25 | 6.97 / 7.20 |
| move.reversals_per_player_min | 0.02 / 0 | 0 / 0.02 | 0 / 0.01 |
| move.side_flips_by_class.0_per_player_min | 101.4 / 104.4 | 100.3 / 109.4 | 105.2 / 90.84 |
| move.side_flips_by_class.0_share_pct | 26.70 / 28.60 | 27.41 / 26.97 | 28.23 / 25.08 |
| move.side_flips_by_class.1_per_player_min | 47.72 / 40.46 | 56.83 / 55.82 | 43.85 / 54.02 |
| move.side_flips_by_class.1_share_pct | 6.20 / 5.16 | 6.36 / 7.40 | 5.39 / 7.37 |
| move.side_flips_by_class.2_per_player_min | 16.19 / 15.84 | 16.78 / 16.52 | 16.58 / 15.65 |
| move.side_flips_by_class.2_share_pct | 50.58 / 49.70 | 50.69 / 50.90 | 49.26 / 51.03 |
| move.side_flips_by_class.3_per_player_min | 19.40 / 18.45 | 18.68 / 19.44 | 18.29 / 19.32 |
| move.side_flips_by_class.3_share_pct | 16.53 / 16.54 | 15.54 / 14.73 | 17.12 / 16.52 |
| move.side_flips_cause.desired_per_player_min | 6.68 / 7.69 | 7.51 / 7.45 | 7.78 / 6.38 |
| move.side_flips_cause.filter_per_player_min | 14.18 / 13.25 | 13.88 / 14.07 | 13.54 / 13.55 |
| move.side_flips_cause.limiter_per_player_min | 1.05 / 0.85 | 1.26 / 1.17 | 0.95 / 1.13 |
| move.side_flips_cause.sampler_per_player_min | 0.98 / 0.75 | 0.94 / 1.02 | 0.99 / 1.03 |
| move.side_flips_per_player_min | 22.89 / 22.55 | 23.59 / 23.71 | 23.26 / 22.08 |
| move.side_flips_schmitt_per_player_min | 34.98 / 33.42 | 35.11 / 34.56 | 35.28 / 34.36 |
| move.side_flips_speed_ge3_per_player_min | 25.76 / 26.13 | 26.54 / 26.70 | 26.44 / 24.91 |
| move.side_flips_speed_lt3_per_player_min | 12.21 / 9.68 | 12.09 / 11.82 | 12.13 / 11.52 |
| move.speed_oscillation_pct | 3.28 / 3.22 | 3.28 / 3.23 | 3.19 / 3.25 |
| move.turn_rate_mean_deg_per_s | 82.94 / 81.68 | 83.08 / 82.81 | 82.47 / 84.14 |
| shape.attacking.anchor_dist_m.defender | 16.05 / 20.89 | 21.16 / 23.32 | 21.80 / 20.21 |
| shape.attacking.anchor_dist_m.forward | 26.06 / 19.61 | 29.08 / 24.86 | 22.33 / 26.04 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 / 2.23 | 2.21 / 2.26 | 2.25 / 2.25 |
| shape.attacking.anchor_dist_m.midfielder | 15.71 / 15.98 | 17.53 / 17.87 | 16.82 / 17.00 |
| shape.attacking.anchor_dist_shape_m.defender | 12.96 / 14.54 | 17.39 / 18.52 | 15.92 / 14.97 |
| shape.attacking.anchor_dist_shape_m.forward | 19.64 / 15.84 | 23.91 / 19.74 | 16.15 / 19.90 |
| shape.attacking.anchor_dist_shape_m.midfielder | 8.65 / 9.87 | 11.12 / 10.83 | 9.70 / 9.72 |
| shape.attacking.bbox_area_m2 | 1815.0 / 2014.5 | 1845.2 / 1903.4 | 1922.9 / 1888.7 |
| shape.attacking.bbox_depth_m | 40.26 / 42.16 | 40.75 / 40.53 | 42.72 / 40.57 |
| shape.attacking.bbox_width_m | 43.83 / 46.58 | 44.13 / 45.71 | 44.13 / 45.26 |
| shape.attacking.length_m | 40.26 / 42.16 | 40.75 / 40.53 | 42.72 / 40.57 |
| shape.attacking.nearest_mate_mean_m | 11.47 / 12.11 | 11.73 / 11.91 | 11.73 / 11.65 |
| shape.attacking.nearest_mate_p10_m | 5.29 / 5.64 | 5.49 / 5.18 | 5.21 / 5.41 |
| shape.attacking.pct_of_open_play | 47.67 / 52.33 | 51.00 / 49.00 | 53.31 / 46.69 |
| shape.attacking.stretch_m | 18.76 / 19.65 | 19.07 / 19.52 | 19.44 / 19.19 |
| shape.attacking.width_m | 43.83 / 46.58 | 44.13 / 45.71 | 44.13 / 45.26 |
| shape.defending.anchor_dist_m.defender | 15.29 / 19.97 | 20.40 / 20.43 | 19.22 / 17.87 |
| shape.defending.anchor_dist_m.forward | 28.58 / 24.15 | 32.17 / 27.31 | 26.24 / 29.81 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 / 2.44 | 2.51 / 2.49 | 2.53 / 2.51 |
| shape.defending.anchor_dist_m.midfielder | 16.94 / 16.74 | 18.65 / 19.05 | 18.10 / 18.34 |
| shape.defending.anchor_dist_shape_m.defender | 14.77 / 15.95 | 18.73 / 18.19 | 16.84 / 16.32 |
| shape.defending.anchor_dist_shape_m.forward | 20.25 / 18.09 | 25.23 / 20.30 | 17.31 / 20.83 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.18 / 9.55 | 11.24 / 11.44 | 10.08 / 10.07 |
| shape.defending.bbox_area_m2 | 1402.1 / 1438.1 | 1454.5 / 1463.2 | 1522.4 / 1379.2 |
| shape.defending.bbox_depth_m | 36.27 / 35.97 | 37.05 / 36.77 | 38.42 / 35.16 |
| shape.defending.bbox_width_m | 37.13 / 38.08 | 37.70 / 37.90 | 37.82 / 37.10 |
| shape.defending.length_m | 36.27 / 35.97 | 37.05 / 36.77 | 38.42 / 35.16 |
| shape.defending.line_x_std_m | 5.43 / 5.62 | 5.48 / 5.22 | 6.32 / 5.22 |
| shape.defending.line_x_variance_m2 | 54.80 / 56.96 | 59.54 / 49.97 | 70.47 / 51.48 |
| shape.defending.nearest_mate_mean_m | 10.04 / 10.12 | 10.16 / 10.07 | 10.54 / 9.79 |
| shape.defending.nearest_mate_p10_m | 4.98 / 5.01 | 5.20 / 4.75 | 5.33 / 4.55 |
| shape.defending.pct_of_open_play | 52.33 / 47.67 | 49.00 / 51.00 | 46.69 / 53.31 |
| shape.defending.pct_outfield_behind_ball | 69.68 / 73.44 | 71.14 / 71.11 | 66.74 / 68.49 |
| shape.defending.stretch_m | 16.17 / 16.45 | 16.52 / 16.46 | 16.95 / 15.97 |
| shape.defending.swarm2_pct | 0.31 / 0 | 0 / 0.01 | 0 / 1.22 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 37.13 / 38.08 | 37.70 / 37.90 | 37.82 / 37.10 |
| support.carrier_pct_of_open_play | 17.32 / 17.73 | 17.97 / 15.37 | 16.52 / 16.41 |
| support.cluster_pct | 6.74 / 5.33 | 4.73 / 8.42 | 7.58 / 3.40 |
| support.depth_m | 38.61 / 40.56 | 39.87 / 38.33 | 42.32 / 40.36 |
| support.forward_options_mean | 0.58 / 0.49 | 0.48 / 0.53 | 0.58 / 0.60 |
| support.nearest_option_dist_m | 13.26 / 13.67 | 13.02 / 13.07 | 13.02 / 13.23 |
| support.open_options_mean | 3.84 / 3.23 | 3.64 / 3.50 | 2.98 / 3.06 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 73.33 / 72.13 | 75.61 / 65.05 | 66.18 / 73.79 |
| support.passes_completed_tracked | 105 / 122 | 123 / 103 | 136 / 103 |
| support.release_pass_completed_pct | NaN / 25 | 40 / 42.86 | 80 / 80 |
| support.releases_per_10min | 0 / 4 | 5 / 7 | 5 / 5 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 2 / 1 | 2 / 1 | 3 / 1 |
| support.ticks_with_le1_option_pct | 17.32 / 19.16 | 18.32 / 20.37 | 27.62 / 26.14 |
| support.width_m | 43.05 / 45.55 | 44.04 / 44.90 | 44.41 / 45.20 |
| trans.count_per_10min | 25 / 18 | 26 / 18 | 19 / 19 |
| trans.counterpress_pct | 44 / 50 | 57.69 / 55.56 | 31.58 / 47.37 |
| trans.forward_recovery_speed_mps_0_5s | 6.82 / 7.27 | 7.04 / 7.04 | 7.21 / 6.93 |
| trans.forward_sprint_share_0_5s | 64.37 / 72.44 | 68.11 / 69.69 | 71.06 / 66.53 |
| trans.forward_sprint_share_0_5s_7mps | 52.50 / 61.46 | 57.17 / 56.32 | 61.80 / 54.75 |
| trans.forwards_staying_high_mean | 1.25 / 1.33 | 1.56 / 1 | 2 / 1.78 |
| trans.in_shape_at_turnover_pct | 45.45 / 66.67 | 72 / 58.82 | 66.67 / 63.16 |
| trans.mid_recovery_speed_mps_0_5s | 6.35 / 6.68 | 6.76 / 6.62 | 6.64 / 6.52 |
| trans.mid_sprint_share_0_5s | 60.20 / 62.95 | 65.38 / 62.94 | 64.28 / 59.98 |
| trans.mid_sprint_share_0_5s_7mps | 48.57 / 50.97 | 53.21 / 50.35 | 53.33 / 46.48 |
| trans.outfield_stamina_end_permille | 896.3 / 905.8 | 894.5 / 900.7 | 912 / 905.3 |
| trans.pct_outfield_behind_ball_at_3s | 70 / 73.33 | 70.56 / 63.33 | 59.38 / 68.67 |
| trans.pct_outfield_behind_ball_at_6s | 74.17 / 80.00 | 72.22 / 84.29 | 57.27 / 70 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 12 / 0 | 3.85 / 5.56 | 5.26 / 0 |
| trans.time_to_shape_s | 1.18 / 1.26 | 0.65 / 1.49 | 1.78 / 1.03 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 28 / 16.67 | 11.54 / 16.67 | 36.84 / 10.53 |
| trans.time_to_shape_static_s | 1.70 / 1.34 | 0.91 / 1.01 | 0.59 / 0.94 |

GK scenario field: not present in the public state.

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2d28ef96510a0343` | 9-6 |
| 2 | `88b7f4c393f34151` | 6-0 |
| 3 | `28906181d877a096` | 3-2 |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 89.38, shots_total = 30, ticks_simulated = 40377

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 6 | 2.67 | **4.33** |
| interceptions | 30.67 | 17.33 | **24** |
| offsides | 1.33 | 0.33 | **0.83** |
| passes_completed_pct | 77.23 | 79.24 | **78.24** |
| possession_pct | 61.63 | 38.37 | **50** |
| shot_dist_mean_m | 9.51 | 10.25 | **9.88** |
| shot_in_box_pct | 83.09 | 53.33 | **68.21** |
| shots | 23.67 | 6.33 | **15** |
| shots_on_target | 16.33 | 4 | **10.17** |
| tackles_won | 35.33 | 16.33 | **25.83** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 63.54 | **56.77** |
| catches | 0.33 | 14.67 | **7.50** |
| claims_non_save | 14.67 | 4 | **9.33** |
| dive.count | 5 | 17.67 | **11.33** |
| dive.down_max_ticks | 36.33 | 46 | **41.17** |
| dive.down_mean_ticks | 27.12 | 20.67 | **23.90** |
| dive.duration_max_ticks | 49.67 | 73.33 | **61.50** |
| dive.duration_mean_ticks | 35.85 | 30.80 | **33.33** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 22.73 | 15.86 | **19.29** |
| dive.live_ball_down.airborne_ticks_per_10min | 41.99 | 185.6 | **113.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.32 | 200.9 | **121.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 1.99 | **1.00** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 2.33 | **1.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 32.89 | **16.78** |
| dive.live_ball_down_ticks | 43 | 238.7 | **140.8** |
| dive.live_ball_down_ticks_per_10min | 42.99 | 238.1 | **140.5** |
| dive.per_10min | 5.00 | 17.63 | **11.32** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.33 | 61.20 | **67.27** |
| excursion_mean_s | 1.05 | 0.70 | **0.88** |
| excursions_gt1s_per_10min | 1.67 | 0.33 | **1.00** |
| gathers | 15 | 18.67 | **16.83** |
| goals_conceded | 2.67 | 6 | **4.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 3 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| line_dist_at_conceded_shot_mean_m | 1.50 | 3.12 | **2.31** |
| line_dist_max_m | 9.76 | 7.84 | **8.80** |
| line_dist_mean_m | 3.09 | 2.99 | **3.04** |
| parries | 0.33 | 8.33 | **4.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.04 | 0.27 | **0.65** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.33 | 2.33 | **4.33** |
| rush_per_10min | 6.33 | 2.33 | **4.33** |
| saves | 0.67 | 23 | **11.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.09 | 8.75 | **8.42** |
| attacking.anchor_dist_m.forward | 11.75 | 17.03 | **14.39** |
| attacking.anchor_dist_m.goalkeeper | 1.24 | 1.44 | **1.34** |
| attacking.anchor_dist_m.midfielder | 14.38 | 14.07 | **14.22** |
| attacking.anchor_dist_shape_m.defender | 7.38 | 8.03 | **7.70** |
| attacking.anchor_dist_shape_m.forward | 9.73 | 10.40 | **10.07** |
| attacking.anchor_dist_shape_m.midfielder | 10.19 | 9.06 | **9.62** |
| attacking.bbox_area_m2 | 433.1 | 298.8 | **365.9** |
| attacking.bbox_depth_m | 22.93 | 17.56 | **20.24** |
| attacking.bbox_width_m | 18.94 | 15.95 | **17.44** |
| attacking.length_m | 22.93 | 17.56 | **20.24** |
| attacking.nearest_mate_mean_m | 11.92 | 9.81 | **10.87** |
| attacking.nearest_mate_p10_m | 4.08 | 3.29 | **3.68** |
| attacking.pct_of_open_play | 59.71 | 40.29 | **50** |
| attacking.stretch_m | 11.10 | 8.80 | **9.95** |
| attacking.width_m | 18.94 | 15.95 | **17.44** |
| defending.anchor_dist_m.defender | 7.68 | 8.98 | **8.33** |
| defending.anchor_dist_m.forward | 12.74 | 16.27 | **14.50** |
| defending.anchor_dist_m.goalkeeper | 1.28 | 1.60 | **1.44** |
| defending.anchor_dist_m.midfielder | 14.08 | 13.10 | **13.59** |
| defending.anchor_dist_shape_m.defender | 7.90 | 9.50 | **8.70** |
| defending.anchor_dist_shape_m.forward | 9.62 | 10.92 | **10.27** |
| defending.anchor_dist_shape_m.midfielder | 9.58 | 8.95 | **9.26** |
| defending.bbox_area_m2 | 394.2 | 255.7 | **325.0** |
| defending.bbox_depth_m | 23.33 | 15.21 | **19.27** |
| defending.bbox_width_m | 17.21 | 16.34 | **16.78** |
| defending.length_m | 23.33 | 15.21 | **19.27** |
| defending.line_x_std_m | 7.74 | 4.03 | **5.88** |
| defending.line_x_variance_m2 | 87.15 | 26.52 | **56.83** |
| defending.nearest_mate_mean_m | 11.65 | 9.19 | **10.42** |
| defending.nearest_mate_p10_m | 4.60 | 3.42 | **4.01** |
| defending.pct_of_open_play | 40.29 | 59.71 | **50** |
| defending.pct_outfield_behind_ball | 72.61 | 61.60 | **67.11** |
| defending.stretch_m | 10.76 | 8.26 | **9.51** |
| defending.swarm2_pct | 1.71 | 0.62 | **1.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.21 | 16.34 | **16.78** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 45.60 | 60.91 | **53.26** |
| counterpress_pct | 74.02 | 51.17 | **62.60** |
| forward_recovery_speed_mps_0_5s | 6.65 | 6.31 | **6.48** |
| forward_sprint_share_0_5s | 64.80 | 58.86 | **61.83** |
| forward_sprint_share_0_5s_7mps | 51.50 | 45.49 | **48.49** |
| forwards_staying_high_mean | 0.72 | 0.68 | **0.70** |
| in_shape_at_turnover_pct | 83.61 | 48.20 | **65.90** |
| mid_recovery_speed_mps_0_5s | 6.49 | 6.18 | **6.34** |
| mid_sprint_share_0_5s | 63.05 | 58.03 | **60.54** |
| mid_sprint_share_0_5s_7mps | 51.06 | 44.27 | **47.67** |
| outfield_stamina_end_permille | 816.8 | 805.2 | **811.0** |
| pct_outfield_behind_ball_at_3s | 63.21 | 53.45 | **58.33** |
| pct_outfield_behind_ball_at_6s | 61.11 | 56.62 | **58.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 22.92 | 34.00 | **28.46** |
| time_to_shape_s | 0.20 | 0.90 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.05 | 43.39 | **34.22** |
| time_to_shape_static_s | 0.13 | 0.68 | **0.41** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.82 | 13.17 | **18.49** |
| cluster_pct | 4.38 | 9.88 | **7.13** |
| depth_m | 23.16 | 18.67 | **20.92** |
| forward_options_mean | 0.28 | 0.32 | **0.30** |
| nearest_option_dist_m | 13.08 | 12.23 | **12.65** |
| open_options_mean | 1.24 | 0.93 | **1.08** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.39 | 54.09 | **64.24** |
| passes_completed_tracked | 143 | 103.3 | **123.2** |
| release_pass_completed_pct | 75.56 | 40.74 | **58.15** |
| releases_per_10min | 7.99 | 6.32 | **7.15** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 9.32 | 2.67 | **5.99** |
| ticks_with_le1_option_pct | 57.30 | 67.22 | **62.26** |
| width_m | 17.20 | 15.26 | **16.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.27 | 12.18 | **12.22** |
| accel_gt10_pct | 52.00 | 55.99 | **54.00** |
| accel_mean_mps2 | 12.16 | 11.96 | **12.06** |
| class_time_pct.0 | 16.55 | 11.32 | **13.94** |
| class_time_pct.1 | 7.76 | 8.91 | **8.33** |
| class_time_pct.2 | 62.04 | 67.39 | **64.72** |
| class_time_pct.3 | 13.65 | 12.38 | **13.02** |
| dspeed_max_mps_per_tick | 4.83 | 6.28 | **5.55** |
| heading_change_p95_deg_per_tick_gt3mps | 3.78 | 3.48 | **3.63** |
| heading_change_pct.0_10 | 99.00 | 99.24 | **99.12** |
| heading_change_pct.10_45 | 0.99 | 0.74 | **0.86** |
| heading_change_pct.45_90 | 0.01 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 29.89 | 19.88 | **24.89** |
| lateral_accel_mean_mps2 | 8.91 | 8.67 | **8.79** |
| reversals_per_player_min | 0.01 | 0.05 | **0.03** |
| side_flips_by_class.0_per_player_min | 278.0 | 127.6 | **202.8** |
| side_flips_by_class.0_share_pct | 63.55 | 34.89 | **49.22** |
| side_flips_by_class.1_per_player_min | 134.2 | 46.19 | **90.18** |
| side_flips_by_class.1_share_pct | 14.44 | 9.93 | **12.19** |
| side_flips_by_class.2_per_player_min | 20.05 | 27.45 | **23.75** |
| side_flips_by_class.2_share_pct | 17.19 | 44.69 | **30.94** |
| side_flips_by_class.3_per_player_min | 25.48 | 35.09 | **30.28** |
| side_flips_by_class.3_share_pct | 4.83 | 10.49 | **7.66** |
| side_flips_cause.desired_per_player_min | 56.40 | 16.29 | **36.35** |
| side_flips_cause.filter_per_player_min | 11.96 | 19.47 | **15.72** |
| side_flips_cause.limiter_per_player_min | 2.62 | 2.83 | **2.72** |
| side_flips_cause.sampler_per_player_min | 1.39 | 2.80 | **2.10** |
| side_flips_per_player_min | 72.38 | 41.39 | **56.88** |
| side_flips_schmitt_per_player_min | 39.68 | 40.94 | **40.31** |
| side_flips_speed_ge3_per_player_min | 98.30 | 50.82 | **74.56** |
| side_flips_speed_lt3_per_player_min | 14.18 | 17.96 | **16.07** |
| speed_oscillation_pct | 4.75 | 4.66 | **4.71** |
| turn_rate_mean_deg_per_s | 104.9 | 107.1 | **106.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.12 | 0.12 | **0.12** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.10 | 1.10 | **1.10** |
| any.stuck_mean_ticks | 28.33 | 28.33 | **28.33** |
| any.stuck_pairs | 3.33 | 3.33 | **3.33** |
| any.ticks_gt1cm_per_min | 3.06 | 3.06 | **3.06** |
| any.ticks_per_min | 11.38 | 11.38 | **11.38** |
| correction_vel_corrected_p50_mps | 0.56 | 0.61 | **0.58** |
| correction_vel_corrected_p99_mps | 12.57 | 12.19 | **12.38** |
| correction_vel_corrected_pct | 0.22 | 0.23 | **0.22** |
| correction_vel_max_mps | 13.61 | 13.25 | **13.43** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.17 | 0.18 | **0.17** |
| opponent.depth_max_m | 0.12 | 0.12 | **0.12** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.00 | 1.00 | **1.00** |
| opponent.stuck_mean_ticks | 28.33 | 28.33 | **28.33** |
| opponent.stuck_pairs | 3.33 | 3.33 | **3.33** |
| opponent.ticks_gt1cm_per_min | 3.06 | 3.06 | **3.06** |
| opponent.ticks_per_min | 11.32 | 11.32 | **11.32** |
| teammate.depth_max_m | 0.00 | 0.00 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0.00 | **0.00** |
| teammate.events_per_min | 0.07 | 0.03 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0.07 | 0.07 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.carrier_ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.jostle_pair_ticks_per_10min | 316.6 | 316.6 | **316.6** |
| depth.max_cm | 12.22 | 12.22 | **12.22** |
| depth.mean_cm | 0.82 | 0.82 | **0.82** |
| depth.onset_closing_speed_deep_mean_mps | 1.02 | 1.02 | **1.02** |
| depth.onset_closing_speed_mean_mps | 2.99 | 2.99 | **2.99** |
| depth.onset_closing_speed_shallow_mean_mps | 3.12 | 3.12 | **3.12** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt5cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.63 | 41.23 | **39.43** |
| dual_chaser_pct_of_loose | 16.35 | 19.63 | **17.99** |
| dual_chaser_ticks_per_min | 343.0 | 412.2 | **377.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.05 | 0.13 | **0.09** |
| max_simultaneous_chasers | 3.67 | 5 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12 | 6.33 | **9.17** |
| headers_clear | 1 | 2.33 | **1.67** |
| headers_pass | 9.33 | 3 | **6.17** |
| headers_shot | 1.67 | 1 | **1.33** |
| jumps_gk | 5.33 | 14 | **9.67** |
| jumps_outfield | 28.33 | 20.33 | **24.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.24 | 19.27 | 31-46 |
| width_m | 17.44 | 16.78 | 35-48 |
| stretch_m | 9.95 | 9.51 | 7-16 |
| nearest_mate_mean_m | 10.87 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.68 | 4.01 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 6 / 10 | 16 / 4 | 14 / 5 |
| aerial.headers_clear | 0 / 3 | 2 / 3 | 1 / 1 |
| aerial.headers_pass | 5 / 5 | 11 / 1 | 12 / 3 |
| aerial.headers_shot | 1 / 2 | 3 / 0 | 1 / 1 |
| aerial.jumps_gk | 11 / 9 | 3 / 21 | 2 / 12 |
| aerial.jumps_outfield | 27 / 20 | 28 / 17 | 30 / 24 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.19 / 0.19 | 0.02 / 0.02 | 0.15 / 0.15 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 1.20 / 1.20 | 1.20 / 1.20 | 0.90 / 0.90 |
| collision.any.stuck_mean_ticks | 14.50 / 14.50 | 39 / 39 | 31.50 / 31.50 |
| collision.any.stuck_pairs | 4 / 4 | 2 / 2 | 4 / 4 |
| collision.any.ticks_gt1cm_per_min | 1.80 / 1.80 | 3.49 / 3.49 | 3.90 / 3.90 |
| collision.any.ticks_per_min | 8.10 / 8.10 | 11.25 / 11.25 | 14.80 / 14.80 |
| collision.correction_vel_corrected_p50_mps | 0.42 / 0.53 | 0.64 / 0.65 | 0.60 / 0.65 |
| collision.correction_vel_corrected_p99_mps | 13.25 / 13.02 | 12.21 / 11.84 | 12.26 / 11.70 |
| collision.correction_vel_corrected_pct | 0.18 / 0.19 | 0.19 / 0.18 | 0.29 / 0.31 |
| collision.correction_vel_max_mps | 13.54 / 13.42 | 13.79 / 12.48 | 13.52 / 13.86 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.12 / 0.14 | 0.16 / 0.16 | 0.22 / 0.24 |
| collision.opponent.depth_max_m | 0.19 / 0.19 | 0.02 / 0.02 | 0.15 / 0.15 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 1.10 / 1.10 | 1.00 / 1.00 | 0.90 / 0.90 |
| collision.opponent.stuck_mean_ticks | 14.50 / 14.50 | 39 / 39 | 31.50 / 31.50 |
| collision.opponent.stuck_pairs | 4 / 4 | 2 / 2 | 4 / 4 |
| collision.opponent.ticks_gt1cm_per_min | 1.80 / 1.80 | 3.49 / 3.49 | 3.90 / 3.90 |
| collision.opponent.ticks_per_min | 8.10 / 8.10 | 11.05 / 11.05 | 14.80 / 14.80 |
| collision.teammate.depth_max_m | 0 / 0.01 | 0.01 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0.01 | 0.01 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0.10 | 0.20 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0.10 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0.20 | 0.20 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 6 / 6 | 1 / 1 | 2 / 2 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 1 / 1 | 0 / 0 | 1 / 1 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 1 / 1 | 0 / 0 | 1 / 1 |
| collisions.depth.jostle_pair_ticks_per_10min | 292 / 292 | 294.8 / 294.8 | 363 / 363 |
| collisions.depth.max_cm | 19.19 / 19.19 | 2.32 / 2.32 | 15.15 / 15.15 |
| collisions.depth.mean_cm | 0.90 / 0.90 | 0.75 / 0.75 | 0.80 / 0.80 |
| collisions.depth.onset_closing_speed_deep_mean_mps | 0.13 / 0.13 | NaN / NaN | 1.92 / 1.92 |
| collisions.depth.onset_closing_speed_mean_mps | 1.86 / 1.86 | 4.84 / 4.84 | 2.27 / 2.27 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.20 / 2.20 | 4.84 / 4.84 | 2.31 / 2.31 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 1 / 1 | 0 / 0 | 1 / 1 |
| collisions.depth.running_ticks_gt5cm_per_10min | 2 / 2 | 0 / 0 | 1 / 1 |
| collisions.depth.ticks_gt10cm_per_10min | 1 / 1 | 0 / 0 | 1 / 1 |
| collisions.depth.ticks_gt5cm_per_10min | 2 / 2 | 0 / 0 | 1 / 1 |
| coord.cruise_over72_pct | 37.90 / 39.33 | 37.69 / 42.84 | 37.30 / 41.53 |
| coord.dual_chaser_pct_of_loose | 16.35 / 18.01 | 15.54 / 20.26 | 17.16 / 20.62 |
| coord.dual_chaser_ticks_per_min | 334 / 367.9 | 330.0 / 430.2 | 364.9 / 438.6 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0 / 0 | 0.15 / 0.20 | 0 / 0.19 |
| coord.max_simultaneous_chasers | 4 / 5 | 4 / 5 | 3 / 5 |
| gk.catch_share_pct | 0 / 61.11 | 100 / 64.29 | NaN / 65.22 |
| gk.catches | 0 / 11 | 1 / 18 | 0 / 15 |
| gk.claims_non_save | 23 / 5 | 6 / 3 | 15 / 4 |
| gk.dive.count | 11 / 12 | 2 / 23 | 2 / 18 |
| gk.dive.down_max_ticks | 41 / 41 | 39 / 58 | 29 / 39 |
| gk.dive.down_mean_ticks | 25.36 / 24.33 | 30 / 20.91 | 26 / 16.78 |
| gk.dive.duration_max_ticks | 57 / 72 | 55 / 93 | 37 / 55 |
| gk.dive.duration_mean_ticks | 31.55 / 33.08 | 42 / 34.83 | 34 / 24.50 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 1 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 18.18 / 33.33 | 0 / 8.70 | 50 / 5.56 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 97 / 109 | 7.97 / 289.8 | 21 / 158 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 98 / 113 | 7.97 / 323.7 | 21 / 166 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 5.98 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 7 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 2 / 7 | 0 / 80.66 | 0 / 11 |
| gk.dive.live_ball_down_ticks | 100 / 127 | 8 / 412 | 21 / 177 |
| gk.dive.live_ball_down_ticks_per_10min | 100 / 127 | 7.97 / 410.3 | 21 / 177 |
| gk.dive.per_10min | 11 / 12 | 1.99 / 22.90 | 2 / 18 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 63 / 63.42 | 87 / 67.74 | 70 / 52.44 |
| gk.excursion_mean_s | 1.01 / 0.96 | 1.29 / 0.53 | 0.86 / 0.61 |
| gk.excursions_gt1s_per_10min | 3 / 1 | 1.00 / 0 | 1 / 0 |
| gk.gathers | 23 / 16 | 7 / 21 | 15 / 19 |
| gk.goals_conceded | 6 / 9 | 0 / 6 | 2 / 3 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 4 | 0 / 2 | 0 / 3 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 1 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 3.12 / 3.04 | 0 / 3.13 | 1.38 / 3.18 |
| gk.line_dist_max_m | 8.18 / 9.96 | 9.69 / 7.90 | 11.41 / 5.64 |
| gk.line_dist_mean_m | 3.08 / 3.02 | 3.10 / 2.96 | 3.09 / 2.98 |
| gk.parries | 1 / 7 | 0 / 10 | 0 / 8 |
| gk.parry_central_rest_pct | 0 / 0 | NaN / 0 | NaN / 0 |
| gk.pct_outside_6yd | 1.68 / 0.32 | 0.43 / 0.17 | 1.00 / 0.30 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 10 / 2 | 2 / 2 | 7 / 3 |
| gk.rush_per_10min | 10 / 2 | 1.99 / 1.99 | 7 / 3 |
| gk.saves | 1 / 18 | 1 / 28 | 0 / 23 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| human.contact.forward_kept_mean | 0.98 / NaN | 0.97 / NaN | 0.97 / NaN |
| human.contact.heading_dev_mean_deg | 1.77 / NaN | 3.79 / NaN | 3.05 / NaN |
| human.contact.heading_dev_p95_deg | 18.43 / NaN | 18.43 / NaN | 18.43 / NaN |
| human.contact.reversal_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.contact.ticks_per_10min | 1714 / NaN | 990.9 / NaN | 1723 / NaN |
| human.contact_stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumble_mean_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| match.fouls | 0 / 0 | 2 / 1 | 3 / 1 |
| match.goals | 9 / 6 | 6 / 0 | 3 / 2 |
| match.interceptions | 24 / 25 | 34 / 12 | 34 / 15 |
| match.offsides | 0 / 1 | 3 / 0 | 1 / 0 |
| match.passes_completed_pct | 77.19 / 82.25 | 74.24 / 78.33 | 80.27 / 77.14 |
| match.possession_pct | 59.64 / 40.36 | 60.26 / 39.74 | 64.99 / 35.01 |
| match.shot_dist_mean_m | 8.88 / 7.40 | 9.83 / 13.31 | 9.82 / 10.04 |
| match.shot_in_box_pct | 82.61 / 93.33 | 91.67 / 0 | 75 / 66.67 |
| match.shots | 23 / 15 | 24 / 1 | 24 / 3 |
| match.shots_on_target | 14 / 9 | 17 / 1 | 18 / 2 |
| match.tackles_won | 35 / 18 | 32 / 11 | 39 / 20 |
| move.accel_from_pos_mean_mps2 | 12.53 / 11.95 | 12.01 / 12.21 | 12.26 / 12.37 |
| move.accel_gt10_pct | 53.32 / 55.14 | 50.91 / 55.65 | 51.78 / 57.19 |
| move.accel_mean_mps2 | 12.40 / 11.73 | 11.92 / 12.01 | 12.14 / 12.14 |
| move.class_time_pct.0 | 16.25 / 11.12 | 16.49 / 11.69 | 16.90 / 11.16 |
| move.class_time_pct.1 | 8.78 / 8.98 | 7.44 / 8.51 | 7.05 / 9.23 |
| move.class_time_pct.2 | 61.00 / 66.65 | 63.28 / 67.99 | 61.85 / 67.53 |
| move.class_time_pct.3 | 13.97 / 13.25 | 12.79 / 11.82 | 14.20 / 12.07 |
| move.dspeed_max_mps_per_tick | 5.01 / 5.86 | 4.85 / 6.57 | 4.61 / 6.42 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.77 / 3.49 | 3.73 / 3.46 | 3.82 / 3.50 |
| move.heading_change_pct.0_10 | 98.96 / 99.25 | 99.11 / 99.28 | 98.95 / 99.18 |
| move.heading_change_pct.10_45 | 1.03 / 0.72 | 0.89 / 0.69 | 1.04 / 0.79 |
| move.heading_change_pct.45_90 | 0.01 / 0.02 | 0.01 / 0.02 | 0.01 / 0.02 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0 / 0.00 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 28.90 / 19.59 | 29.58 / 19.62 | 31.20 / 20.44 |
| move.lateral_accel_mean_mps2 | 8.92 / 8.81 | 8.91 / 8.42 | 8.90 / 8.77 |
| move.reversals_per_player_min | 0 / 0.04 | 0 / 0.06 | 0.02 / 0.04 |
| move.side_flips_by_class.0_per_player_min | 265.6 / 129.2 | 294.4 / 123.2 | 274.1 / 130.4 |
| move.side_flips_by_class.0_share_pct | 61.08 / 35.18 | 65.28 / 35.12 | 64.28 / 34.37 |
| move.side_flips_by_class.1_per_player_min | 137.5 / 44.14 | 138.9 / 47.59 | 126.2 / 46.86 |
| move.side_flips_by_class.1_share_pct | 17.09 / 9.72 | 13.89 / 9.87 | 12.33 / 10.21 |
| move.side_flips_by_class.2_per_player_min | 19.14 / 26.98 | 19.76 / 27.10 | 21.24 / 28.26 |
| move.side_flips_by_class.2_share_pct | 16.52 / 44.06 | 16.81 / 44.94 | 18.22 / 45.06 |
| move.side_flips_by_class.3_per_player_min | 26.81 / 34.01 | 23.39 / 34.94 | 26.22 / 36.32 |
| move.side_flips_by_class.3_share_pct | 5.30 / 11.04 | 4.02 / 10.07 | 5.17 / 10.35 |
| move.side_flips_cause.desired_per_player_min | 54.21 / 16.04 | 59.75 / 16.69 | 55.25 / 16.14 |
| move.side_flips_cause.filter_per_player_min | 12.44 / 18.94 | 11.35 / 19.54 | 12.09 / 19.92 |
| move.side_flips_cause.limiter_per_player_min | 2.72 / 2.78 | 2.05 / 2.37 | 3.08 / 3.32 |
| move.side_flips_cause.sampler_per_player_min | 1.28 / 3.04 | 1.24 / 2.39 | 1.66 / 2.96 |
| move.side_flips_per_player_min | 70.65 / 40.81 | 74.39 / 41.00 | 72.09 / 42.35 |
| move.side_flips_schmitt_per_player_min | 38.75 / 40.07 | 39.55 / 40.90 | 40.75 / 41.85 |
| move.side_flips_speed_ge3_per_player_min | 93.49 / 50.52 | 103.3 / 49.93 | 98.09 / 52.00 |
| move.side_flips_speed_lt3_per_player_min | 16.03 / 17.77 | 10.95 / 17.43 | 15.57 / 18.68 |
| move.speed_oscillation_pct | 4.93 / 4.59 | 4.55 / 4.65 | 4.78 / 4.73 |
| move.turn_rate_mean_deg_per_s | 106.2 / 108.5 | 102.7 / 103.2 | 105.9 / 109.7 |
| shape.attacking.anchor_dist_m.defender | 8.31 / 8.05 | 7.83 / 8.24 | 8.14 / 9.96 |
| shape.attacking.anchor_dist_m.forward | 11.69 / 16.43 | 12.03 / 17.01 | 11.54 / 17.65 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.33 / 1.35 | 1.14 / 1.46 | 1.24 / 1.52 |
| shape.attacking.anchor_dist_m.midfielder | 13.45 / 14.49 | 13.90 / 13.13 | 15.80 / 14.59 |
| shape.attacking.anchor_dist_shape_m.defender | 7.23 / 7.35 | 7.41 / 8.14 | 7.49 / 8.60 |
| shape.attacking.anchor_dist_shape_m.forward | 8.88 / 10.36 | 10.59 / 9.88 | 9.72 / 10.97 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.09 / 9.45 | 10.03 / 7.92 | 11.45 / 9.79 |
| shape.attacking.bbox_area_m2 | 445.8 / 301.9 | 423.6 / 306.5 | 429.8 / 288.1 |
| shape.attacking.bbox_depth_m | 22.91 / 18.29 | 22.84 / 17.77 | 23.04 / 16.61 |
| shape.attacking.bbox_width_m | 19.31 / 15.68 | 18.58 / 16.29 | 18.93 / 15.87 |
| shape.attacking.length_m | 22.91 / 18.29 | 22.84 / 17.77 | 23.04 / 16.61 |
| shape.attacking.nearest_mate_mean_m | 12.06 / 9.87 | 11.84 / 9.99 | 11.85 / 9.58 |
| shape.attacking.nearest_mate_p10_m | 4.18 / 3.03 | 3.99 / 3.47 | 4.06 / 3.38 |
| shape.attacking.pct_of_open_play | 61.82 / 38.18 | 56.14 / 43.86 | 61.18 / 38.82 |
| shape.attacking.stretch_m | 11.17 / 8.97 | 10.99 / 8.93 | 11.16 / 8.49 |
| shape.attacking.width_m | 19.31 / 15.68 | 18.58 / 16.29 | 18.93 / 15.87 |
| shape.defending.anchor_dist_m.defender | 7.52 / 8.61 | 7.64 / 9.32 | 7.87 / 9.01 |
| shape.defending.anchor_dist_m.forward | 13.40 / 15.23 | 11.77 / 16.90 | 13.04 / 16.67 |
| shape.defending.anchor_dist_m.goalkeeper | 1.26 / 1.50 | 1.24 / 1.69 | 1.35 / 1.59 |
| shape.defending.anchor_dist_m.midfielder | 12.97 / 13.55 | 13.42 / 11.22 | 15.86 / 14.53 |
| shape.defending.anchor_dist_shape_m.defender | 7.91 / 8.80 | 7.41 / 10.28 | 8.39 / 9.43 |
| shape.defending.anchor_dist_shape_m.forward | 9.14 / 10.34 | 9.08 / 11.60 | 10.63 / 10.82 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.30 / 9.54 | 9.03 / 6.84 | 11.42 / 10.46 |
| shape.defending.bbox_area_m2 | 375.5 / 268.8 | 413.4 / 251.7 | 393.8 / 246.6 |
| shape.defending.bbox_depth_m | 21.56 / 16.30 | 24.65 / 14.28 | 23.78 / 15.05 |
| shape.defending.bbox_width_m | 17.43 / 16.03 | 16.95 / 17.29 | 17.26 / 15.70 |
| shape.defending.length_m | 21.56 / 16.30 | 24.65 / 14.28 | 23.78 / 15.05 |
| shape.defending.line_x_std_m | 6.74 / 4.40 | 8.16 / 3.76 | 8.32 / 3.92 |
| shape.defending.line_x_variance_m2 | 67.76 / 31.41 | 93.42 / 23.55 | 100.3 / 24.58 |
| shape.defending.nearest_mate_mean_m | 11.21 / 9.52 | 12.17 / 9.08 | 11.56 / 8.98 |
| shape.defending.nearest_mate_p10_m | 4.58 / 3.74 | 4.99 / 3.24 | 4.22 / 3.29 |
| shape.defending.pct_of_open_play | 38.18 / 61.82 | 43.86 / 56.14 | 38.82 / 61.18 |
| shape.defending.pct_outfield_behind_ball | 70.01 / 66.29 | 76.97 / 54.51 | 70.86 / 64.01 |
| shape.defending.stretch_m | 10.29 / 8.45 | 11.02 / 8.30 | 10.95 / 8.04 |
| shape.defending.swarm2_pct | 2.12 / 0.31 | 0.70 / 0.78 | 2.31 / 0.77 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 17.43 / 16.03 | 16.95 / 17.29 | 17.26 / 15.70 |
| support.carrier_pct_of_open_play | 22.49 / 15.72 | 24.20 / 12.66 | 24.76 / 11.14 |
| support.cluster_pct | 3.66 / 10.03 | 5.47 / 8.52 | 4.02 / 11.07 |
| support.depth_m | 22.98 / 20.72 | 22.78 / 18.34 | 23.73 / 16.95 |
| support.forward_options_mean | 0.36 / 0.23 | 0.22 / 0.45 | 0.25 / 0.28 |
| support.nearest_option_dist_m | 13.25 / 12.15 | 12.91 / 12.29 | 13.09 / 12.23 |
| support.open_options_mean | 1.27 / 0.77 | 1.22 / 1.13 | 1.22 / 0.90 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 74.83 / 60.61 | 74.80 / 55.26 | 73.55 / 46.39 |
| support.passes_completed_tracked | 147 / 99 | 127 / 114 | 155 / 97 |
| support.release_pass_completed_pct | 100 / 16.67 | 66.67 / 55.56 | 60 / 50 |
| support.releases_per_10min | 10 / 6 | 8.96 / 8.96 | 5 / 4 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 7 / 3 | 11.95 / 1.00 | 9 / 4 |
| support.ticks_with_le1_option_pct | 55.28 / 73.70 | 59.38 / 58.94 | 57.25 / 69.03 |
| support.width_m | 17.85 / 14.95 | 17.07 / 15.76 | 16.67 / 15.07 |
| trans.count_per_10min | 50 / 64 | 44.81 / 61.74 | 42 / 57 |
| trans.counterpress_pct | 70 / 59.38 | 71.11 / 46.77 | 80.95 / 47.37 |
| trans.forward_recovery_speed_mps_0_5s | 6.80 / 6.48 | 6.59 / 6.40 | 6.55 / 6.04 |
| trans.forward_sprint_share_0_5s | 67.88 / 62.11 | 62.03 / 60.59 | 64.48 / 53.89 |
| trans.forward_sprint_share_0_5s_7mps | 53.78 / 48.93 | 50.86 / 46.34 | 49.86 / 41.20 |
| trans.forwards_staying_high_mean | 1 / 0.62 | 0.50 / 0.69 | 0.67 / 0.72 |
| trans.in_shape_at_turnover_pct | 84.85 / 65.79 | 87.18 / 43.24 | 78.79 / 35.56 |
| trans.mid_recovery_speed_mps_0_5s | 6.57 / 6.21 | 6.45 / 6.15 | 6.45 / 6.18 |
| trans.mid_sprint_share_0_5s | 63.99 / 57.76 | 63.61 / 57.85 | 61.53 / 58.46 |
| trans.mid_sprint_share_0_5s_7mps | 50.71 / 45.74 | 52.95 / 44.20 | 49.53 / 42.88 |
| trans.outfield_stamina_end_permille | 850.8 / 937.5 | 763.8 / 712 | 835.8 / 766 |
| trans.pct_outfield_behind_ball_at_3s | 65.28 / 63.28 | 61.11 / 38.24 | 63.24 / 58.82 |
| trans.pct_outfield_behind_ball_at_6s | 66.67 / 67.31 | 75 / 44.23 | 41.67 / 58.33 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 34 / 40.62 | 13.33 / 40.32 | 21.43 / 21.05 |
| trans.time_to_shape_s | 0.22 / 0.63 | 0.19 / 0.91 | 0.20 / 1.17 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 38 / 43.75 | 13.33 / 54.84 | 23.81 / 31.58 |
| trans.time_to_shape_static_s | 0.09 / 0.42 | 0.12 / 0.50 | 0.20 / 1.11 |

GK scenario field: not present in the public state.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `268c5815f263000d` | 4-1 |
| 2 | `43b07ef1c57f4ef4` | 8-2 |
| 3 | `bee51cb10e7d9d49` | 8-1 |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.02, shots_total = 18.67, ticks_simulated = 39628.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6.67 | 1.33 | **4** |
| interceptions | 30 | 28.33 | **29.17** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 75.01 | 77.05 | **76.03** |
| possession_pct | 62.74 | 37.26 | **50** |
| shot_dist_mean_m | 10.76 | 9.24 | **10.00** |
| shot_in_box_pct | 98.41 | 100 | **99.21** |
| shots | 14.67 | 4 | **9.33** |
| shots_on_target | 11.33 | 2.67 | **7** |
| tackles_won | 17.33 | 6.67 | **12** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 52.02 | **38.51** |
| catches | 0.33 | 3.33 | **1.83** |
| claims_non_save | 6 | 1.33 | **3.67** |
| dive.count | 2.67 | 7.67 | **5.17** |
| dive.down_max_ticks | 34.67 | 36.67 | **35.67** |
| dive.down_mean_ticks | 27.17 | 27.16 | **27.16** |
| dive.duration_max_ticks | 45.33 | 50.33 | **47.83** |
| dive.duration_mean_ticks | 33.39 | 30.72 | **32.05** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 41.67 | 77.29 | **59.48** |
| dive.live_ball_down.airborne_ticks_per_10min | 33.32 | 72.47 | **52.90** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 34.32 | 73.47 | **53.89** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.33 | 1.66 | **2.50** |
| dive.live_ball_down_ticks | 37.67 | 75.33 | **56.50** |
| dive.live_ball_down_ticks_per_10min | 37.65 | 75.13 | **56.39** |
| dive.per_10min | 2.66 | 7.65 | **5.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.44 | 68.72 | **68.58** |
| excursion_mean_s | 0.98 | 0.96 | **0.97** |
| excursions_gt1s_per_10min | 2.00 | 4.32 | **3.16** |
| gathers | 6.33 | 4.67 | **5.50** |
| goals_conceded | 1.33 | 6.67 | **4** |
| goals_conceded_gk_gt3m_off_line | 1 | 5.67 | **3.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.64 | 5.28 | **4.46** |
| line_dist_max_m | 8.37 | 8.03 | **8.20** |
| line_dist_mean_m | 4.46 | 4.43 | **4.44** |
| parries | 0.67 | 2 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.85 | 2.14 | **1.49** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5.67 | 13 | **9.33** |
| rush_per_10min | 5.66 | 12.98 | **9.32** |
| saves | 1 | 5.33 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.25 | 17.38 | **19.32** |
| attacking.anchor_dist_m.forward | 22.71 | 22.58 | **22.65** |
| attacking.anchor_dist_m.goalkeeper | 2.31 | 2.23 | **2.27** |
| attacking.anchor_dist_m.midfielder | 17.52 | 17.65 | **17.58** |
| attacking.anchor_dist_shape_m.defender | 16.20 | 14.39 | **15.29** |
| attacking.anchor_dist_shape_m.forward | 19.28 | 17.30 | **18.29** |
| attacking.anchor_dist_shape_m.midfielder | 11.48 | 10.51 | **11.00** |
| attacking.bbox_area_m2 | 2135.4 | 1854.7 | **1995.0** |
| attacking.bbox_depth_m | 46.06 | 41.15 | **43.60** |
| attacking.bbox_width_m | 45.56 | 43.73 | **44.64** |
| attacking.length_m | 46.06 | 41.15 | **43.60** |
| attacking.nearest_mate_mean_m | 12.45 | 11.43 | **11.94** |
| attacking.nearest_mate_p10_m | 6.07 | 4.76 | **5.42** |
| attacking.pct_of_open_play | 62.55 | 37.45 | **50** |
| attacking.stretch_m | 20.48 | 19.11 | **19.79** |
| attacking.width_m | 45.56 | 43.73 | **44.64** |
| defending.anchor_dist_m.defender | 18.29 | 18.28 | **18.29** |
| defending.anchor_dist_m.forward | 23.50 | 25.48 | **24.49** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.58 | **2.53** |
| defending.anchor_dist_m.midfielder | 16.45 | 18.13 | **17.29** |
| defending.anchor_dist_shape_m.defender | 15.86 | 16.47 | **16.17** |
| defending.anchor_dist_shape_m.forward | 18.57 | 19.38 | **18.97** |
| defending.anchor_dist_shape_m.midfielder | 10.29 | 10.88 | **10.58** |
| defending.bbox_area_m2 | 1691.5 | 1390.0 | **1540.8** |
| defending.bbox_depth_m | 41.76 | 36.05 | **38.90** |
| defending.bbox_width_m | 39.37 | 36.93 | **38.15** |
| defending.length_m | 41.76 | 36.05 | **38.90** |
| defending.line_x_std_m | 6.36 | 4.59 | **5.47** |
| defending.line_x_variance_m2 | 68.83 | 38.19 | **53.51** |
| defending.nearest_mate_mean_m | 10.93 | 9.90 | **10.41** |
| defending.nearest_mate_p10_m | 5.57 | 4.54 | **5.05** |
| defending.pct_of_open_play | 37.45 | 62.55 | **50** |
| defending.pct_outfield_behind_ball | 73.85 | 68.91 | **71.38** |
| defending.stretch_m | 18.09 | 15.78 | **16.94** |
| defending.swarm2_pct | 0.74 | 0.77 | **0.76** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.37 | 36.93 | **38.15** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.63 | 43.93 | **35.78** |
| counterpress_pct | 76.80 | 45.90 | **61.35** |
| forward_recovery_speed_mps_0_5s | 7.29 | 6.84 | **7.07** |
| forward_sprint_share_0_5s | 72.49 | 65.16 | **68.83** |
| forward_sprint_share_0_5s_7mps | 61.43 | 54.09 | **57.76** |
| forwards_staying_high_mean | 0.99 | 1.38 | **1.18** |
| in_shape_at_turnover_pct | 80.83 | 45.98 | **63.41** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.42 | **6.47** |
| mid_sprint_share_0_5s | 61.92 | 59.54 | **60.73** |
| mid_sprint_share_0_5s_7mps | 50.15 | 46.60 | **48.37** |
| outfield_stamina_end_permille | 906.0 | 884.1 | **895.1** |
| pct_outfield_behind_ball_at_3s | 71.33 | 66.01 | **68.67** |
| pct_outfield_behind_ball_at_6s | 88.33 | 71.12 | **79.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.84 | 26.77 | **22.31** |
| time_to_shape_s | 0.55 | 1.05 | **0.80** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.31 | 34.55 | **27.43** |
| time_to_shape_static_s | 0.42 | 0.50 | **0.46** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.87 | 12.18 | **16.53** |
| cluster_pct | 4.42 | 11.47 | **7.95** |
| depth_m | 43.91 | 39.94 | **41.93** |
| forward_options_mean | 0.63 | 0.49 | **0.56** |
| nearest_option_dist_m | 13.54 | 12.50 | **13.02** |
| open_options_mean | 2.87 | 2.66 | **2.76** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.78 | 54.79 | **63.79** |
| passes_completed_tracked | 129 | 93.33 | **111.2** |
| release_pass_completed_pct | 0 | 50 | **25** |
| releases_per_10min | 0.33 | 0.67 | **0.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.00 | 2.66 | **3.83** |
| ticks_with_le1_option_pct | 33.82 | 43.06 | **38.44** |
| width_m | 43.94 | 43.56 | **43.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.38 | 10.57 | **10.48** |
| accel_gt10_pct | 48.98 | 51.88 | **50.43** |
| accel_mean_mps2 | 10.36 | 10.51 | **10.43** |
| class_time_pct.0 | 7.80 | 5.30 | **6.55** |
| class_time_pct.1 | 3.03 | 3.98 | **3.51** |
| class_time_pct.2 | 67.75 | 75.58 | **71.67** |
| class_time_pct.3 | 21.42 | 15.14 | **18.28** |
| dspeed_max_mps_per_tick | 4.84 | 6.61 | **5.73** |
| heading_change_p95_deg_per_tick_gt3mps | 3.25 | 3.19 | **3.22** |
| heading_change_pct.0_10 | 99.62 | 99.66 | **99.64** |
| heading_change_pct.10_45 | 0.38 | 0.33 | **0.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.48 | 10.94 | **14.21** |
| lateral_accel_mean_mps2 | 7.68 | 7.85 | **7.77** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 306.4 | 106.9 | **206.7** |
| side_flips_by_class.0_share_pct | 56.96 | 23.25 | **40.10** |
| side_flips_by_class.1_per_player_min | 118.5 | 44.72 | **81.63** |
| side_flips_by_class.1_share_pct | 8.57 | 7.33 | **7.95** |
| side_flips_by_class.2_per_player_min | 15.58 | 18.18 | **16.88** |
| side_flips_by_class.2_share_pct | 25.16 | 56.19 | **40.67** |
| side_flips_by_class.3_per_player_min | 18.27 | 21.41 | **19.84** |
| side_flips_by_class.3_share_pct | 9.31 | 13.24 | **11.27** |
| side_flips_cause.desired_per_player_min | 28.62 | 7.16 | **17.89** |
| side_flips_cause.filter_per_player_min | 11.35 | 14.92 | **13.14** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.14 | **1.20** |
| side_flips_cause.sampler_per_player_min | 0.71 | 1.23 | **0.97** |
| side_flips_per_player_min | 41.95 | 24.45 | **33.20** |
| side_flips_schmitt_per_player_min | 33.09 | 34.09 | **33.59** |
| side_flips_speed_ge3_per_player_min | 50.91 | 26.96 | **38.93** |
| side_flips_speed_lt3_per_player_min | 11.19 | 14.85 | **13.02** |
| speed_oscillation_pct | 3.23 | 3.37 | **3.30** |
| turn_rate_mean_deg_per_s | 87.72 | 91.34 | **89.53** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.22 | 0.22 | **0.22** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.13 | 1.13 | **1.13** |
| any.stuck_mean_ticks | 20.19 | 20.19 | **20.19** |
| any.stuck_pairs | 3.33 | 3.33 | **3.33** |
| any.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| any.ticks_per_min | 9.82 | 9.82 | **9.82** |
| correction_vel_corrected_p50_mps | 0.69 | 0.96 | **0.83** |
| correction_vel_corrected_p99_mps | 11.53 | 12.47 | **12.00** |
| correction_vel_corrected_pct | 0.05 | 0.07 | **0.06** |
| correction_vel_max_mps | 13.08 | 13.36 | **13.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.06 | **0.05** |
| opponent.depth_max_m | 0.22 | 0.22 | **0.22** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.07 | 1.07 | **1.07** |
| opponent.stuck_mean_ticks | 20.19 | 20.19 | **20.19** |
| opponent.stuck_pairs | 3.33 | 3.33 | **3.33** |
| opponent.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| opponent.ticks_per_min | 9.75 | 9.75 | **9.75** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.01 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 381.2 | 381.2 | **381.2** |
| depth.max_cm | 22.31 | 22.31 | **22.31** |
| depth.mean_cm | 0.92 | 0.92 | **0.92** |
| depth.onset_closing_speed_deep_mean_mps | 0.42 | 0.42 | **0.42** |
| depth.onset_closing_speed_mean_mps | 2.90 | 2.90 | **2.90** |
| depth.onset_closing_speed_shallow_mean_mps | 3.32 | 3.32 | **3.32** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt5cm_per_10min | 2.33 | 2.33 | **2.33** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 2.33 | 2.33 | **2.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.63 | 42.80 | **43.22** |
| dual_chaser_pct_of_loose | 15.01 | 15.96 | **15.49** |
| dual_chaser_ticks_per_min | 352.6 | 374.1 | **363.3** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.07 | **0.08** |
| engagers3_ticks_per_min | 0.37 | 0.50 | **0.43** |
| mark_steal_per_defender_min | 0.13 | 0.23 | **0.18** |
| max_simultaneous_chasers | 3.67 | 4.67 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.67 | 11.33 | **12.50** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 11.67 | 9 | **10.33** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 2.67 | 2.67 | **2.67** |
| jumps_outfield | 45 | 27 | **36** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 43.60 | 38.90 | 31-46 |
| width_m | 44.64 | 38.15 | 35-48 |
| stretch_m | 19.79 (outside) | 16.94 (outside) | 7-16 |
| nearest_mate_mean_m | 11.94 | 10.41 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.42 | 5.05 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 20 / 16 | 8 / 10 | 13 / 8 |
| aerial.headers_clear | 0 / 1 | 1 / 0 | 0 / 0 |
| aerial.headers_pass | 20 / 12 | 6 / 7 | 9 / 8 |
| aerial.headers_shot | 0 / 3 | 1 / 3 | 4 / 0 |
| aerial.jumps_gk | 3 / 0 | 5 / 2 | 0 / 6 |
| aerial.jumps_outfield | 55 / 34 | 40 / 28 | 40 / 19 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.22 / 0.22 | 0.22 / 0.22 | 0.22 / 0.22 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 1.50 / 1.50 | 1 / 1 | 0.90 / 0.90 |
| collision.any.stuck_mean_ticks | 15 / 15 | 20.33 / 20.33 | 25.25 / 25.25 |
| collision.any.stuck_pairs | 3 / 3 | 3 / 3 | 4 / 4 |
| collision.any.ticks_gt1cm_per_min | 0.30 / 0.30 | 0.30 / 0.30 | 0.10 / 0.10 |
| collision.any.ticks_per_min | 9.60 / 9.60 | 8.60 / 8.60 | 11.25 / 11.25 |
| collision.correction_vel_corrected_p50_mps | 0.96 / 0.78 | 0.50 / 1.06 | 0.61 / 1.04 |
| collision.correction_vel_corrected_p99_mps | 12.69 / 12.17 | 12.30 / 12.82 | 9.62 / 12.42 |
| collision.correction_vel_corrected_pct | 0.05 / 0.06 | 0.04 / 0.05 | 0.07 / 0.10 |
| collision.correction_vel_max_mps | 13.83 / 13.33 | 12.61 / 13.23 | 12.81 / 13.51 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.04 / 0.05 | 0.03 / 0.04 | 0.05 / 0.08 |
| collision.opponent.depth_max_m | 0.22 / 0.22 | 0.22 / 0.22 | 0.22 / 0.22 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 1.40 / 1.40 | 1 / 1 | 0.80 / 0.80 |
| collision.opponent.stuck_mean_ticks | 15 / 15 | 20.33 / 20.33 | 25.25 / 25.25 |
| collision.opponent.stuck_pairs | 3 / 3 | 3 / 3 | 4 / 4 |
| collision.opponent.ticks_gt1cm_per_min | 0.30 / 0.30 | 0.30 / 0.30 | 0.10 / 0.10 |
| collision.opponent.ticks_per_min | 9.50 / 9.50 | 8.60 / 8.60 | 11.15 / 11.15 |
| collision.teammate.depth_max_m | 0.01 / 0 | 0 / 0 | 0.01 / 0 |
| collision.teammate.depth_mean_m | 0.01 / 0 | 0 / 0 | 0.01 / 0 |
| collision.teammate.events_per_min | 0.10 / 0 | 0 / 0 | 0.10 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0.10 / 0 | 0 / 0 | 0.10 / 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 441.9 / 441.9 | 373 / 373 | 328.6 / 328.6 |
| collisions.depth.max_cm | 22.30 / 22.30 | 22.32 / 22.32 | 22.30 / 22.30 |
| collisions.depth.mean_cm | 0.89 / 0.89 | 1.08 / 1.08 | 0.79 / 0.79 |
| collisions.depth.onset_closing_speed_deep_mean_mps | 0.95 / 0.95 | -0.06 / -0.06 | 0.36 / 0.36 |
| collisions.depth.onset_closing_speed_mean_mps | 1.79 / 1.79 | 2.44 / 2.44 | 4.47 / 4.47 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.92 / 1.92 | 3.07 / 3.07 | 4.98 / 4.98 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 2.00 / 2.00 | 2 / 2 | 1.00 / 1.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 3.00 / 3.00 | 3 / 3 | 1.00 / 1.00 |
| collisions.depth.ticks_gt10cm_per_10min | 2.00 / 2.00 | 2 / 2 | 1.00 / 1.00 |
| collisions.depth.ticks_gt5cm_per_10min | 3.00 / 3.00 | 3 / 3 | 1.00 / 1.00 |
| coord.cruise_over72_pct | 42.86 / 40.37 | 43.50 / 42.20 | 44.54 / 45.82 |
| coord.dual_chaser_pct_of_loose | 14.62 / 14.60 | 15.45 / 15.65 | 14.96 / 17.64 |
| coord.dual_chaser_ticks_per_min | 359.0 / 358.6 | 360.5 / 365.2 | 338.2 / 398.5 |
| coord.engagers3_pct_of_carrier_ticks | 0.28 / 0.15 | 0 / 0.05 | 0 / 0 |
| coord.engagers3_ticks_per_min | 1.10 / 1.10 | 0 / 0.40 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.18 / 0.29 | 0.15 / 0.18 | 0.07 / 0.22 |
| coord.max_simultaneous_chasers | 3 / 5 | 4 / 5 | 4 / 4 |
| gk.catch_share_pct | 50 / 33.33 | 0 / 50 | NaN / 72.73 |
| gk.catches | 1 / 1 | 0 / 1 | 0 / 8 |
| gk.claims_non_save | 5 / 0 | 12 / 2 | 1 / 2 |
| gk.dive.count | 3 / 3 | 4 / 7 | 1 / 13 |
| gk.dive.down_max_ticks | 38 / 27 | 39 / 27 | 27 / 56 |
| gk.dive.down_mean_ticks | 29 / 27 | 25.50 / 25.71 | 27 / 28.77 |
| gk.dive.duration_max_ticks | 54 / 27 | 55 / 33 | 27 / 91 |
| gk.dive.duration_mean_ticks | 39.67 / 27 | 33.50 / 28 | 27 / 37.15 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 1 |
| gk.dive.in_goal_scored_pct | 0 / 100 | 25 / 85.71 | 100 / 46.15 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 39.99 / 13.00 | 55 / 65 | 4.98 / 139.4 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 40.99 / 13.00 | 57 / 65 | 4.98 / 142.4 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 3.00 / 0 | 7 / 0 | 0 / 4.98 |
| gk.dive.live_ball_down_ticks | 44 / 13 | 64 / 65 | 5 / 148 |
| gk.dive.live_ball_down_ticks_per_10min | 43.99 / 13.00 | 64 / 65 | 4.98 / 147.4 |
| gk.dive.per_10min | 3.00 / 3.00 | 4 / 7 | 1.00 / 12.95 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 76.33 / 63 | 66 / 64 | 63 / 79.15 |
| gk.excursion_mean_s | 1.48 / 0.89 | 0.72 / 0.81 | 0.74 / 1.18 |
| gk.excursions_gt1s_per_10min | 4.00 / 4.00 | 2 / 2 | 0 / 6.97 |
| gk.gathers | 6 / 1 | 12 / 3 | 1 / 10 |
| gk.goals_conceded | 1 / 4 | 2 / 8 | 1 / 8 |
| gk.goals_conceded_gk_gt3m_off_line | 1 / 3 | 2 / 6 | 0 / 8 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 3.15 / 5.21 | 5.59 / 5.03 | 2.18 / 5.59 |
| gk.line_dist_max_m | 11.00 / 8.03 | 7.88 / 8.09 | 6.22 / 7.98 |
| gk.line_dist_mean_m | 4.46 / 4.49 | 4.32 / 4.46 | 4.59 / 4.34 |
| gk.parries | 1 / 2 | 1 / 1 | 0 / 3 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | NaN / 0 |
| gk.pct_outside_6yd | 0.98 / 1.34 | 1.31 / 1.75 | 0.25 / 3.32 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 1 |
| gk.rush_count | 4 / 9 | 11 / 13 | 2 / 17 |
| gk.rush_per_10min | 4.00 / 9.00 | 11 / 13 | 1.99 / 16.93 |
| gk.saves | 2 / 3 | 1 / 2 | 0 / 11 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| human.contact.forward_kept_mean | 0.97 / NaN | 0.97 / NaN | 0.97 / NaN |
| human.contact.heading_dev_mean_deg | 3.43 / NaN | 3.08 / NaN | 3.80 / NaN |
| human.contact.heading_dev_p95_deg | 18.43 / NaN | 18.43 / NaN | 18.43 / NaN |
| human.contact.reversal_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.contact.ticks_per_10min | 776.7 / NaN | 699 / NaN | 968.0 / NaN |
| human.contact_stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumble_mean_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 4 / 1 | 8 / 2 | 8 / 1 |
| match.interceptions | 31 / 24 | 35 / 33 | 24 / 28 |
| match.offsides | 0 / 1 | 1 / 0 | 0 / 0 |
| match.passes_completed_pct | 80.11 / 73.29 | 73.30 / 75.47 | 71.61 / 82.39 |
| match.possession_pct | 65.47 / 34.53 | 62.88 / 37.12 | 59.88 / 40.12 |
| match.shot_dist_mean_m | 9.39 / 10.65 | 10.60 / 9.73 | 12.30 / 7.32 |
| match.shot_in_box_pct | 100 / 100 | 100 / 100 | 95.24 / 100 |
| match.shots | 11 / 5 | 12 / 6 | 21 / 1 |
| match.shots_on_target | 7 / 3 | 10 / 4 | 17 / 1 |
| match.tackles_won | 13 / 13 | 18 / 4 | 21 / 3 |
| move.accel_from_pos_mean_mps2 | 10.39 / 10.53 | 10.46 / 10.64 | 10.29 / 10.55 |
| move.accel_gt10_pct | 48.78 / 52.08 | 49.15 / 52.25 | 49.01 / 51.32 |
| move.accel_mean_mps2 | 10.36 / 10.48 | 10.45 / 10.57 | 10.28 / 10.47 |
| move.class_time_pct.0 | 7.98 / 5.16 | 7.80 / 5.10 | 7.62 / 5.65 |
| move.class_time_pct.1 | 2.68 / 4.17 | 3.14 / 4.27 | 3.28 / 3.51 |
| move.class_time_pct.2 | 67.20 / 75.33 | 67.42 / 75.66 | 68.64 / 75.74 |
| move.class_time_pct.3 | 22.15 / 15.34 | 21.64 / 14.97 | 20.47 / 15.10 |
| move.dspeed_max_mps_per_tick | 5.38 / 6.58 | 4.05 / 6.40 | 5.10 / 6.83 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.28 / 3.22 | 3.25 / 3.21 | 3.22 / 3.14 |
| move.heading_change_pct.0_10 | 99.62 / 99.64 | 99.60 / 99.66 | 99.63 / 99.68 |
| move.heading_change_pct.10_45 | 0.38 / 0.34 | 0.39 / 0.33 | 0.36 / 0.31 |
| move.heading_change_pct.45_90 | 0.01 / 0.02 | 0.01 / 0.01 | 0.00 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0 / 0.00 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 18.41 / 11.58 | 17.16 / 10.63 | 16.88 / 10.60 |
| move.lateral_accel_mean_mps2 | 7.62 / 7.91 | 7.66 / 7.92 | 7.76 / 7.73 |
| move.reversals_per_player_min | 0 / 0.03 | 0 / 0.03 | 0 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 308.1 / 100.6 | 306.9 / 110.5 | 304.3 / 109.6 |
| move.side_flips_by_class.0_share_pct | 57.89 / 20.47 | 57.35 / 23.41 | 55.64 / 25.87 |
| move.side_flips_by_class.1_per_player_min | 120.2 / 49.70 | 111.9 / 46.21 | 123.6 / 38.24 |
| move.side_flips_by_class.1_share_pct | 7.58 / 8.17 | 8.42 / 8.21 | 9.73 / 5.61 |
| move.side_flips_by_class.2_per_player_min | 16.21 / 19.05 | 15.51 / 17.87 | 15.02 / 17.62 |
| move.side_flips_by_class.2_share_pct | 25.66 / 56.56 | 25.05 / 56.20 | 24.76 / 55.80 |
| move.side_flips_by_class.3_per_player_min | 17.00 / 24.49 | 17.71 / 19.58 | 20.10 / 20.16 |
| move.side_flips_by_class.3_share_pct | 8.87 / 14.80 | 9.18 / 12.18 | 9.88 / 12.73 |
| move.side_flips_cause.desired_per_player_min | 28.95 / 7.03 | 28.80 / 6.92 | 28.11 / 7.52 |
| move.side_flips_cause.filter_per_player_min | 11.35 / 16.05 | 11.10 / 14.83 | 11.61 / 13.88 |
| move.side_flips_cause.limiter_per_player_min | 1.37 / 1.14 | 1.27 / 1.14 | 1.14 / 1.16 |
| move.side_flips_cause.sampler_per_player_min | 0.78 / 1.15 | 0.56 / 1.17 | 0.79 / 1.36 |
| move.side_flips_per_player_min | 42.46 / 25.37 | 41.73 / 24.06 | 41.65 / 23.92 |
| move.side_flips_schmitt_per_player_min | 32.30 / 35.11 | 33.05 / 33.53 | 33.92 / 33.63 |
| move.side_flips_speed_ge3_per_player_min | 52.34 / 27.82 | 51.04 / 26.86 | 49.36 / 26.20 |
| move.side_flips_speed_lt3_per_player_min | 9.82 / 16.21 | 10.95 / 14.10 | 12.80 / 14.23 |
| move.speed_oscillation_pct | 3.23 / 3.46 | 3.25 / 3.32 | 3.21 / 3.34 |
| move.turn_rate_mean_deg_per_s | 88.09 / 93.84 | 87.84 / 92.24 | 87.23 / 87.94 |
| shape.attacking.anchor_dist_m.defender | 22.74 / 17.82 | 20.89 / 17.64 | 20.11 / 16.69 |
| shape.attacking.anchor_dist_m.forward | 24.61 / 24.06 | 23.45 / 21.66 | 20.06 / 22.02 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.40 / 2.20 | 2.27 / 2.20 | 2.27 / 2.28 |
| shape.attacking.anchor_dist_m.midfielder | 17.40 / 18.91 | 17.71 / 18.34 | 17.45 / 15.69 |
| shape.attacking.anchor_dist_shape_m.defender | 18.54 / 13.93 | 15.99 / 14.14 | 14.07 / 15.10 |
| shape.attacking.anchor_dist_shape_m.forward | 20.59 / 18.56 | 19.24 / 16.75 | 17.99 / 16.59 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.36 / 11.11 | 10.44 / 11.47 | 12.64 / 8.96 |
| shape.attacking.bbox_area_m2 | 2176.2 / 1694.3 | 2191.5 / 1920.6 | 2038.5 / 1949.2 |
| shape.attacking.bbox_depth_m | 46.35 / 38.50 | 46.65 / 42.96 | 45.17 / 41.99 |
| shape.attacking.bbox_width_m | 46.05 / 42.81 | 46.10 / 43.48 | 44.52 / 44.89 |
| shape.attacking.length_m | 46.35 / 38.50 | 46.65 / 42.96 | 45.17 / 41.99 |
| shape.attacking.nearest_mate_mean_m | 12.69 / 10.77 | 12.65 / 11.56 | 12.00 / 11.97 |
| shape.attacking.nearest_mate_p10_m | 6.23 / 4.70 | 5.87 / 4.89 | 6.12 / 4.70 |
| shape.attacking.pct_of_open_play | 65.88 / 34.12 | 63.77 / 36.23 | 57.99 / 42.01 |
| shape.attacking.stretch_m | 20.65 / 18.29 | 20.76 / 19.33 | 20.03 / 19.70 |
| shape.attacking.width_m | 46.05 / 42.81 | 46.10 / 43.48 | 44.52 / 44.89 |
| shape.defending.anchor_dist_m.defender | 18.92 / 17.96 | 18.93 / 19.69 | 17.03 / 17.18 |
| shape.defending.anchor_dist_m.forward | 25.55 / 26.39 | 23.92 / 24.47 | 21.02 / 25.59 |
| shape.defending.anchor_dist_m.goalkeeper | 2.50 / 2.50 | 2.48 / 2.53 | 2.45 / 2.73 |
| shape.defending.anchor_dist_m.midfielder | 16.90 / 18.35 | 16.33 / 18.87 | 16.11 / 17.17 |
| shape.defending.anchor_dist_shape_m.defender | 16.83 / 15.86 | 16.75 / 16.41 | 14.00 / 17.14 |
| shape.defending.anchor_dist_shape_m.forward | 19.98 / 20.07 | 18.45 / 19.48 | 17.27 / 18.59 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.39 / 11.12 | 9.22 / 11.36 | 11.26 / 10.15 |
| shape.defending.bbox_area_m2 | 1689.3 / 1315.4 | 1686.6 / 1347.4 | 1698.6 / 1507.3 |
| shape.defending.bbox_depth_m | 40.93 / 34.98 | 41.67 / 35.91 | 42.68 / 37.24 |
| shape.defending.bbox_width_m | 39.96 / 35.99 | 39.40 / 36.26 | 38.75 / 38.55 |
| shape.defending.length_m | 40.93 / 34.98 | 41.67 / 35.91 | 42.68 / 37.24 |
| shape.defending.line_x_std_m | 7.27 / 4.14 | 6.15 / 4.16 | 5.68 / 5.46 |
| shape.defending.line_x_variance_m2 | 82.36 / 34.76 | 67.79 / 31.55 | 56.35 / 48.27 |
| shape.defending.nearest_mate_mean_m | 10.89 / 9.72 | 10.85 / 9.66 | 11.06 / 10.31 |
| shape.defending.nearest_mate_p10_m | 5.51 / 4.69 | 5.23 / 4.33 | 5.96 / 4.60 |
| shape.defending.pct_of_open_play | 34.12 / 65.88 | 36.23 / 63.77 | 42.01 / 57.99 |
| shape.defending.pct_outfield_behind_ball | 68.93 / 74.31 | 70.97 / 72.21 | 81.64 / 60.20 |
| shape.defending.stretch_m | 18.12 / 15.23 | 18.08 / 15.57 | 18.07 / 16.54 |
| shape.defending.swarm2_pct | 0.81 / 0.36 | 1.11 / 0.49 | 0.31 / 1.45 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 39.96 / 35.99 | 39.40 / 36.26 | 38.75 / 38.55 |
| support.carrier_pct_of_open_play | 19.88 / 10.89 | 20.49 / 12.82 | 22.25 / 12.83 |
| support.cluster_pct | 3.97 / 12.13 | 4.27 / 7.24 | 5.04 / 15.05 |
| support.depth_m | 43.73 / 36.91 | 43.97 / 42.85 | 44.05 / 40.06 |
| support.forward_options_mean | 0.76 / 0.42 | 0.73 / 0.51 | 0.41 / 0.55 |
| support.nearest_option_dist_m | 13.21 / 12.24 | 13.81 / 12.84 | 13.61 / 12.42 |
| support.open_options_mean | 3.24 / 2.75 | 2.75 / 2.23 | 2.61 / 3.00 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 76.03 / 48.81 | 75 / 59.09 | 67.33 / 56.48 |
| support.passes_completed_tracked | 146 / 84 | 140 / 88 | 101 / 108 |
| support.release_pass_completed_pct | 0 / 100 | NaN / NaN | NaN / 0 |
| support.releases_per_10min | 1.00 / 1.00 | 0 / 0 | 0 / 1.00 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 6.00 / 3.00 | 6 / 2 | 2.99 / 2.99 |
| support.ticks_with_le1_option_pct | 25.89 / 41.65 | 37.04 / 51.52 | 38.51 / 36.01 |
| support.width_m | 44.48 / 42.62 | 43.98 / 43.01 | 43.35 / 45.04 |
| trans.count_per_10min | 23.99 / 37.99 | 31 / 49 | 27.88 / 44.81 |
| trans.counterpress_pct | 70.83 / 39.47 | 77.42 / 44.90 | 82.14 / 53.33 |
| trans.forward_recovery_speed_mps_0_5s | 7.36 / 6.76 | 7.10 / 6.86 | 7.41 / 6.90 |
| trans.forward_sprint_share_0_5s | 73.81 / 63.72 | 69.21 / 65.95 | 74.45 / 65.80 |
| trans.forward_sprint_share_0_5s_7mps | 62.69 / 52.25 | 58.20 / 55.20 | 63.41 / 54.82 |
| trans.forwards_staying_high_mean | 0.80 / 1.45 | 0.50 / 1.23 | 1.67 / 1.46 |
| trans.in_shape_at_turnover_pct | 80 / 52.78 | 75 / 41.18 | 87.50 / 44 |
| trans.mid_recovery_speed_mps_0_5s | 6.44 / 6.31 | 6.63 / 6.43 | 6.49 / 6.53 |
| trans.mid_sprint_share_0_5s | 59.82 / 57.39 | 64.64 / 60.09 | 61.29 / 61.14 |
| trans.mid_sprint_share_0_5s_7mps | 49.07 / 44.80 | 52.19 / 46.59 | 49.19 / 48.40 |
| trans.outfield_stamina_end_permille | 916.3 / 895.4 | 912.8 / 897.1 | 889 / 859.9 |
| trans.pct_outfield_behind_ball_at_3s | 75.56 / 75.31 | 62.73 / 62.06 | 75.71 / 60.67 |
| trans.pct_outfield_behind_ball_at_6s | 90 / 69.50 | 95 / 70.77 | 80 / 73.08 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 16.67 / 5.26 | 22.58 / 30.61 | 14.29 / 44.44 |
| trans.time_to_shape_s | 0.67 / 0.95 | 0.66 / 1.08 | 0.31 / 1.11 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 20.83 / 15.79 | 25.81 / 36.73 | 14.29 / 51.11 |
| trans.time_to_shape_static_s | 0.63 / 0.68 | 0.55 / 0.42 | 0.09 / 0.40 |

GK scenario field: not present in the public state.


