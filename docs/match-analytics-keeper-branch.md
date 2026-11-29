# Match analytics

## 5v5 hard vs hard (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty hard --away-difficulty hard`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f309f71113345a72` | 1-4 |
| 2 | `d1b504d0370dd76a` | 0-3 |
| 3 | `863f426cea458c91` | 3-2 |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10, open_play_pct_of_ticks = 93.85, shots_total = 51, ticks_simulated = 38360.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0 | **0.33** |
| goals | 1.33 | 3 | **2.17** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 89.60 | 90.05 | **89.83** |
| possession_pct | 48.65 | 51.35 | **50** |
| shots | 25 | 26 | **25.50** |
| shots_on_target | 20.67 | 22.33 | **21.50** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.88 | 64.70 | **59.29** |
| catches | 11 | 13.33 | **12.17** |
| claims_non_save | 2 | 1.67 | **1.83** |
| dive.count | 18.33 | 17.33 | **17.83** |
| dive.down_max_ticks | 39.33 | 37.33 | **38.33** |
| dive.down_mean_ticks | 22.28 | 24.36 | **23.32** |
| dive.duration_max_ticks | 55.67 | 50.67 | **53.17** |
| dive.duration_mean_ticks | 30.96 | 32.67 | **31.82** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 3.51 | 0 | **1.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 229 | 200 | **214.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 242.3 | 206.3 | **224.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 46 | 27.67 | **36.83** |
| dive.live_ball_down_ticks | 288.3 | 234 | **261.2** |
| dive.live_ball_down_ticks_per_10min | 288.3 | 234 | **261.2** |
| dive.per_10min | 18.33 | 17.33 | **17.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.56 | 64.07 | **62.31** |
| excursion_mean_s | 0.46 | 0.93 | **0.70** |
| excursions_gt1s_per_10min | 0.33 | 0.67 | **0.50** |
| gathers | 13 | 15 | **14** |
| goals_conceded | 3 | 1.33 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 2.12 | **2.49** |
| line_dist_max_m | 6.46 | 7.38 | **6.92** |
| line_dist_mean_m | 3.02 | 3.05 | **3.04** |
| parries | 9.33 | 7.33 | **8.33** |
| parry_central_rest_pct | 10.83 | 0 | **5.42** |
| pct_outside_6yd | 0.08 | 0.16 | **0.12** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 20.33 | 20.67 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.25 | 8.43 | **7.84** |
| attacking.anchor_dist_m.forward | 14.79 | 14.84 | **14.82** |
| attacking.anchor_dist_m.goalkeeper | 1.25 | 1.25 | **1.25** |
| attacking.anchor_dist_m.midfielder | 15.04 | 17.16 | **16.10** |
| attacking.anchor_dist_shape_m.defender | 6.65 | 7.13 | **6.89** |
| attacking.anchor_dist_shape_m.forward | 9.81 | 10.27 | **10.04** |
| attacking.anchor_dist_shape_m.midfielder | 9.88 | 12.55 | **11.22** |
| attacking.bbox_area_m2 | 341.5 | 347.5 | **344.5** |
| attacking.bbox_depth_m | 19.51 | 19.27 | **19.39** |
| attacking.bbox_width_m | 16.67 | 17.09 | **16.88** |
| attacking.length_m | 19.51 | 19.27 | **19.39** |
| attacking.nearest_mate_mean_m | 10.60 | 10.58 | **10.59** |
| attacking.nearest_mate_p10_m | 4.08 | 4.00 | **4.04** |
| attacking.pct_of_open_play | 49.16 | 50.84 | **50** |
| attacking.stretch_m | 9.50 | 9.52 | **9.51** |
| attacking.width_m | 16.67 | 17.09 | **16.88** |
| defending.anchor_dist_m.defender | 7.45 | 7.11 | **7.28** |
| defending.anchor_dist_m.forward | 14.91 | 14.29 | **14.60** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.33 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.56 | 15.77 | **15.17** |
| defending.anchor_dist_shape_m.defender | 8.16 | 8.07 | **8.11** |
| defending.anchor_dist_shape_m.forward | 9.83 | 9.34 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 10.15 | 11.60 | **10.88** |
| defending.bbox_area_m2 | 314.7 | 335.0 | **324.9** |
| defending.bbox_depth_m | 19.81 | 19.81 | **19.81** |
| defending.bbox_width_m | 15.72 | 16.43 | **16.08** |
| defending.length_m | 19.81 | 19.81 | **19.81** |
| defending.line_x_std_m | 6.31 | 5.87 | **6.09** |
| defending.line_x_variance_m2 | 62.42 | 54.02 | **58.22** |
| defending.nearest_mate_mean_m | 10.26 | 10.69 | **10.47** |
| defending.nearest_mate_p10_m | 3.91 | 4.46 | **4.19** |
| defending.pct_of_open_play | 50.84 | 49.16 | **50** |
| defending.pct_outfield_behind_ball | 66.96 | 69.09 | **68.02** |
| defending.stretch_m | 9.42 | 9.50 | **9.46** |
| defending.swarm2_pct | 0.34 | 0.12 | **0.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.72 | 16.43 | **16.08** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29 | 27.33 | **28.17** |
| counterpress_pct | 31.90 | 36.36 | **34.13** |
| forward_recovery_speed_mps_0_5s | 6.51 | 6.28 | **6.39** |
| forward_sprint_share_0_5s | 65.33 | 59.82 | **62.58** |
| forward_sprint_share_0_5s_7mps | 50.01 | 44.69 | **47.35** |
| forwards_staying_high_mean | 0.79 | 0.68 | **0.74** |
| in_shape_at_turnover_pct | 80.68 | 78.88 | **79.78** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.32 | **6.29** |
| mid_sprint_share_0_5s | 60.42 | 61.53 | **60.97** |
| mid_sprint_share_0_5s_7mps | 49.01 | 49.65 | **49.33** |
| outfield_stamina_end_permille | 774.3 | 822 | **798.2** |
| pct_outfield_behind_ball_at_3s | 65.01 | 71.76 | **68.39** |
| pct_outfield_behind_ball_at_6s | 62.84 | 68.52 | **65.68** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.06 | 8.94 | **13.50** |
| time_to_shape_s | 0.44 | 0.47 | **0.45** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.82 | 18.33 | **21.08** |
| time_to_shape_static_s | 0.11 | 0.19 | **0.15** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.36 | 19.02 | **18.69** |
| cluster_pct | 3.23 | 7.01 | **5.12** |
| depth_m | 20.90 | 20.30 | **20.60** |
| forward_options_mean | 0.32 | 0.31 | **0.31** |
| nearest_option_dist_m | 12.25 | 12.22 | **12.24** |
| open_options_mean | 1.52 | 1.43 | **1.48** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.38 | 75.57 | **75.48** |
| passes_completed_tracked | 128.3 | 128.3 | **128.3** |
| release_pass_completed_pct | 78.95 | 82.13 | **80.54** |
| releases_per_10min | 14.33 | 16.67 | **15.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3 | 1.67 | **2.33** |
| ticks_with_le1_option_pct | 46.58 | 49.91 | **48.24** |
| width_m | 16.24 | 16.11 | **16.17** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.93 | 11.14 | **11.03** |
| accel_gt10_pct | 50.99 | 51.85 | **51.42** |
| accel_mean_mps2 | 10.89 | 11.09 | **10.99** |
| class_time_pct.0 | 11.99 | 12.22 | **12.11** |
| class_time_pct.1 | 7.84 | 7.33 | **7.58** |
| class_time_pct.2 | 65.19 | 65.98 | **65.58** |
| class_time_pct.3 | 14.98 | 14.48 | **14.73** |
| dspeed_max_mps_per_tick | 4.04 | 3.88 | **3.96** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.41 | **3.41** |
| heading_change_pct.0_10 | 99.43 | 99.42 | **99.42** |
| heading_change_pct.10_45 | 0.55 | 0.56 | **0.55** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.15 | 16.86 | **17.00** |
| lateral_accel_mean_mps2 | 8.17 | 8.31 | **8.24** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.1 | 110.7 | **112.4** |
| side_flips_by_class.0_share_pct | 37.16 | 37.05 | **37.11** |
| side_flips_by_class.1_per_player_min | 45.52 | 45.05 | **45.29** |
| side_flips_by_class.1_share_pct | 9.69 | 9.05 | **9.37** |
| side_flips_by_class.2_per_player_min | 24.32 | 24.56 | **24.44** |
| side_flips_by_class.2_share_pct | 43.05 | 44.40 | **43.72** |
| side_flips_by_class.3_per_player_min | 24.82 | 23.98 | **24.40** |
| side_flips_by_class.3_share_pct | 10.09 | 9.50 | **9.79** |
| side_flips_cause.desired_per_player_min | 15.27 | 14.84 | **15.06** |
| side_flips_cause.filter_per_player_min | 17.94 | 17.79 | **17.86** |
| side_flips_cause.limiter_per_player_min | 1.97 | 2.14 | **2.06** |
| side_flips_cause.sampler_per_player_min | 1.63 | 1.75 | **1.69** |
| side_flips_per_player_min | 36.82 | 36.52 | **36.67** |
| side_flips_schmitt_per_player_min | 40.77 | 39.74 | **40.25** |
| side_flips_speed_ge3_per_player_min | 47.68 | 47.37 | **47.53** |
| side_flips_speed_lt3_per_player_min | 12.81 | 11.70 | **12.25** |
| speed_oscillation_pct | 4.49 | 4.48 | **4.48** |
| turn_rate_mean_deg_per_s | 101.6 | 101.3 | **101.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.77 | 1.77 | **1.77** |
| any.stuck_mean_ticks | 23.83 | 23.83 | **23.83** |
| any.stuck_pairs | 7.33 | 7.33 | **7.33** |
| any.ticks_gt1cm_per_min | 5.13 | 5.13 | **5.13** |
| any.ticks_per_min | 20.77 | 20.77 | **20.77** |
| correction_vel_corrected_p50_mps | 0.75 | 0.73 | **0.74** |
| correction_vel_corrected_p99_mps | 12.92 | 12.14 | **12.53** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.51 | 12.82 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.73 | 1.73 | **1.73** |
| opponent.stuck_mean_ticks | 23.83 | 23.83 | **23.83** |
| opponent.stuck_pairs | 7.33 | 7.33 | **7.33** |
| opponent.ticks_gt1cm_per_min | 5.13 | 5.13 | **5.13** |
| opponent.ticks_per_min | 20.57 | 20.57 | **20.57** |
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
| depth.carrier_episode_mean_ticks | 13.48 | 13.48 | **13.48** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 819.7 | 819.7 | **819.7** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 2.17 | 2.17 | **2.17** |
| depth.onset_closing_speed_shallow_mean_mps | 2.17 | 2.17 | **2.17** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.26 | 38.00 | **37.13** |
| dual_chaser_pct_of_loose | 17.00 | 15.68 | **16.34** |
| dual_chaser_ticks_per_min | 350.3 | 323.6 | **336.9** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.30 | 0 | **0.15** |
| mark_steal_per_defender_min | 0.27 | 0.20 | **0.23** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9 | 7 | **8** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 5.33 | 3.67 | **4.50** |
| headers_shot | 3 | 2 | **2.50** |
| jumps_gk | 16.67 | 16.67 | **16.67** |
| jumps_outfield | 19.33 | 17.67 | **18.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.39 | 19.81 | 31-46 |
| width_m | 16.88 | 16.08 | 35-48 |
| stretch_m | 9.51 | 9.46 | 7-16 |
| nearest_mate_mean_m | 10.59 | 10.47 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.04 | 4.19 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 7 / 6 | 11 / 6 | 9 / 9 |
| aerial.headers_clear | 0 / 1 | 0 / 0 | 2 / 3 |
| aerial.headers_pass | 6 / 3 | 6 / 4 | 4 / 4 |
| aerial.headers_shot | 1 / 2 | 5 / 2 | 3 / 2 |
| aerial.jumps_gk | 16 / 17 | 17 / 19 | 17 / 14 |
| aerial.jumps_outfield | 18 / 12 | 20 / 18 | 20 / 23 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 1.70 / 1.70 | 1.90 / 1.90 | 1.70 / 1.70 |
| collision.any.stuck_mean_ticks | 30.25 / 30.25 | 21.85 / 21.85 | 19.40 / 19.40 |
| collision.any.stuck_pairs | 4 / 4 | 13 / 13 | 5 / 5 |
| collision.any.ticks_gt1cm_per_min | 2.70 / 2.70 | 9.90 / 9.90 | 2.80 / 2.80 |
| collision.any.ticks_per_min | 16.30 / 16.30 | 31 / 31 | 15 / 15 |
| collision.correction_vel_corrected_p50_mps | 0.56 / 0.51 | 0.64 / 0.69 | 1.04 / 1.00 |
| collision.correction_vel_corrected_p99_mps | 13.79 / 11.15 | 12.66 / 12.09 | 12.31 / 13.16 |
| collision.correction_vel_corrected_pct | 0.06 / 0.05 | 0.12 / 0.12 | 0.08 / 0.08 |
| collision.correction_vel_max_mps | 13.79 / 11.15 | 13.06 / 13.38 | 13.69 / 13.93 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.04 / 0.04 | 0.10 / 0.10 | 0.06 / 0.07 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 1.60 / 1.60 | 1.90 / 1.90 | 1.70 / 1.70 |
| collision.opponent.stuck_mean_ticks | 30.25 / 30.25 | 21.85 / 21.85 | 19.40 / 19.40 |
| collision.opponent.stuck_pairs | 4 / 4 | 13 / 13 | 5 / 5 |
| collision.opponent.ticks_gt1cm_per_min | 2.70 / 2.70 | 9.90 / 9.90 | 2.80 / 2.80 |
| collision.opponent.ticks_per_min | 15.70 / 15.70 | 31 / 31 | 15 / 15 |
| collision.teammate.depth_max_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0.60 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 14.67 / 14.67 | 19.43 / 19.43 | 6.33 / 6.33 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 717 / 717 | 915 / 915 | 827 / 827 |
| collisions.depth.max_cm | 1.76 / 1.76 | 1.80 / 1.80 | 1.74 / 1.74 |
| collisions.depth.mean_cm | 0.59 / 0.59 | 0.76 / 0.76 | 0.69 / 0.69 |
| collisions.depth.onset_closing_speed_mean_mps | 3.09 / 3.09 | 1.55 / 1.55 | 1.87 / 1.87 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 3.09 / 3.09 | 1.55 / 1.55 | 1.87 / 1.87 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 36.77 / 37.68 | 35.83 / 39.25 | 36.19 / 37.06 |
| coord.dual_chaser_pct_of_loose | 16.17 / 15.70 | 18.78 / 14.28 | 16.04 / 17.07 |
| coord.dual_chaser_ticks_per_min | 334.1 / 324.3 | 383.4 / 291.6 | 333.4 / 354.8 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0.05 / 0 | 0.07 / 0 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0.40 / 0 | 0.50 / 0 |
| coord.mark_steal_per_defender_min | 0.35 / 0.23 | 0.11 / 0 | 0.36 / 0.35 |
| coord.max_simultaneous_chasers | 5 / 4 | 4 / 5 | 4 / 4 |
| gk.catch_share_pct | 47.37 / 50 | 52.38 / 80.95 | 61.90 / 63.16 |
| gk.catches | 9 / 11 | 11 / 17 | 13 / 12 |
| gk.claims_non_save | 1 / 1 | 2 / 1 | 3 / 3 |
| gk.dive.count | 19 / 18 | 17 / 20 | 19 / 14 |
| gk.dive.down_max_ticks | 31 / 31 | 39 / 41 | 48 / 40 |
| gk.dive.down_mean_ticks | 19.11 / 21.44 | 22.35 / 27.65 | 25.37 / 24 |
| gk.dive.duration_max_ticks | 39 / 39 | 55 / 57 | 73 / 56 |
| gk.dive.duration_mean_ticks | 28.63 / 29 | 30.82 / 36.45 | 33.42 / 32.57 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 5.26 / 0 | 0 / 0 | 5.26 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 232 / 219 | 240 / 216 | 215 / 165 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 257 / 229 | 249 / 220 | 221 / 170 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 59 / 48 | 53 / 21 | 26 / 14 |
| gk.dive.live_ball_down_ticks | 316 / 277 | 302 / 241 | 247 / 184 |
| gk.dive.live_ball_down_ticks_per_10min | 316 / 277 | 302 / 241 | 247 / 184 |
| gk.dive.per_10min | 19 / 18 | 17 / 20 | 19 / 14 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 57.05 / 56.11 | 58.35 / 71.95 | 66.26 / 64.14 |
| gk.excursion_mean_s | 0 / 0 | 0.27 / 1.63 | 1.12 / 1.17 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 1 | 1 / 1 |
| gk.gathers | 10 / 12 | 13 / 18 | 16 / 15 |
| gk.goals_conceded | 4 / 1 | 3 / 0 | 2 / 3 |
| gk.goals_conceded_gk_gt3m_off_line | 3 / 1 | 0 / 0 | 1 / 2 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 2.96 / 3.24 | 2.63 / 0 | 3.02 / 3.11 |
| gk.line_dist_max_m | 4.93 / 5.19 | 5.70 / 8.24 | 8.74 / 8.70 |
| gk.line_dist_mean_m | 3.05 / 3.05 | 3.00 / 3.09 | 3.02 / 3.01 |
| gk.parries | 10 / 11 | 10 / 4 | 8 / 7 |
| gk.parry_central_rest_pct | 10 / 0 | 10 / 0 | 12.50 / 0 |
| gk.pct_outside_6yd | 0 / 0 | 0.04 / 0.27 | 0.19 / 0.19 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 1 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 0 / 0 | 0 / 1 | 1 / 1 |
| gk.rush_per_10min | 0 / 0 | 0 / 1 | 1 / 1 |
| gk.saves | 19 / 22 | 21 / 21 | 21 / 19 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 1 / 0 | 1 / 0 |
| match.goals | 1 / 4 | 0 / 3 | 3 / 2 |
| match.offsides | 0 / 1 | 1 / 2 | 1 / 1 |
| match.passes_completed_pct | 90.26 / 90.80 | 91.30 / 91.38 | 87.25 / 87.98 |
| match.possession_pct | 50.17 / 49.83 | 45.55 / 54.45 | 50.24 / 49.76 |
| match.shots | 27 / 24 | 22 / 28 | 26 / 26 |
| match.shots_on_target | 22 / 20 | 19 / 24 | 21 / 23 |
| move.accel_from_pos_mean_mps2 | 10.89 / 11.20 | 10.91 / 10.89 | 10.99 / 11.33 |
| move.accel_gt10_pct | 50.97 / 52.42 | 50.91 / 50.87 | 51.10 / 52.26 |
| move.accel_mean_mps2 | 10.87 / 11.19 | 10.87 / 10.85 | 10.93 / 11.25 |
| move.class_time_pct.0 | 12.27 / 11.87 | 11.76 / 12.20 | 11.95 / 12.59 |
| move.class_time_pct.1 | 7.52 / 7.65 | 7.99 / 7.17 | 8.00 / 7.15 |
| move.class_time_pct.2 | 65.06 / 66.41 | 66.03 / 65.88 | 64.48 / 65.64 |
| move.class_time_pct.3 | 15.15 / 14.07 | 14.22 / 14.75 | 15.57 / 14.62 |
| move.dspeed_max_mps_per_tick | 3.55 / 3.59 | 3.68 / 3.89 | 4.89 / 4.17 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.41 / 3.40 | 3.43 / 3.42 | 3.40 / 3.43 |
| move.heading_change_pct.0_10 | 99.45 / 99.49 | 99.47 / 99.41 | 99.37 / 99.36 |
| move.heading_change_pct.10_45 | 0.54 / 0.49 | 0.50 / 0.57 | 0.61 / 0.62 |
| move.heading_change_pct.45_90 | 0.02 / 0.02 | 0.03 / 0.02 | 0.03 / 0.03 |
| move.heading_change_pct.gt90 | 0.00 / 0 | 0 / 0 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 16.93 / 16.89 | 16.93 / 16.67 | 17.57 / 17.01 |
| move.lateral_accel_mean_mps2 | 8.18 / 8.28 | 8.19 / 8.26 | 8.13 / 8.37 |
| move.reversals_per_player_min | 0.02 / 0 | 0 / 0 | 0 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 114.8 / 107.0 | 113.2 / 112.7 | 114.2 / 112.4 |
| move.side_flips_by_class.0_share_pct | 38.41 / 35.59 | 36.10 / 38.06 | 36.98 / 37.51 |
| move.side_flips_by_class.1_per_player_min | 44.97 / 46.29 | 46.56 / 42.99 | 45.02 / 45.88 |
| move.side_flips_by_class.1_share_pct | 9.22 / 9.92 | 10.10 / 8.53 | 9.76 / 8.70 |
| move.side_flips_by_class.2_per_player_min | 24.49 / 24.81 | 24.46 / 24.00 | 24.00 / 24.89 |
| move.side_flips_by_class.2_share_pct | 43.43 / 46.13 | 43.81 / 43.77 | 41.92 / 43.29 |
| move.side_flips_by_class.3_per_player_min | 21.67 / 21.20 | 25.90 / 23.61 | 26.88 / 27.11 |
| move.side_flips_by_class.3_share_pct | 8.95 / 8.35 | 9.99 / 9.64 | 11.33 / 10.50 |
| move.side_flips_cause.desired_per_player_min | 15.65 / 13.75 | 15.45 / 15.15 | 14.71 / 15.63 |
| move.side_flips_cause.filter_per_player_min | 17.57 / 18.35 | 17.65 / 17.09 | 18.60 / 17.91 |
| move.side_flips_cause.limiter_per_player_min | 1.68 / 2.10 | 2.14 / 2.18 | 2.10 / 2.14 |
| move.side_flips_cause.sampler_per_player_min | 1.78 / 1.50 | 1.62 / 1.70 | 1.50 / 2.04 |
| move.side_flips_per_player_min | 36.69 / 35.71 | 36.87 / 36.13 | 36.91 / 37.73 |
| move.side_flips_schmitt_per_player_min | 41.75 / 41.43 | 40.97 / 38.15 | 39.57 / 39.63 |
| move.side_flips_speed_ge3_per_player_min | 47.87 / 46.15 | 47.25 / 47.11 | 47.92 / 48.85 |
| move.side_flips_speed_lt3_per_player_min | 11.81 / 10.57 | 13.84 / 11.64 | 12.78 / 12.89 |
| move.speed_oscillation_pct | 4.44 / 4.51 | 4.49 / 4.32 | 4.54 / 4.60 |
| move.turn_rate_mean_deg_per_s | 101.2 / 100.3 | 101.4 / 100.9 | 102.1 / 102.7 |
| shape.attacking.anchor_dist_m.defender | 7.15 / 8.26 | 6.95 / 8.25 | 7.65 / 8.79 |
| shape.attacking.anchor_dist_m.forward | 13.77 / 16.25 | 16.02 / 13.35 | 14.59 / 14.92 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.23 / 1.25 | 1.25 / 1.24 | 1.28 / 1.26 |
| shape.attacking.anchor_dist_m.midfielder | 16.57 / 16.94 | 14.56 / 16.36 | 13.99 / 18.16 |
| shape.attacking.anchor_dist_shape_m.defender | 6.59 / 7.42 | 6.80 / 6.51 | 6.55 / 7.45 |
| shape.attacking.anchor_dist_shape_m.forward | 9.71 / 11.30 | 10.04 / 9.52 | 9.67 / 9.99 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.77 / 12.18 | 9.28 / 11.70 | 8.60 / 13.77 |
| shape.attacking.bbox_area_m2 | 351.5 / 334.3 | 327.1 / 348.7 | 346.1 / 359.6 |
| shape.attacking.bbox_depth_m | 19.92 / 18.21 | 18.86 / 19.91 | 19.74 / 19.68 |
| shape.attacking.bbox_width_m | 16.96 / 17.48 | 16.22 / 16.64 | 16.83 / 17.15 |
| shape.attacking.length_m | 19.92 / 18.21 | 18.86 / 19.91 | 19.74 / 19.68 |
| shape.attacking.nearest_mate_mean_m | 10.79 / 10.38 | 10.28 / 10.66 | 10.74 / 10.69 |
| shape.attacking.nearest_mate_p10_m | 4.08 / 4.08 | 4.00 / 3.89 | 4.17 / 4.03 |
| shape.attacking.pct_of_open_play | 49.48 / 50.52 | 49.01 / 50.99 | 48.99 / 51.01 |
| shape.attacking.stretch_m | 9.72 / 9.33 | 9.20 / 9.63 | 9.58 / 9.60 |
| shape.attacking.width_m | 16.96 / 17.48 | 16.22 / 16.64 | 16.83 / 17.15 |
| shape.defending.anchor_dist_m.defender | 7.37 / 7.16 | 6.66 / 7.07 | 8.31 / 7.11 |
| shape.defending.anchor_dist_m.forward | 14.32 / 14.60 | 14.62 / 13.58 | 15.79 / 14.70 |
| shape.defending.anchor_dist_m.goalkeeper | 1.39 / 1.33 | 1.32 / 1.30 | 1.36 / 1.36 |
| shape.defending.anchor_dist_m.midfielder | 16.90 / 15.09 | 13.50 / 14.80 | 13.28 / 17.44 |
| shape.defending.anchor_dist_shape_m.defender | 8.38 / 8.31 | 7.53 / 7.91 | 8.55 / 7.99 |
| shape.defending.anchor_dist_shape_m.forward | 9.70 / 9.77 | 9.40 / 8.66 | 10.41 / 9.59 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.61 / 10.91 | 9.24 / 10.55 | 8.60 / 13.35 |
| shape.defending.bbox_area_m2 | 324.5 / 303.7 | 320.2 / 355.7 | 299.5 / 345.6 |
| shape.defending.bbox_depth_m | 20.30 / 18.44 | 20.48 / 20.47 | 18.66 / 20.52 |
| shape.defending.bbox_width_m | 15.98 / 16.05 | 15.42 / 16.83 | 15.77 / 16.42 |
| shape.defending.length_m | 20.30 / 18.44 | 20.48 / 20.47 | 18.66 / 20.52 |
| shape.defending.line_x_std_m | 6.43 / 5.76 | 6.54 / 6.10 | 5.96 / 5.75 |
| shape.defending.line_x_variance_m2 | 64.60 / 53.32 | 64.02 / 57.41 | 58.64 / 51.34 |
| shape.defending.nearest_mate_mean_m | 10.45 / 10.24 | 10.38 / 11.05 | 9.95 / 10.79 |
| shape.defending.nearest_mate_p10_m | 4.05 / 4.33 | 3.92 / 4.91 | 3.76 / 4.15 |
| shape.defending.pct_of_open_play | 50.52 / 49.48 | 50.99 / 49.01 | 51.01 / 48.99 |
| shape.defending.pct_outfield_behind_ball | 65.97 / 68.56 | 65.68 / 70.43 | 69.23 / 68.26 |
| shape.defending.stretch_m | 9.63 / 9.06 | 9.54 / 9.75 | 9.07 / 9.70 |
| shape.defending.swarm2_pct | 0.17 / 0.01 | 0.07 / 0 | 0.78 / 0.35 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 15.98 / 16.05 | 15.42 / 16.83 | 15.77 / 16.42 |
| support.carrier_pct_of_open_play | 19.54 / 19.22 | 17.60 / 19.39 | 17.94 / 18.44 |
| support.cluster_pct | 2.79 / 6.32 | 2.23 / 7.71 | 4.67 / 7.02 |
| support.depth_m | 21.28 / 19.09 | 20.02 / 20.90 | 21.40 / 20.92 |
| support.forward_options_mean | 0.29 / 0.31 | 0.31 / 0.30 | 0.38 / 0.30 |
| support.nearest_option_dist_m | 12.47 / 12.06 | 11.76 / 12.32 | 12.51 / 12.29 |
| support.open_options_mean | 1.49 / 1.51 | 1.56 / 1.52 | 1.50 / 1.28 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 74 / 81.40 | 76.64 / 68.75 | 75.51 / 76.56 |
| support.passes_completed_tracked | 150 / 129 | 137 / 128 | 98 / 128 |
| support.release_pass_completed_pct | 76.47 / 85.71 | 81.82 / 84.21 | 78.57 / 76.47 |
| support.releases_per_10min | 17 / 14 | 12 / 19 | 14 / 17 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 5 / 0 | 1 / 1 | 3 / 4 |
| support.ticks_with_le1_option_pct | 47.82 / 45.66 | 45.42 / 47.13 | 46.50 / 56.94 |
| support.width_m | 16.54 / 16.50 | 16.26 / 15.61 | 15.91 / 16.22 |
| trans.count_per_10min | 27 / 24 | 29 / 27 | 31 / 31 |
| trans.counterpress_pct | 29.63 / 33.33 | 24.14 / 37.04 | 41.94 / 38.71 |
| trans.forward_recovery_speed_mps_0_5s | 6.54 / 6.36 | 6.39 / 6.12 | 6.60 / 6.37 |
| trans.forward_sprint_share_0_5s | 67.56 / 61.79 | 62.51 / 57.21 | 65.93 / 60.46 |
| trans.forward_sprint_share_0_5s_7mps | 51.29 / 45.09 | 48.33 / 43.08 | 50.41 / 45.89 |
| trans.forwards_staying_high_mean | 0.82 / 0.83 | 0.70 / 0.64 | 0.85 / 0.57 |
| trans.in_shape_at_turnover_pct | 82.61 / 80 | 73.08 / 80.77 | 86.36 / 75.86 |
| trans.mid_recovery_speed_mps_0_5s | 6.36 / 6.31 | 6.28 / 6.52 | 6.16 / 6.13 |
| trans.mid_sprint_share_0_5s | 61.67 / 62.00 | 61.92 / 65.65 | 57.66 / 56.94 |
| trans.mid_sprint_share_0_5s_7mps | 51.60 / 48.43 | 50.32 / 55.49 | 45.11 / 45.02 |
| trans.outfield_stamina_end_permille | 750.2 / 784.8 | 785.5 / 765.5 | 787.2 / 915.8 |
| trans.pct_outfield_behind_ball_at_3s | 60.87 / 79.41 | 66.67 / 66.30 | 67.50 / 69.57 |
| trans.pct_outfield_behind_ball_at_6s | 63.24 / 60.42 | 63.75 / 77.27 | 61.54 / 67.86 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 14.81 / 16.67 | 10.34 / 3.70 | 29.03 / 6.45 |
| trans.time_to_shape_s | 0.49 / 0.42 | 0.52 / 0.52 | 0.29 / 0.45 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 18.52 / 20.83 | 20.69 / 14.81 | 32.26 / 19.35 |
| trans.time_to_shape_static_s | 0.10 / 0.23 | 0.21 / 0.18 | 0.03 / 0.14 |

GK scenario field: not present in the public state.

## 5v5 normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `17536e7cd018c80d` | 0-0 |
| 2 | `5a2a9ea65d330b85` | 1-2 |
| 3 | `daff0cb2fed34f32` | 2-2 |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.45, shots_total = 55, ticks_simulated = 37725.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 92.90 | 87.08 | **89.99** |
| possession_pct | 48.64 | 51.36 | **50** |
| shots | 30.67 | 24.33 | **27.50** |
| shots_on_target | 24 | 20 | **22** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 56.22 | 62.69 | **59.46** |
| catches | 10.67 | 14.67 | **12.67** |
| claims_non_save | 0.67 | 1.67 | **1.17** |
| dive.count | 17.67 | 21.33 | **19.50** |
| dive.down_max_ticks | 42.33 | 42.33 | **42.33** |
| dive.down_mean_ticks | 22.55 | 24.79 | **23.67** |
| dive.duration_max_ticks | 61.33 | 61.33 | **61.33** |
| dive.duration_mean_ticks | 30.63 | 33.94 | **32.29** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 1.96 | 0 | **0.98** |
| dive.live_ball_down.airborne_ticks_per_10min | 224.3 | 242.0 | **233.1** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 232.6 | 249.3 | **241.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 41.00 | 43.33 | **42.16** |
| dive.live_ball_down_ticks | 273.7 | 292.7 | **283.2** |
| dive.live_ball_down_ticks_per_10min | 273.6 | 292.6 | **283.1** |
| dive.per_10min | 17.67 | 21.33 | **19.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.25 | 66.70 | **63.47** |
| excursion_mean_s | 0.49 | 0.47 | **0.48** |
| excursions_gt1s_per_10min | 0.67 | 0.33 | **0.50** |
| gathers | 11.33 | 16.33 | **13.83** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 2.17 | 1.76 | **1.96** |
| line_dist_max_m | 6.68 | 6.42 | **6.55** |
| line_dist_mean_m | 3.04 | 3.01 | **3.02** |
| parries | 8.33 | 8.67 | **8.50** |
| parry_central_rest_pct | 0 | 7.04 | **3.52** |
| pct_outside_6yd | 0.16 | 0.12 | **0.14** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1.00 | **0.83** |
| saves | 19 | 23.33 | **21.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.91 | 8.40 | **8.16** |
| attacking.anchor_dist_m.forward | 15.14 | 15.76 | **15.45** |
| attacking.anchor_dist_m.goalkeeper | 1.27 | 1.26 | **1.27** |
| attacking.anchor_dist_m.midfielder | 18.11 | 16.56 | **17.34** |
| attacking.anchor_dist_shape_m.defender | 7.06 | 7.18 | **7.12** |
| attacking.anchor_dist_shape_m.forward | 10.58 | 10.34 | **10.46** |
| attacking.anchor_dist_shape_m.midfielder | 13.31 | 11.43 | **12.37** |
| attacking.bbox_area_m2 | 349.5 | 347.1 | **348.3** |
| attacking.bbox_depth_m | 19.38 | 19.45 | **19.42** |
| attacking.bbox_width_m | 17.08 | 16.91 | **16.99** |
| attacking.length_m | 19.38 | 19.45 | **19.42** |
| attacking.nearest_mate_mean_m | 10.52 | 10.44 | **10.48** |
| attacking.nearest_mate_p10_m | 3.95 | 3.73 | **3.84** |
| attacking.pct_of_open_play | 48.33 | 51.67 | **50** |
| attacking.stretch_m | 9.57 | 9.55 | **9.56** |
| attacking.width_m | 17.08 | 16.91 | **16.99** |
| defending.anchor_dist_m.defender | 7.92 | 7.79 | **7.85** |
| defending.anchor_dist_m.forward | 14.65 | 15.15 | **14.90** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.39 | **1.38** |
| defending.anchor_dist_m.midfielder | 16.72 | 15.36 | **16.04** |
| defending.anchor_dist_shape_m.defender | 8.57 | 8.54 | **8.56** |
| defending.anchor_dist_shape_m.forward | 9.88 | 9.87 | **9.87** |
| defending.anchor_dist_shape_m.midfielder | 12.37 | 10.76 | **11.56** |
| defending.bbox_area_m2 | 341.4 | 328.8 | **335.1** |
| defending.bbox_depth_m | 20.56 | 19.46 | **20.01** |
| defending.bbox_width_m | 16.42 | 16.47 | **16.44** |
| defending.length_m | 20.56 | 19.46 | **20.01** |
| defending.line_x_std_m | 6.48 | 6.00 | **6.24** |
| defending.line_x_variance_m2 | 68.52 | 56.36 | **62.44** |
| defending.nearest_mate_mean_m | 10.78 | 10.40 | **10.59** |
| defending.nearest_mate_p10_m | 4.40 | 3.98 | **4.19** |
| defending.pct_of_open_play | 51.67 | 48.33 | **50** |
| defending.pct_outfield_behind_ball | 70.39 | 64.07 | **67.23** |
| defending.stretch_m | 9.76 | 9.51 | **9.64** |
| defending.swarm2_pct | 0.11 | 0.27 | **0.19** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.42 | 16.47 | **16.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.66 | 26.33 | **26.00** |
| counterpress_pct | 32.76 | 33.17 | **32.97** |
| forward_recovery_speed_mps_0_5s | 6.41 | 6.71 | **6.56** |
| forward_sprint_share_0_5s | 62.74 | 66.21 | **64.48** |
| forward_sprint_share_0_5s_7mps | 48.40 | 53.00 | **50.70** |
| forwards_staying_high_mean | 0.58 | 0.76 | **0.67** |
| in_shape_at_turnover_pct | 86.82 | 77.35 | **82.08** |
| mid_recovery_speed_mps_0_5s | 6.19 | 6.32 | **6.26** |
| mid_sprint_share_0_5s | 58.36 | 60.73 | **59.54** |
| mid_sprint_share_0_5s_7mps | 47.54 | 49.01 | **48.27** |
| outfield_stamina_end_permille | 851.2 | 821.8 | **836.5** |
| pct_outfield_behind_ball_at_3s | 74.56 | 64.06 | **69.31** |
| pct_outfield_behind_ball_at_6s | 74.65 | 67.86 | **71.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.79 | 16.90 | **12.85** |
| time_to_shape_s | 0.19 | 0.60 | **0.40** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 10.31 | 26.51 | **18.41** |
| time_to_shape_static_s | 0.21 | 0.22 | **0.21** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.24 | 19.43 | **19.33** |
| cluster_pct | 6.13 | 5.38 | **5.76** |
| depth_m | 20.66 | 20.72 | **20.69** |
| forward_options_mean | 0.23 | 0.32 | **0.28** |
| nearest_option_dist_m | 12.33 | 12.23 | **12.28** |
| open_options_mean | 1.38 | 1.41 | **1.40** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.54 | 66.83 | **68.69** |
| passes_completed_tracked | 106 | 119.7 | **112.8** |
| release_pass_completed_pct | 92.46 | 77.07 | **84.77** |
| releases_per_10min | 10.67 | 12.67 | **11.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.33 | 4.67 | **3.50** |
| ticks_with_le1_option_pct | 51.10 | 50.87 | **50.98** |
| width_m | 16.87 | 16.30 | **16.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.48 | 10.97 | **10.72** |
| accel_gt10_pct | 48.62 | 50.71 | **49.66** |
| accel_mean_mps2 | 10.47 | 10.96 | **10.71** |
| class_time_pct.0 | 11.81 | 12.63 | **12.22** |
| class_time_pct.1 | 7.83 | 7.14 | **7.49** |
| class_time_pct.2 | 65.19 | 65.92 | **65.56** |
| class_time_pct.3 | 15.16 | 14.31 | **14.74** |
| dspeed_max_mps_per_tick | 3.87 | 3.68 | **3.78** |
| heading_change_p95_deg_per_tick_gt3mps | 3.37 | 3.41 | **3.39** |
| heading_change_pct.0_10 | 99.48 | 99.43 | **99.46** |
| heading_change_pct.10_45 | 0.50 | 0.54 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.37 | 16.92 | **16.14** |
| lateral_accel_mean_mps2 | 7.97 | 8.13 | **8.05** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 103.1 | 103.2 | **103.2** |
| side_flips_by_class.0_share_pct | 36.11 | 36.68 | **36.40** |
| side_flips_by_class.1_per_player_min | 45.29 | 43.85 | **44.57** |
| side_flips_by_class.1_share_pct | 10.55 | 8.81 | **9.68** |
| side_flips_by_class.2_per_player_min | 22.56 | 24.30 | **23.43** |
| side_flips_by_class.2_share_pct | 43.93 | 45.12 | **44.52** |
| side_flips_by_class.3_per_player_min | 20.74 | 23.20 | **21.97** |
| side_flips_by_class.3_share_pct | 9.41 | 9.38 | **9.40** |
| side_flips_cause.desired_per_player_min | 13.07 | 14.54 | **13.81** |
| side_flips_cause.filter_per_player_min | 16.74 | 17.16 | **16.95** |
| side_flips_cause.limiter_per_player_min | 2.28 | 2.23 | **2.26** |
| side_flips_cause.sampler_per_player_min | 1.48 | 1.55 | **1.51** |
| side_flips_per_player_min | 33.58 | 35.48 | **34.53** |
| side_flips_schmitt_per_player_min | 38.72 | 39.44 | **39.08** |
| side_flips_speed_ge3_per_player_min | 44.24 | 45.79 | **45.02** |
| side_flips_speed_lt3_per_player_min | 10.51 | 11.79 | **11.15** |
| speed_oscillation_pct | 4.16 | 4.32 | **4.24** |
| turn_rate_mean_deg_per_s | 97.95 | 99.46 | **98.70** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.73 | 2.73 | **2.73** |
| any.stuck_mean_ticks | 24.15 | 24.15 | **24.15** |
| any.stuck_pairs | 10.67 | 10.67 | **10.67** |
| any.ticks_gt1cm_per_min | 10.40 | 10.40 | **10.40** |
| any.ticks_per_min | 33.66 | 33.66 | **33.66** |
| correction_vel_corrected_p50_mps | 0.54 | 0.48 | **0.51** |
| correction_vel_corrected_p99_mps | 4.33 | 6.26 | **5.29** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 10.70 | 9.72 | **10.21** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.09 | 0.09 | **0.09** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.73 | 2.73 | **2.73** |
| opponent.stuck_mean_ticks | 24.15 | 24.15 | **24.15** |
| opponent.stuck_pairs | 10.67 | 10.67 | **10.67** |
| opponent.ticks_gt1cm_per_min | 10.40 | 10.40 | **10.40** |
| opponent.ticks_per_min | 33.66 | 33.66 | **33.66** |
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
| depth.carrier_episode_mean_ticks | 11.87 | 11.87 | **11.87** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1052.5 | 1052.5 | **1052.5** |
| depth.max_cm | 1.79 | 1.79 | **1.79** |
| depth.mean_cm | 0.69 | 0.69 | **0.69** |
| depth.onset_closing_speed_mean_mps | 1.29 | 1.29 | **1.29** |
| depth.onset_closing_speed_shallow_mean_mps | 1.29 | 1.29 | **1.29** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.26 | 39.19 | **37.72** |
| dual_chaser_pct_of_loose | 16.44 | 18.49 | **17.46** |
| dual_chaser_ticks_per_min | 328.3 | 368.9 | **348.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.26 | 0.24 | **0.25** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12 | 9.67 | **10.83** |
| headers_clear | 2 | 0.33 | **1.17** |
| headers_pass | 7 | 6.67 | **6.83** |
| headers_shot | 3 | 2.67 | **2.83** |
| jumps_gk | 16 | 20.67 | **18.33** |
| jumps_outfield | 18.67 | 21.67 | **20.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.42 | 20.01 | 31-46 |
| width_m | 16.99 | 16.44 | 35-48 |
| stretch_m | 9.56 | 9.64 | 7-16 |
| nearest_mate_mean_m | 10.48 | 10.59 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.84 | 4.19 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 8 / 8 | 15 / 12 | 13 / 9 |
| aerial.headers_clear | 2 / 1 | 1 / 0 | 3 / 0 |
| aerial.headers_pass | 4 / 6 | 11 / 8 | 6 / 6 |
| aerial.headers_shot | 2 / 1 | 3 / 4 | 4 / 3 |
| aerial.jumps_gk | 11 / 25 | 22 / 16 | 15 / 21 |
| aerial.jumps_outfield | 15 / 20 | 23 / 25 | 18 / 20 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 2.20 / 2.20 | 3.00 / 3.00 | 3.00 / 3.00 |
| collision.any.stuck_mean_ticks | 24 / 24 | 25.30 / 25.30 | 23.15 / 23.15 |
| collision.any.stuck_pairs | 9 / 9 | 10 / 10 | 13 / 13 |
| collision.any.ticks_gt1cm_per_min | 6.60 / 6.60 | 8.50 / 8.50 | 16.10 / 16.10 |
| collision.any.ticks_per_min | 27.90 / 27.90 | 35.00 / 35.00 | 38.09 / 38.09 |
| collision.correction_vel_corrected_p50_mps | 0.68 / 0.42 | 0.39 / 0.46 | 0.54 / 0.56 |
| collision.correction_vel_corrected_p99_mps | 4.05 / 11.73 | 4.64 / 3.49 | 4.31 / 3.55 |
| collision.correction_vel_corrected_pct | 0.08 / 0.07 | 0.12 / 0.13 | 0.15 / 0.15 |
| collision.correction_vel_max_mps | 4.61 / 11.78 | 13.76 / 4.55 | 13.72 / 12.82 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 / 0.05 | 0.08 / 0.10 | 0.13 / 0.13 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 2.20 / 2.20 | 3.00 / 3.00 | 3.00 / 3.00 |
| collision.opponent.stuck_mean_ticks | 24 / 24 | 25.30 / 25.30 | 23.15 / 23.15 |
| collision.opponent.stuck_pairs | 9 / 9 | 10 / 10 | 13 / 13 |
| collision.opponent.ticks_gt1cm_per_min | 6.60 / 6.60 | 8.50 / 8.50 | 16.10 / 16.10 |
| collision.opponent.ticks_per_min | 27.90 / 27.90 | 35.00 / 35.00 | 38.09 / 38.09 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 13 / 13 | 7.60 / 7.60 | 15 / 15 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 773 / 773 | 1015.0 / 1015.0 | 1369.7 / 1369.7 |
| collisions.depth.max_cm | 1.77 / 1.77 | 1.79 / 1.79 | 1.80 / 1.80 |
| collisions.depth.mean_cm | 0.65 / 0.65 | 0.61 / 0.61 | 0.82 / 0.82 |
| collisions.depth.onset_closing_speed_mean_mps | 1.17 / 1.17 | 1.28 / 1.28 | 1.43 / 1.43 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.17 / 1.17 | 1.28 / 1.28 | 1.43 / 1.43 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 34.42 / 39.89 | 37.10 / 38.37 | 37.25 / 39.32 |
| coord.dual_chaser_pct_of_loose | 15.58 / 16.81 | 17.90 / 19.30 | 15.84 / 19.36 |
| coord.dual_chaser_ticks_per_min | 316.5 / 341.4 | 358.1 / 386.1 | 310.3 / 379.2 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.33 / 0.48 | 0.22 / 0.23 | 0.22 / 0 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 4 | 4 / 5 |
| gk.catch_share_pct | 53.33 / 62.96 | 52.17 / 61.11 | 63.16 / 64 |
| gk.catches | 8 / 17 | 12 / 11 | 12 / 16 |
| gk.claims_non_save | 0 / 3 | 1 / 2 | 1 / 0 |
| gk.dive.count | 12 / 24 | 24 / 18 | 17 / 22 |
| gk.dive.down_max_ticks | 38 / 41 | 48 / 47 | 41 / 39 |
| gk.dive.down_mean_ticks | 22.17 / 25.71 | 22.79 / 24.17 | 22.71 / 24.50 |
| gk.dive.duration_max_ticks | 54 / 57 | 73 / 72 | 57 / 55 |
| gk.dive.duration_mean_ticks | 30.17 / 35.17 | 31.50 / 32.67 | 30.24 / 34 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 0 | 0 / 0 | 5.88 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 154 / 279 | 308.0 / 198.0 | 210.9 / 248.9 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 161 / 287 | 318.0 / 204.0 | 218.9 / 256.9 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 29 / 31 | 67.00 / 40.00 | 26.99 / 58.99 |
| gk.dive.live_ball_down_ticks | 190 / 318 | 385 / 244 | 246 / 316 |
| gk.dive.live_ball_down_ticks_per_10min | 190 / 318 | 385.0 / 244.0 | 245.9 / 315.9 |
| gk.dive.per_10min | 12 / 24 | 24.00 / 18.00 | 17.00 / 21.99 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 58.33 / 69.58 | 61.58 / 65.33 | 60.82 / 65.18 |
| gk.excursion_mean_s | 0 / 0.38 | 0 / 0.22 | 1.48 / 0.80 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 0 | 2.00 / 1.00 |
| gk.gathers | 8 / 20 | 13 / 13 | 13 / 16 |
| gk.goals_conceded | 0 / 0 | 2 / 1 | 2 / 2 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 0 | 2 / 0 | 2 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 0 / 0 | 3.28 / 2.27 | 3.22 / 3.01 |
| gk.line_dist_max_m | 4.61 / 5.79 | 5.08 / 5.22 | 10.35 / 8.24 |
| gk.line_dist_mean_m | 3.04 / 3.00 | 3.00 / 3.00 | 3.07 / 3.04 |
| gk.parries | 7 / 10 | 11 / 7 | 7 / 9 |
| gk.parry_central_rest_pct | 0 / 10 | 0 / 0 | 0 / 11.11 |
| gk.pct_outside_6yd | 0 / 0.06 | 0 / 0.04 | 0.49 / 0.27 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 0 / 1 | 0 / 0 | 2 / 2 |
| gk.rush_per_10min | 0 / 1 | 0 / 0 | 2.00 / 2.00 |
| gk.saves | 15 / 27 | 23 / 18 | 19 / 25 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 0 / 0 | 1 / 2 | 2 / 2 |
| match.offsides | 0 / 0 | 1 / 2 | 0 / 0 |
| match.passes_completed_pct | 94.33 / 88.51 | 90.30 / 83.54 | 94.08 / 89.19 |
| match.possession_pct | 47.95 / 52.05 | 48.58 / 51.42 | 49.40 / 50.60 |
| match.shots | 32 / 20 | 29 / 30 | 31 / 23 |
| match.shots_on_target | 26 / 15 | 20 / 25 | 26 / 20 |
| move.accel_from_pos_mean_mps2 | 10.50 / 10.94 | 10.51 / 10.93 | 10.43 / 11.04 |
| move.accel_gt10_pct | 48.87 / 50.25 | 48.51 / 50.18 | 48.47 / 51.70 |
| move.accel_mean_mps2 | 10.50 / 10.93 | 10.49 / 10.93 | 10.41 / 11.03 |
| move.class_time_pct.0 | 11.52 / 12.72 | 12.03 / 12.89 | 11.88 / 12.27 |
| move.class_time_pct.1 | 8.36 / 7.17 | 7.63 / 6.85 | 7.51 / 7.41 |
| move.class_time_pct.2 | 65.23 / 65.42 | 64.94 / 66.13 | 65.41 / 66.19 |
| move.class_time_pct.3 | 14.89 / 14.69 | 15.40 / 14.13 | 15.20 / 14.13 |
| move.dspeed_max_mps_per_tick | 3.62 / 3.61 | 4.11 / 3.78 | 3.89 / 3.64 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.36 / 3.39 | 3.37 / 3.40 | 3.39 / 3.43 |
| move.heading_change_pct.0_10 | 99.52 / 99.43 | 99.47 / 99.44 | 99.46 / 99.41 |
| move.heading_change_pct.10_45 | 0.47 / 0.54 | 0.51 / 0.53 | 0.51 / 0.56 |
| move.heading_change_pct.45_90 | 0.02 / 0.03 | 0.02 / 0.03 | 0.02 / 0.03 |
| move.heading_change_pct.gt90 | 0.00 / 0 | 0.00 / 0.00 | 0 / 0 |
| move.heading_sign_flips_per_player_min | 14.11 / 17.23 | 15.47 / 16.33 | 16.53 / 17.19 |
| move.lateral_accel_mean_mps2 | 7.99 / 8.08 | 7.90 / 7.95 | 8.01 / 8.36 |
| move.reversals_per_player_min | 0.02 / 0 | 0.04 / 0.02 | 0 / 0 |
| move.side_flips_by_class.0_per_player_min | 85.97 / 101.9 | 101.2 / 96.11 | 122.1 / 111.7 |
| move.side_flips_by_class.0_share_pct | 31.71 / 36.36 | 37.01 / 35.86 | 39.62 / 37.82 |
| move.side_flips_by_class.1_per_player_min | 40.72 / 48.04 | 45.63 / 46.76 | 49.53 / 36.73 |
| move.side_flips_by_class.1_share_pct | 10.89 / 9.65 | 10.59 / 9.27 | 10.16 / 7.51 |
| move.side_flips_by_class.2_per_player_min | 22.28 / 24.11 | 22.07 / 23.12 | 23.34 / 25.66 |
| move.side_flips_by_class.2_share_pct | 46.51 / 44.22 | 43.58 / 44.26 | 41.69 / 46.88 |
| move.side_flips_by_class.3_per_player_min | 22.85 / 23.71 | 18.85 / 25.93 | 20.54 / 19.97 |
| move.side_flips_by_class.3_share_pct | 10.89 / 9.76 | 8.83 / 10.60 | 8.52 / 7.79 |
| move.side_flips_cause.desired_per_player_min | 11.09 / 14.87 | 12.65 / 13.75 | 15.49 / 14.99 |
| move.side_flips_cause.filter_per_player_min | 16.57 / 16.97 | 16.05 / 16.81 | 17.61 / 17.71 |
| move.side_flips_cause.limiter_per_player_min | 1.84 / 2.32 | 2.80 / 2.22 | 2.20 / 2.16 |
| move.side_flips_cause.sampler_per_player_min | 1.74 / 1.50 | 1.38 / 1.76 | 1.32 / 1.38 |
| move.side_flips_per_player_min | 31.24 / 35.67 | 32.89 / 34.55 | 36.61 / 36.23 |
| move.side_flips_schmitt_per_player_min | 40.05 / 39.61 | 37.43 / 37.95 | 38.70 / 40.78 |
| move.side_flips_speed_ge3_per_player_min | 41.06 / 45.89 | 42.75 / 44.47 | 48.92 / 47.00 |
| move.side_flips_speed_lt3_per_player_min | 10.00 / 11.71 | 11.67 / 12.18 | 9.85 / 11.48 |
| move.speed_oscillation_pct | 4.13 / 4.32 | 4.16 / 4.28 | 4.20 / 4.35 |
| move.turn_rate_mean_deg_per_s | 97.56 / 98.02 | 97.26 / 97.93 | 99.03 / 102.4 |
| shape.attacking.anchor_dist_m.defender | 9.30 / 8.44 | 6.80 / 9.30 | 7.62 / 7.46 |
| shape.attacking.anchor_dist_m.forward | 15.34 / 15.32 | 15.39 / 15.65 | 14.68 / 16.30 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 / 1.28 | 1.32 / 1.27 | 1.24 / 1.23 |
| shape.attacking.anchor_dist_m.midfielder | 17.76 / 17.73 | 19.04 / 14.19 | 17.54 / 17.78 |
| shape.attacking.anchor_dist_shape_m.defender | 8.03 / 7.13 | 6.54 / 7.80 | 6.62 / 6.61 |
| shape.attacking.anchor_dist_shape_m.forward | 11.11 / 10.29 | 10.22 / 10.42 | 10.43 / 10.30 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.83 / 13.17 | 14.40 / 8.36 | 12.70 / 12.75 |
| shape.attacking.bbox_area_m2 | 315.5 / 352.3 | 383.4 / 362.8 | 349.8 / 326.2 |
| shape.attacking.bbox_depth_m | 18.07 / 19.29 | 20.18 / 19.91 | 19.89 / 19.16 |
| shape.attacking.bbox_width_m | 16.02 / 17.17 | 18.09 / 17.21 | 17.13 / 16.33 |
| shape.attacking.length_m | 18.07 / 19.29 | 20.18 / 19.91 | 19.89 / 19.16 |
| shape.attacking.nearest_mate_mean_m | 9.94 / 10.62 | 10.95 / 10.55 | 10.67 / 10.16 |
| shape.attacking.nearest_mate_p10_m | 3.69 / 3.80 | 4.11 / 3.83 | 4.06 / 3.55 |
| shape.attacking.pct_of_open_play | 46.30 / 53.70 | 49.65 / 50.35 | 49.03 / 50.97 |
| shape.attacking.stretch_m | 8.93 / 9.57 | 10.04 / 9.74 | 9.73 / 9.35 |
| shape.attacking.width_m | 16.02 / 17.17 | 18.09 / 17.21 | 17.13 / 16.33 |
| shape.defending.anchor_dist_m.defender | 8.22 / 8.18 | 8.06 / 7.78 | 7.48 / 7.40 |
| shape.defending.anchor_dist_m.forward | 13.80 / 15.15 | 16.21 / 15.16 | 13.94 / 15.13 |
| shape.defending.anchor_dist_m.goalkeeper | 1.36 / 1.44 | 1.42 / 1.37 | 1.34 / 1.35 |
| shape.defending.anchor_dist_m.midfielder | 16.36 / 17.14 | 17.51 / 12.46 | 16.30 / 16.47 |
| shape.defending.anchor_dist_shape_m.defender | 8.73 / 8.96 | 9.05 / 8.31 | 7.94 / 8.37 |
| shape.defending.anchor_dist_shape_m.forward | 9.80 / 10.88 | 10.39 / 8.78 | 9.45 / 9.94 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.23 / 13.15 | 12.92 / 6.68 | 11.94 / 12.45 |
| shape.defending.bbox_area_m2 | 343.6 / 328.5 | 334.7 / 363.1 | 345.8 / 294.7 |
| shape.defending.bbox_depth_m | 21.13 / 19.37 | 19.82 / 20.38 | 20.74 / 18.63 |
| shape.defending.bbox_width_m | 16.11 / 16.43 | 16.73 / 17.40 | 16.41 / 15.60 |
| shape.defending.length_m | 21.13 / 19.37 | 19.82 / 20.38 | 20.74 / 18.63 |
| shape.defending.line_x_std_m | 6.30 / 6.09 | 6.20 / 5.78 | 6.95 / 6.12 |
| shape.defending.line_x_variance_m2 | 65.18 / 59.27 | 64.77 / 49.51 | 75.60 / 60.31 |
| shape.defending.nearest_mate_mean_m | 10.83 / 10.29 | 10.63 / 10.96 | 10.90 / 9.95 |
| shape.defending.nearest_mate_p10_m | 4.38 / 3.62 | 4.07 / 4.39 | 4.74 / 3.94 |
| shape.defending.pct_of_open_play | 53.70 / 46.30 | 50.35 / 49.65 | 50.97 / 49.03 |
| shape.defending.pct_outfield_behind_ball | 72.57 / 62.24 | 67.06 / 64.64 | 71.53 / 65.33 |
| shape.defending.stretch_m | 9.84 / 9.47 | 9.67 / 10.04 | 9.77 / 9.03 |
| shape.defending.swarm2_pct | 0.13 / 0.28 | 0.05 / 0.51 | 0.16 / 0.01 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 16.11 / 16.43 | 16.73 / 17.40 | 16.41 / 15.60 |
| support.carrier_pct_of_open_play | 19.50 / 18.54 | 18.28 / 20.00 | 19.93 / 19.76 |
| support.cluster_pct | 8.02 / 5.69 | 4.07 / 5.06 | 6.31 / 5.40 |
| support.depth_m | 19.24 / 21.02 | 21.89 / 20.65 | 20.84 / 20.50 |
| support.forward_options_mean | 0.16 / 0.37 | 0.25 / 0.30 | 0.29 / 0.29 |
| support.nearest_option_dist_m | 12.05 / 12.02 | 12.40 / 12.42 | 12.54 / 12.24 |
| support.open_options_mean | 1.36 / 1.46 | 1.39 / 1.36 | 1.40 / 1.42 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 73.87 / 70.83 | 66.32 / 64.71 | 71.43 / 64.96 |
| support.passes_completed_tracked | 111 / 120 | 95 / 102 | 112 / 137 |
| support.release_pass_completed_pct | 91.67 / 93.33 | 85.71 / 54.55 | 100 / 83.33 |
| support.releases_per_10min | 12 / 15 | 8.00 / 11.00 | 12.00 / 12.00 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 1 / 4 | 3.00 / 2.00 | 3.00 / 8.00 |
| support.ticks_with_le1_option_pct | 53.26 / 48.44 | 49.78 / 52.54 | 50.26 / 51.62 |
| support.width_m | 16.42 / 16.55 | 18.16 / 16.61 | 16.03 / 15.73 |
| trans.count_per_10min | 28 / 21 | 22.00 / 28.00 | 26.99 / 29.99 |
| trans.counterpress_pct | 28.57 / 23.81 | 36.36 / 35.71 | 33.33 / 40 |
| trans.forward_recovery_speed_mps_0_5s | 6.65 / 6.81 | 6.22 / 6.75 | 6.34 / 6.56 |
| trans.forward_sprint_share_0_5s | 66.10 / 66.98 | 60.87 / 67.05 | 61.24 / 64.61 |
| trans.forward_sprint_share_0_5s_7mps | 51.50 / 54.24 | 46.28 / 53.63 | 47.41 / 51.14 |
| trans.forwards_staying_high_mean | 0.33 / 0.71 | 0.67 / 0.86 | 0.75 / 0.71 |
| trans.in_shape_at_turnover_pct | 92 / 84.21 | 80.95 / 69.57 | 87.50 / 78.26 |
| trans.mid_recovery_speed_mps_0_5s | 6.13 / 6.31 | 6.20 / 6.30 | 6.25 / 6.35 |
| trans.mid_sprint_share_0_5s | 57.74 / 61.33 | 58.00 / 59.77 | 59.33 / 61.09 |
| trans.mid_sprint_share_0_5s_7mps | 47.29 / 49.67 | 47.05 / 47.37 | 48.26 / 49.99 |
| trans.outfield_stamina_end_permille | 867.2 / 831.5 | 823.2 / 885.2 | 863.2 / 748.5 |
| trans.pct_outfield_behind_ball_at_3s | 76.04 / 68.42 | 73.68 / 63.75 | 73.96 / 60 |
| trans.pct_outfield_behind_ball_at_6s | 83.33 / 71.43 | 68.75 / 64.29 | 71.88 / 67.86 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 10.71 / 9.52 | 4.55 / 17.86 | 11.11 / 23.33 |
| trans.time_to_shape_s | 0.01 / 0.30 | 0.27 / 0.97 | 0.30 / 0.54 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 10.71 / 14.29 | 9.09 / 28.57 | 11.11 / 36.67 |
| trans.time_to_shape_static_s | 0.10 / 0.11 | 0.35 / 0.37 | 0.17 / 0.17 |

GK scenario field: not present in the public state.

## 11v11 normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c5ac8c5283600d1` | 1-0 |
| 2 | `3e6dbf89a2cb18f9` | 0-1 |
| 3 | `a50d77469a9f5b27` | 0-0 |

Match meta (mean over seeds): goals_total = 0.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.53, shots_total = 19.33, ticks_simulated = 36915.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0.33 | **0.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 81.29 | 82.96 | **82.13** |
| possession_pct | 51.57 | 48.43 | **50** |
| shots | 10.33 | 9 | **9.67** |
| shots_on_target | 6.33 | 7 | **6.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.97 | 60 | **56.98** |
| catches | 3.67 | 4 | **3.83** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 4.67 | 6 | **5.33** |
| dive.down_max_ticks | 43 | 39.67 | **41.33** |
| dive.down_mean_ticks | 27.88 | 28.67 | **28.27** |
| dive.duration_max_ticks | 62.67 | 56 | **59.33** |
| dive.duration_mean_ticks | 40.76 | 38.57 | **39.67** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 74.66 | 67.66 | **71.16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 76.99 | 69.32 | **73.16** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.33 | 12.00 | **12.16** |
| dive.live_ball_down_ticks | 89.33 | 81.33 | **85.33** |
| dive.live_ball_down_ticks_per_10min | 89.32 | 81.32 | **85.32** |
| dive.per_10min | 4.67 | 6.00 | **5.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 75.90 | 74.32 | **75.11** |
| excursion_mean_s | 1.42 | 1.23 | **1.32** |
| excursions_gt1s_per_10min | 3.33 | 1.00 | **2.17** |
| gathers | 4.33 | 4 | **4.17** |
| goals_conceded | 0.33 | 0.33 | **0.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 1.08 | 1.07 | **1.07** |
| line_dist_max_m | 8.52 | 7.02 | **7.77** |
| line_dist_mean_m | 4.51 | 4.55 | **4.53** |
| parries | 3 | 2 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.99 | 0.45 | **0.72** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 2 | **3** |
| rush_per_10min | 4.00 | 2.00 | **3.00** |
| saves | 6.67 | 6 | **6.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.86 | 20.76 | **20.81** |
| attacking.anchor_dist_m.forward | 25.62 | 24.40 | **25.01** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 19.36 | 18.17 | **18.76** |
| attacking.anchor_dist_shape_m.defender | 17.49 | 17.11 | **17.30** |
| attacking.anchor_dist_shape_m.forward | 20.69 | 19.52 | **20.11** |
| attacking.anchor_dist_shape_m.midfielder | 13.53 | 11.95 | **12.74** |
| attacking.bbox_area_m2 | 1930.6 | 1901.4 | **1916.0** |
| attacking.bbox_depth_m | 42.12 | 40.85 | **41.48** |
| attacking.bbox_width_m | 44.96 | 45.31 | **45.14** |
| attacking.length_m | 42.12 | 40.85 | **41.48** |
| attacking.nearest_mate_mean_m | 11.95 | 11.78 | **11.86** |
| attacking.nearest_mate_p10_m | 5.66 | 5.35 | **5.50** |
| attacking.pct_of_open_play | 50.82 | 49.18 | **50** |
| attacking.stretch_m | 19.35 | 19.05 | **19.20** |
| attacking.width_m | 44.96 | 45.31 | **45.14** |
| defending.anchor_dist_m.defender | 20.06 | 20.78 | **20.42** |
| defending.anchor_dist_m.forward | 27.57 | 25.64 | **26.60** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.51 | **2.52** |
| defending.anchor_dist_m.midfielder | 18.93 | 17.97 | **18.45** |
| defending.anchor_dist_shape_m.defender | 18.09 | 17.80 | **17.95** |
| defending.anchor_dist_shape_m.forward | 21.77 | 20.06 | **20.91** |
| defending.anchor_dist_shape_m.midfielder | 12.96 | 11.88 | **12.42** |
| defending.bbox_area_m2 | 1516.5 | 1473.3 | **1494.9** |
| defending.bbox_depth_m | 38.58 | 37.07 | **37.82** |
| defending.bbox_width_m | 37.83 | 37.91 | **37.87** |
| defending.length_m | 38.58 | 37.07 | **37.82** |
| defending.line_x_std_m | 5.92 | 5.60 | **5.76** |
| defending.line_x_variance_m2 | 62.27 | 56.14 | **59.21** |
| defending.nearest_mate_mean_m | 10.51 | 10.14 | **10.33** |
| defending.nearest_mate_p10_m | 5.53 | 4.90 | **5.21** |
| defending.pct_of_open_play | 49.18 | 50.82 | **50** |
| defending.pct_outfield_behind_ball | 72.84 | 71.61 | **72.22** |
| defending.stretch_m | 16.94 | 16.52 | **16.73** |
| defending.swarm2_pct | 0 | 0.84 | **0.42** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.83 | 37.91 | **37.87** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.00 | 19.67 | **21.33** |
| counterpress_pct | 47.04 | 42.98 | **45.01** |
| forward_recovery_speed_mps_0_5s | 7.21 | 7.31 | **7.26** |
| forward_sprint_share_0_5s | 71.39 | 72.96 | **72.17** |
| forward_sprint_share_0_5s_7mps | 60.99 | 62.40 | **61.69** |
| forwards_staying_high_mean | 1.06 | 1.53 | **1.30** |
| in_shape_at_turnover_pct | 71.50 | 62.39 | **66.94** |
| mid_recovery_speed_mps_0_5s | 6.60 | 6.57 | **6.58** |
| mid_sprint_share_0_5s | 62.70 | 61.66 | **62.18** |
| mid_sprint_share_0_5s_7mps | 51.54 | 49.68 | **50.61** |
| outfield_stamina_end_permille | 890.5 | 888.2 | **889.4** |
| pct_outfield_behind_ball_at_3s | 74.02 | 71.41 | **72.72** |
| pct_outfield_behind_ball_at_6s | 86.99 | 77.61 | **82.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.49 | 17.88 | **15.19** |
| time_to_shape_s | 0.80 | 1.05 | **0.92** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.49 | 21.60 | **22.54** |
| time_to_shape_static_s | 0.38 | 0.55 | **0.46** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.12 | 14.83 | **15.48** |
| cluster_pct | 6.63 | 9.46 | **8.05** |
| depth_m | 40.34 | 39.00 | **39.67** |
| forward_options_mean | 0.63 | 0.70 | **0.67** |
| nearest_option_dist_m | 12.49 | 12.53 | **12.51** |
| open_options_mean | 3.32 | 3.61 | **3.46** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 78.12 | 72.19 | **75.16** |
| passes_completed_tracked | 108.3 | 109 | **108.7** |
| release_pass_completed_pct | 69.05 | 58.89 | **63.97** |
| releases_per_10min | 5.33 | 4.67 | **5.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0.67 | **1.00** |
| ticks_with_le1_option_pct | 23.20 | 20.64 | **21.92** |
| width_m | 43.79 | 44.15 | **43.97** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.62 | 9.54 | **9.58** |
| accel_gt10_pct | 46.24 | 45.69 | **45.96** |
| accel_mean_mps2 | 9.61 | 9.54 | **9.58** |
| class_time_pct.0 | 6.10 | 5.94 | **6.02** |
| class_time_pct.1 | 2.81 | 3.00 | **2.91** |
| class_time_pct.2 | 71.49 | 72.93 | **72.21** |
| class_time_pct.3 | 19.60 | 18.13 | **18.86** |
| dspeed_max_mps_per_tick | 4.16 | 3.81 | **3.98** |
| heading_change_p95_deg_per_tick_gt3mps | 3.09 | 3.09 | **3.09** |
| heading_change_pct.0_10 | 99.75 | 99.75 | **99.75** |
| heading_change_pct.10_45 | 0.24 | 0.24 | **0.24** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.79 | 9.25 | **9.52** |
| lateral_accel_mean_mps2 | 7.12 | 7.09 | **7.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.91 | 99.72 | **99.81** |
| side_flips_by_class.0_share_pct | 26.99 | 26.83 | **26.91** |
| side_flips_by_class.1_per_player_min | 45.69 | 51.46 | **48.58** |
| side_flips_by_class.1_share_pct | 5.66 | 7.01 | **6.34** |
| side_flips_by_class.2_per_player_min | 16.07 | 15.72 | **15.90** |
| side_flips_by_class.2_share_pct | 50.87 | 51.95 | **51.41** |
| side_flips_by_class.3_per_player_min | 19.03 | 17.32 | **18.17** |
| side_flips_by_class.3_share_pct | 16.48 | 14.21 | **15.35** |
| side_flips_cause.desired_per_player_min | 6.72 | 6.65 | **6.68** |
| side_flips_cause.filter_per_player_min | 13.87 | 13.38 | **13.62** |
| side_flips_cause.limiter_per_player_min | 1.13 | 1.12 | **1.12** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.93 | **0.90** |
| side_flips_per_player_min | 22.58 | 22.07 | **22.33** |
| side_flips_schmitt_per_player_min | 35.23 | 34.65 | **34.94** |
| side_flips_speed_ge3_per_player_min | 25.67 | 24.80 | **25.23** |
| side_flips_speed_lt3_per_player_min | 10.27 | 11.04 | **10.66** |
| speed_oscillation_pct | 3.13 | 3.18 | **3.15** |
| turn_rate_mean_deg_per_s | 81.51 | 80.60 | **81.06** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.63 | 2.63 | **2.63** |
| any.stuck_mean_ticks | 23.83 | 23.83 | **23.83** |
| any.stuck_pairs | 11 | 11 | **11** |
| any.ticks_gt1cm_per_min | 10.53 | 10.53 | **10.53** |
| any.ticks_per_min | 34.36 | 34.36 | **34.36** |
| correction_vel_corrected_p50_mps | 0.91 | 0.88 | **0.89** |
| correction_vel_corrected_p99_mps | 7.86 | 8.03 | **7.95** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.69 | 8.64 | **9.66** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.63 | 2.63 | **2.63** |
| opponent.stuck_mean_ticks | 23.83 | 23.83 | **23.83** |
| opponent.stuck_pairs | 11 | 11 | **11** |
| opponent.ticks_gt1cm_per_min | 10.53 | 10.53 | **10.53** |
| opponent.ticks_per_min | 34.36 | 34.36 | **34.36** |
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
| depth.carrier_episode_mean_ticks | 9.23 | 9.23 | **9.23** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 994.6 | 994.6 | **994.6** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 1.72 | 1.72 | **1.72** |
| depth.onset_closing_speed_shallow_mean_mps | 1.72 | 1.72 | **1.72** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.42 | 44.15 | **43.78** |
| dual_chaser_pct_of_loose | 13.40 | 13.96 | **13.68** |
| dual_chaser_ticks_per_min | 324.8 | 338.0 | **331.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.79 | **0.40** |
| engagers3_ticks_per_min | 0 | 4.87 | **2.43** |
| mark_steal_per_defender_min | 0.21 | 0.10 | **0.15** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17 | 17 | **17** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 14.67 | 15.33 | **15** |
| headers_shot | 1.67 | 1.67 | **1.67** |
| jumps_gk | 4.67 | 6 | **5.33** |
| jumps_outfield | 31.33 | 37 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.48 | 37.82 | 31-46 |
| width_m | 45.14 | 37.87 | 35-48 |
| stretch_m | 19.20 (outside) | 16.73 (outside) | 7-16 |
| nearest_mate_mean_m | 11.86 | 10.33 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.50 | 5.21 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 19 / 16 | 18 / 19 | 14 / 16 |
| aerial.headers_clear | 1 / 0 | 0 / 0 | 1 / 0 |
| aerial.headers_pass | 17 / 15 | 14 / 16 | 13 / 15 |
| aerial.headers_shot | 1 / 1 | 4 / 3 | 0 / 1 |
| aerial.jumps_gk | 3 / 5 | 8 / 10 | 3 / 3 |
| aerial.jumps_outfield | 32 / 40 | 34 / 36 | 28 / 35 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 3.90 / 3.90 | 1.90 / 1.90 | 2.10 / 2.10 |
| collision.any.stuck_mean_ticks | 24.35 / 24.35 | 26.56 / 26.56 | 20.57 / 20.57 |
| collision.any.stuck_pairs | 17 / 17 | 9 / 9 | 7 / 7 |
| collision.any.ticks_gt1cm_per_min | 18.60 / 18.60 | 9.10 / 9.10 | 3.90 / 3.90 |
| collision.any.ticks_per_min | 51.90 / 51.90 | 28.89 / 28.89 | 22.30 / 22.30 |
| collision.correction_vel_corrected_p50_mps | 1.05 / 1.05 | 0.93 / 0.95 | 0.73 / 0.63 |
| collision.correction_vel_corrected_p99_mps | 5.48 / 4.98 | 5.11 / 5.57 | 13.01 / 13.53 |
| collision.correction_vel_corrected_pct | 0.07 / 0.07 | 0.04 / 0.04 | 0.04 / 0.04 |
| collision.correction_vel_max_mps | 13.43 / 5.65 | 5.57 / 6.16 | 13.07 / 14.10 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 / 0.06 | 0.03 / 0.03 | 0.03 / 0.03 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 3.90 / 3.90 | 1.90 / 1.90 | 2.10 / 2.10 |
| collision.opponent.stuck_mean_ticks | 24.35 / 24.35 | 26.56 / 26.56 | 20.57 / 20.57 |
| collision.opponent.stuck_pairs | 17 / 17 | 9 / 9 | 7 / 7 |
| collision.opponent.ticks_gt1cm_per_min | 18.60 / 18.60 | 9.10 / 9.10 | 3.90 / 3.90 |
| collision.opponent.ticks_per_min | 51.90 / 51.90 | 28.89 / 28.89 | 22.30 / 22.30 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 6 / 6 | 12.20 / 12.20 | 9.50 / 9.50 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 1526 / 1526 | 777.8 / 777.8 | 680 / 680 |
| collisions.depth.max_cm | 1.80 / 1.80 | 1.72 / 1.72 | 1.80 / 1.80 |
| collisions.depth.mean_cm | 0.76 / 0.76 | 0.74 / 0.74 | 0.53 / 0.53 |
| collisions.depth.onset_closing_speed_mean_mps | 1.39 / 1.39 | 1.28 / 1.28 | 2.48 / 2.48 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.39 / 1.39 | 1.28 / 1.28 | 2.48 / 2.48 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 42.57 / 44.45 | 43.04 / 43.46 | 44.66 / 44.53 |
| coord.dual_chaser_pct_of_loose | 15.38 / 15.15 | 10.69 / 13.52 | 14.14 / 13.20 |
| coord.dual_chaser_ticks_per_min | 372.6 / 367.2 | 256.3 / 324.3 | 345.6 / 322.5 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 2.00 | 0 / 0 | 0 / 0.38 |
| coord.engagers3_ticks_per_min | 0 / 12.40 | 0 / 0 | 0 / 2.20 |
| coord.mark_steal_per_defender_min | 0.26 / 0.06 | 0.06 / 0.17 | 0.31 / 0.06 |
| coord.max_simultaneous_chasers | 4 / 4 | 3 / 4 | 4 / 4 |
| gk.catch_share_pct | 33.33 / 75 | 57.14 / 80 | 71.43 / 25 |
| gk.catches | 2 / 3 | 4 / 8 | 5 / 1 |
| gk.claims_non_save | 0 / 0 | 2 / 0 | 0 / 0 |
| gk.dive.count | 3 / 5 | 8 / 10 | 3 / 3 |
| gk.dive.down_max_ticks | 61 / 41 | 41 / 47 | 27 / 31 |
| gk.dive.down_mean_ticks | 34 / 30.40 | 29.62 / 30.60 | 20 / 25 |
| gk.dive.duration_max_ticks | 96 / 57 | 57 / 72 | 35 / 39 |
| gk.dive.duration_mean_ticks | 53.67 / 40 | 40.62 / 42.70 | 28 / 33 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 1 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 70 / 60 | 108.0 / 113.0 | 46 / 30 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 72 / 61 | 111.0 / 116.0 | 48 / 31 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 8 / 7 | 18.99 / 23.99 | 10 / 5 |
| gk.dive.live_ball_down_ticks | 80 / 68 | 130 / 140 | 58 / 36 |
| gk.dive.live_ball_down_ticks_per_10min | 80 / 68 | 130.0 / 140.0 | 58 / 36 |
| gk.dive.per_10min | 3 / 5 | 8.00 / 10.00 | 3 / 3 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 97 / 76.40 | 77.38 / 82.90 | 53.33 / 63.67 |
| gk.excursion_mean_s | 0.97 / 0.30 | 1.62 / 1.03 | 1.68 / 2.34 |
| gk.excursions_gt1s_per_10min | 1 / 0 | 4.00 / 1.00 | 5 / 2 |
| gk.gathers | 2 / 3 | 6 / 8 | 5 / 1 |
| gk.goals_conceded | 0 / 1 | 1 / 0 | 0 / 0 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 1 | 1 / 0 | 0 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 0 / 3.21 | 3.23 / 0 | 0 / 0 |
| gk.line_dist_max_m | 7.69 / 5.67 | 10.57 / 7.22 | 7.30 / 8.18 |
| gk.line_dist_mean_m | 4.51 / 4.58 | 4.53 / 4.41 | 4.50 / 4.65 |
| gk.parries | 4 / 1 | 3 / 2 | 2 / 3 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.pct_outside_6yd | 0.48 / 0.05 | 1.08 / 0.52 | 1.40 / 0.78 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 3 / 1 | 4 / 3 | 5 / 2 |
| gk.rush_per_10min | 3 / 1 | 4.00 / 3.00 | 5 / 2 |
| gk.saves | 6 / 4 | 7 / 10 | 7 / 4 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 1 / 0 |
| match.goals | 1 / 0 | 0 / 1 | 0 / 0 |
| match.offsides | 0 / 0 | 1 / 0 | 0 / 0 |
| match.passes_completed_pct | 79.47 / 82.91 | 82.99 / 86.62 | 81.41 / 79.35 |
| match.possession_pct | 52.64 / 47.36 | 52.32 / 47.68 | 49.76 / 50.24 |
| match.shots | 7 / 6 | 16 / 11 | 8 / 10 |
| match.shots_on_target | 5 / 5 | 10 / 9 | 4 / 7 |
| move.accel_from_pos_mean_mps2 | 9.82 / 9.49 | 9.39 / 9.58 | 9.66 / 9.55 |
| move.accel_gt10_pct | 47.78 / 45.74 | 44.40 / 45.54 | 46.54 / 45.79 |
| move.accel_mean_mps2 | 9.81 / 9.49 | 9.39 / 9.58 | 9.64 / 9.54 |
| move.class_time_pct.0 | 6.28 / 5.96 | 5.85 / 5.95 | 6.16 / 5.91 |
| move.class_time_pct.1 | 2.77 / 2.98 | 2.85 / 3.05 | 2.81 / 2.98 |
| move.class_time_pct.2 | 71.51 / 72.83 | 70.88 / 73.60 | 72.10 / 72.36 |
| move.class_time_pct.3 | 19.45 / 18.24 | 20.41 / 17.41 | 18.93 / 18.74 |
| move.dspeed_max_mps_per_tick | 4.67 / 3.87 | 3.87 / 3.83 | 3.93 / 3.72 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.11 / 3.11 | 3.09 / 3.08 | 3.08 / 3.07 |
| move.heading_change_pct.0_10 | 99.76 / 99.77 | 99.75 / 99.73 | 99.74 / 99.76 |
| move.heading_change_pct.10_45 | 0.23 / 0.22 | 0.24 / 0.25 | 0.25 / 0.23 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0.00 / 0 | 0.00 / 0 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 10.10 / 9.33 | 9.42 / 9.08 | 9.87 / 9.34 |
| move.lateral_accel_mean_mps2 | 7.31 / 7.15 | 6.86 / 7.00 | 7.20 / 7.11 |
| move.reversals_per_player_min | 0.01 / 0 | 0.02 / 0 | 0.01 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 96.34 / 100.5 | 104.5 / 95.90 | 98.86 / 102.8 |
| move.side_flips_by_class.0_share_pct | 25.98 / 26.58 | 28.37 / 26.09 | 26.61 / 27.82 |
| move.side_flips_by_class.1_per_player_min | 49.57 / 47.67 | 36.95 / 55.17 | 50.54 / 51.55 |
| move.side_flips_by_class.1_share_pct | 5.90 / 6.30 | 4.89 / 7.70 | 6.20 / 7.04 |
| move.side_flips_by_class.2_per_player_min | 16.85 / 16.20 | 15.28 / 15.53 | 16.08 / 15.43 |
| move.side_flips_by_class.2_share_pct | 51.76 / 52.38 | 50.21 / 52.31 | 50.64 / 51.15 |
| move.side_flips_by_class.3_per_player_min | 19.60 / 18.20 | 17.47 / 17.45 | 20.03 / 16.30 |
| move.side_flips_by_class.3_share_pct | 16.37 / 14.74 | 16.53 / 13.90 | 16.56 / 13.99 |
| move.side_flips_cause.desired_per_player_min | 6.67 / 6.94 | 6.46 / 6.64 | 7.04 / 6.37 |
| move.side_flips_cause.filter_per_player_min | 14.35 / 13.49 | 13.29 / 13.34 | 13.96 / 13.31 |
| move.side_flips_cause.limiter_per_player_min | 1.34 / 1.06 | 1.05 / 1.02 | 1.00 / 1.26 |
| move.side_flips_cause.sampler_per_player_min | 0.93 / 1.03 | 0.78 / 0.85 | 0.90 / 0.90 |
| move.side_flips_per_player_min | 23.28 / 22.52 | 21.57 / 21.85 | 22.90 / 21.84 |
| move.side_flips_schmitt_per_player_min | 36.26 / 35.29 | 34.28 / 34.46 | 35.16 / 34.21 |
| move.side_flips_speed_ge3_per_player_min | 26.00 / 25.51 | 24.96 / 24.42 | 26.05 / 24.45 |
| move.side_flips_speed_lt3_per_player_min | 11.92 / 10.11 | 9.37 / 11.79 | 9.53 / 11.22 |
| move.speed_oscillation_pct | 3.23 / 3.18 | 2.97 / 3.13 | 3.18 / 3.22 |
| move.turn_rate_mean_deg_per_s | 83.47 / 81.23 | 79.66 / 80.45 | 81.40 / 80.13 |
| shape.attacking.anchor_dist_m.defender | 19.17 / 20.15 | 23.22 / 21.66 | 20.18 / 20.47 |
| shape.attacking.anchor_dist_m.forward | 21.10 / 21.75 | 26.03 / 26.52 | 29.73 / 24.95 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.19 / 2.23 | 2.29 / 2.27 | 2.28 / 2.26 |
| shape.attacking.anchor_dist_m.midfielder | 18.33 / 16.55 | 20.29 / 20.28 | 19.46 / 17.67 |
| shape.attacking.anchor_dist_shape_m.defender | 15.89 / 16.57 | 18.68 / 18.08 | 17.90 / 16.68 |
| shape.attacking.anchor_dist_shape_m.forward | 16.67 / 16.90 | 20.92 / 21.48 | 24.49 / 20.19 |
| shape.attacking.anchor_dist_shape_m.midfielder | 13.16 / 10.11 | 13.79 / 14.11 | 13.65 / 11.62 |
| shape.attacking.bbox_area_m2 | 1990.3 / 1869.1 | 1941.3 / 1931.8 | 1860.3 / 1903.1 |
| shape.attacking.bbox_depth_m | 42.51 / 40.11 | 42.66 / 41.89 | 41.18 / 40.54 |
| shape.attacking.bbox_width_m | 45.78 / 45.32 | 44.72 / 44.89 | 44.37 / 45.73 |
| shape.attacking.length_m | 42.51 / 40.11 | 42.66 / 41.89 | 41.18 / 40.54 |
| shape.attacking.nearest_mate_mean_m | 12.18 / 11.79 | 11.97 / 11.81 | 11.69 / 11.74 |
| shape.attacking.nearest_mate_p10_m | 5.63 / 5.39 | 6.08 / 5.46 | 5.26 / 5.20 |
| shape.attacking.pct_of_open_play | 50.34 / 49.66 | 51.54 / 48.46 | 50.59 / 49.41 |
| shape.attacking.stretch_m | 19.82 / 18.93 | 19.51 / 19.34 | 18.73 / 18.89 |
| shape.attacking.width_m | 45.78 / 45.32 | 44.72 / 44.89 | 44.37 / 45.73 |
| shape.defending.anchor_dist_m.defender | 17.77 / 20.08 | 22.41 / 20.92 | 20.01 / 21.35 |
| shape.defending.anchor_dist_m.forward | 25.51 / 23.32 | 27.03 / 28.18 | 30.16 / 25.42 |
| shape.defending.anchor_dist_m.goalkeeper | 2.54 / 2.53 | 2.50 / 2.51 | 2.56 / 2.49 |
| shape.defending.anchor_dist_m.midfielder | 19.16 / 16.13 | 19.20 / 19.87 | 18.45 / 17.90 |
| shape.defending.anchor_dist_shape_m.defender | 16.65 / 17.84 | 19.40 / 17.97 | 18.22 / 17.58 |
| shape.defending.anchor_dist_shape_m.forward | 19.24 / 18.00 | 21.63 / 21.71 | 24.45 / 20.46 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.94 / 10.25 | 13.30 / 12.77 | 12.64 / 12.61 |
| shape.defending.bbox_area_m2 | 1469.2 / 1407.9 | 1603.2 / 1442.0 | 1477.1 / 1570.1 |
| shape.defending.bbox_depth_m | 37.60 / 35.78 | 40.41 / 37.00 | 37.73 / 38.42 |
| shape.defending.bbox_width_m | 37.44 / 37.57 | 38.34 / 37.28 | 37.71 / 38.90 |
| shape.defending.length_m | 37.60 / 35.78 | 40.41 / 37.00 | 37.73 / 38.42 |
| shape.defending.line_x_std_m | 5.91 / 5.48 | 6.35 / 5.09 | 5.50 / 6.22 |
| shape.defending.line_x_variance_m2 | 63.80 / 55.73 | 68.78 / 48.03 | 54.24 / 64.67 |
| shape.defending.nearest_mate_mean_m | 10.34 / 9.97 | 10.85 / 9.97 | 10.34 / 10.49 |
| shape.defending.nearest_mate_p10_m | 5.71 / 5.11 | 5.56 / 4.58 | 5.33 / 5.00 |
| shape.defending.pct_of_open_play | 49.66 / 50.34 | 48.46 / 51.54 | 49.41 / 50.59 |
| shape.defending.pct_outfield_behind_ball | 72.24 / 73.06 | 73.76 / 69.34 | 72.51 / 72.44 |
| shape.defending.stretch_m | 16.64 / 16.13 | 17.52 / 16.35 | 16.65 / 17.08 |
| shape.defending.swarm2_pct | 0 / 1.97 | 0 / 0.22 | 0 / 0.33 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 37.44 / 37.57 | 38.34 / 37.28 | 37.71 / 38.90 |
| support.carrier_pct_of_open_play | 17.01 / 14.66 | 15.96 / 13.98 | 15.40 / 15.86 |
| support.cluster_pct | 4.62 / 4.66 | 5.92 / 8.26 | 9.36 / 15.45 |
| support.depth_m | 39.72 / 37.48 | 41.35 / 40.78 | 39.96 / 38.75 |
| support.forward_options_mean | 0.64 / 0.63 | 0.53 / 0.76 | 0.73 / 0.71 |
| support.nearest_option_dist_m | 12.18 / 12.69 | 12.70 / 12.79 | 12.58 / 12.10 |
| support.open_options_mean | 3.30 / 3.76 | 3.25 / 3.67 | 3.39 / 3.41 |
| support.open_options_p10 | 0 / 0 | 0 / 1 | 0 / 0 |
| support.pass_target_open_pct | 83.81 / 73.11 | 71.43 / 73.74 | 79.13 / 69.72 |
| support.passes_completed_tracked | 105 / 119 | 105 / 99 | 115 / 109 |
| support.release_pass_completed_pct | 50 / 60 | 100 / 33.33 | 57.14 / 83.33 |
| support.releases_per_10min | 8 / 5 | 1.00 / 3.00 | 7 / 6 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 1 / 2 | 3.00 / 0 | 0 / 0 |
| support.ticks_with_le1_option_pct | 22.75 / 17.08 | 21.48 / 17.00 | 25.38 / 27.83 |
| support.width_m | 44.20 / 43.33 | 43.64 / 44.83 | 43.53 / 44.28 |
| trans.count_per_10min | 22 / 19 | 18.99 / 17.00 | 28 / 23 |
| trans.counterpress_pct | 45.45 / 47.37 | 42.11 / 29.41 | 53.57 / 52.17 |
| trans.forward_recovery_speed_mps_0_5s | 7.23 / 7.25 | 7.38 / 7.36 | 7.01 / 7.31 |
| trans.forward_sprint_share_0_5s | 72.96 / 71.92 | 73.81 / 74.28 | 67.40 / 72.68 |
| trans.forward_sprint_share_0_5s_7mps | 62.24 / 61.03 | 64.02 / 63.78 | 56.69 / 62.38 |
| trans.forwards_staying_high_mean | 1.11 / 1.88 | 1 / 1.09 | 1.08 / 1.64 |
| trans.in_shape_at_turnover_pct | 70 / 75 | 70.59 / 53.33 | 73.91 / 58.82 |
| trans.mid_recovery_speed_mps_0_5s | 6.74 / 6.42 | 6.52 / 6.64 | 6.54 / 6.64 |
| trans.mid_sprint_share_0_5s | 66.50 / 59.43 | 60.18 / 62.40 | 61.43 / 63.16 |
| trans.mid_sprint_share_0_5s_7mps | 54.73 / 47.55 | 50.42 / 51.32 | 49.47 / 50.17 |
| trans.outfield_stamina_end_permille | 886.6 / 881.9 | 901.8 / 888.7 | 883.1 / 894.1 |
| trans.pct_outfield_behind_ball_at_3s | 68.75 / 67.50 | 77.86 / 72.00 | 75.45 / 74.74 |
| trans.pct_outfield_behind_ball_at_6s | 88.89 / 73.75 | 86.25 / 86.36 | 85.83 / 72.73 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 9.09 / 15.79 | 10.53 / 11.76 | 17.86 / 26.09 |
| trans.time_to_shape_s | 0.78 / 0.90 | 0.99 / 1.30 | 0.63 / 0.93 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 22.73 / 21.05 | 26.32 / 17.65 | 21.43 / 26.09 |
| trans.time_to_shape_static_s | 0.46 / 0.26 | 0.24 / 1.07 | 0.43 / 0.30 |

GK scenario field: not present in the public state.

## 5v5 autopilot-hard vs hard (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty hard --away-difficulty hard --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `72c4570f79615c5c` | 4-2 |
| 2 | `649a40e9a8368f04` | 4-2 |
| 3 | `b9b1eb2a59c06eb8` | 0-3 |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 91.79, shots_total = 46.67, ticks_simulated = 39228.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0 | **0.50** |
| goals | 2.67 | 2.33 | **2.50** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 77.45 | 78.83 | **78.14** |
| possession_pct | 56.95 | 43.05 | **50** |
| shots | 37.33 | 9.33 | **23.33** |
| shots_on_target | 28.33 | 8 | **18.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 26.11 | 64.85 | **45.48** |
| catches | 1.33 | 20.33 | **10.83** |
| claims_non_save | 17.33 | 2.67 | **10** |
| dive.count | 8.33 | 25.67 | **17** |
| dive.down_max_ticks | 43 | 49 | **46** |
| dive.down_mean_ticks | 23.07 | 22.26 | **22.67** |
| dive.duration_max_ticks | 62 | 74.67 | **68.33** |
| dive.duration_mean_ticks | 32.58 | 30.47 | **31.52** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 4.76 | 1.19 | **2.98** |
| dive.live_ball_down.airborne_ticks_per_10min | 113.3 | 286.7 | **200** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 117.3 | 302 | **209.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 3.33 | **1.67** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.67 | 51.67 | **35.17** |
| dive.live_ball_down_ticks | 136 | 357 | **246.5** |
| dive.live_ball_down_ticks_per_10min | 136 | 357 | **246.5** |
| dive.per_10min | 8.33 | 25.67 | **17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.26 | 59.52 | **62.39** |
| excursion_mean_s | 0.71 | 0.67 | **0.69** |
| excursions_gt1s_per_10min | 1.67 | 0.33 | **1** |
| gathers | 18.67 | 23 | **20.83** |
| goals_conceded | 2.33 | 2.67 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 2.74 | 1.99 | **2.37** |
| line_dist_max_m | 8.83 | 6.59 | **7.71** |
| line_dist_mean_m | 3.08 | 2.95 | **3.02** |
| parries | 4.33 | 11 | **7.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.07 | 0.12 | **0.60** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8.67 | 0.67 | **4.67** |
| rush_per_10min | 8.67 | 0.67 | **4.67** |
| saves | 5.67 | 31.33 | **18.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.11 | 9.61 | **9.36** |
| attacking.anchor_dist_m.forward | 12.26 | 16.97 | **14.62** |
| attacking.anchor_dist_m.goalkeeper | 1.30 | 1.46 | **1.38** |
| attacking.anchor_dist_m.midfielder | 13.68 | 14.45 | **14.07** |
| attacking.anchor_dist_shape_m.defender | 7.34 | 8.09 | **7.71** |
| attacking.anchor_dist_shape_m.forward | 10.25 | 10.46 | **10.35** |
| attacking.anchor_dist_shape_m.midfielder | 10.00 | 9.43 | **9.71** |
| attacking.bbox_area_m2 | 425.4 | 324.3 | **374.8** |
| attacking.bbox_depth_m | 21.91 | 17.79 | **19.85** |
| attacking.bbox_width_m | 19.27 | 17.06 | **18.17** |
| attacking.length_m | 21.91 | 17.79 | **19.85** |
| attacking.nearest_mate_mean_m | 11.78 | 10.21 | **11.00** |
| attacking.nearest_mate_p10_m | 4.05 | 3.75 | **3.90** |
| attacking.pct_of_open_play | 56.91 | 43.09 | **50** |
| attacking.stretch_m | 10.88 | 9.18 | **10.03** |
| attacking.width_m | 19.27 | 17.06 | **18.17** |
| defending.anchor_dist_m.defender | 8.34 | 9.04 | **8.69** |
| defending.anchor_dist_m.forward | 12.61 | 14.79 | **13.70** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.52 | **1.40** |
| defending.anchor_dist_m.midfielder | 14.11 | 12.21 | **13.16** |
| defending.anchor_dist_shape_m.defender | 7.97 | 8.88 | **8.42** |
| defending.anchor_dist_shape_m.forward | 10.16 | 10.61 | **10.39** |
| defending.anchor_dist_shape_m.midfielder | 9.40 | 9.02 | **9.21** |
| defending.bbox_area_m2 | 423.2 | 305.3 | **364.2** |
| defending.bbox_depth_m | 24.15 | 17.31 | **20.73** |
| defending.bbox_width_m | 17.71 | 17.08 | **17.39** |
| defending.length_m | 24.15 | 17.31 | **20.73** |
| defending.line_x_std_m | 8.03 | 4.74 | **6.38** |
| defending.line_x_variance_m2 | 88.95 | 36.04 | **62.50** |
| defending.nearest_mate_mean_m | 12.02 | 9.97 | **10.99** |
| defending.nearest_mate_p10_m | 4.75 | 3.79 | **4.27** |
| defending.pct_of_open_play | 43.09 | 56.91 | **50** |
| defending.pct_outfield_behind_ball | 71.45 | 65.68 | **68.57** |
| defending.stretch_m | 11.07 | 9.00 | **10.03** |
| defending.swarm2_pct | 0.90 | 0.83 | **0.87** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.71 | 17.08 | **17.39** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 45.33 | 55.33 | **50.33** |
| counterpress_pct | 61.85 | 52.44 | **57.14** |
| forward_recovery_speed_mps_0_5s | 6.85 | 6.21 | **6.53** |
| forward_sprint_share_0_5s | 68.41 | 57.80 | **63.11** |
| forward_sprint_share_0_5s_7mps | 56.58 | 43.45 | **50.02** |
| forwards_staying_high_mean | 0.75 | 0.39 | **0.57** |
| in_shape_at_turnover_pct | 82.27 | 50.62 | **66.44** |
| mid_recovery_speed_mps_0_5s | 6.57 | 6.10 | **6.34** |
| mid_sprint_share_0_5s | 63.96 | 56.25 | **60.11** |
| mid_sprint_share_0_5s_7mps | 52.81 | 42.82 | **47.82** |
| outfield_stamina_end_permille | 851.7 | 816.7 | **834.2** |
| pct_outfield_behind_ball_at_3s | 59.57 | 65.51 | **62.54** |
| pct_outfield_behind_ball_at_6s | 56.85 | 84.28 | **70.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.31 | 40.29 | **28.30** |
| time_to_shape_s | 0.28 | 0.66 | **0.47** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.40 | 42.64 | **32.02** |
| time_to_shape_static_s | 0.15 | 0.46 | **0.31** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.55 | 12.98 | **16.27** |
| cluster_pct | 5.41 | 9.25 | **7.33** |
| depth_m | 21.78 | 18.42 | **20.10** |
| forward_options_mean | 0.32 | 0.34 | **0.33** |
| nearest_option_dist_m | 13.40 | 12.58 | **12.99** |
| open_options_mean | 1.26 | 1.01 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.67 | 55.51 | **63.59** |
| passes_completed_tracked | 118 | 91.33 | **104.7** |
| release_pass_completed_pct | 76.39 | 53.89 | **65.14** |
| releases_per_10min | 5 | 4.33 | **4.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.67 | 5.67 | **6.17** |
| ticks_with_le1_option_pct | 56.40 | 64.20 | **60.30** |
| width_m | 17.50 | 16.14 | **16.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.22 | 11.93 | **12.08** |
| accel_gt10_pct | 52.29 | 55.09 | **53.69** |
| accel_mean_mps2 | 12.17 | 11.80 | **11.99** |
| class_time_pct.0 | 16.34 | 11.93 | **14.13** |
| class_time_pct.1 | 8.59 | 8.12 | **8.35** |
| class_time_pct.2 | 62.21 | 67.41 | **64.81** |
| class_time_pct.3 | 12.87 | 12.54 | **12.70** |
| dspeed_max_mps_per_tick | 4.30 | 5.86 | **5.08** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.50 | **3.62** |
| heading_change_pct.0_10 | 99.06 | 99.27 | **99.17** |
| heading_change_pct.10_45 | 0.90 | 0.70 | **0.80** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 30.05 | 18.07 | **24.06** |
| lateral_accel_mean_mps2 | 8.84 | 8.57 | **8.70** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 303.7 | 109.2 | **206.5** |
| side_flips_by_class.0_share_pct | 65.18 | 34.81 | **50.00** |
| side_flips_by_class.1_per_player_min | 124.1 | 42.82 | **83.47** |
| side_flips_by_class.1_share_pct | 14.07 | 9.36 | **11.72** |
| side_flips_by_class.2_per_player_min | 19.79 | 24.86 | **22.33** |
| side_flips_by_class.2_share_pct | 16.25 | 44.95 | **30.60** |
| side_flips_by_class.3_per_player_min | 26.49 | 31.96 | **29.22** |
| side_flips_by_class.3_share_pct | 4.49 | 10.88 | **7.69** |
| side_flips_cause.desired_per_player_min | 60.82 | 14.32 | **37.57** |
| side_flips_cause.filter_per_player_min | 11.33 | 18.27 | **14.80** |
| side_flips_cause.limiter_per_player_min | 2.54 | 2.49 | **2.52** |
| side_flips_cause.sampler_per_player_min | 1.30 | 2.22 | **1.76** |
| side_flips_per_player_min | 75.99 | 37.31 | **56.65** |
| side_flips_schmitt_per_player_min | 39.18 | 39.09 | **39.14** |
| side_flips_speed_ge3_per_player_min | 103.1 | 46.15 | **74.60** |
| side_flips_speed_lt3_per_player_min | 14.68 | 16.14 | **15.41** |
| speed_oscillation_pct | 4.41 | 4.42 | **4.41** |
| turn_rate_mean_deg_per_s | 105.7 | 106.2 | **106.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.83 | 0.83 | **0.83** |
| any.stuck_mean_ticks | 15 | 15 | **15** |
| any.stuck_pairs | 0.67 | 0.67 | **0.67** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 3.57 | 3.57 | **3.57** |
| correction_vel_corrected_p50_mps | 2.64 | 0.56 | **1.60** |
| correction_vel_corrected_p99_mps | 12.52 | 12.76 | **12.64** |
| correction_vel_corrected_pct | 0.17 | 0.13 | **0.15** |
| correction_vel_max_mps | 13.64 | 13.37 | **13.50** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.13 | 0.09 | **0.11** |
| opponent.depth_max_m | 0.08 | 0.08 | **0.08** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 0.80 | 0.80 | **0.80** |
| opponent.stuck_mean_ticks | 15 | 15 | **15** |
| opponent.stuck_pairs | 0.67 | 0.67 | **0.67** |
| opponent.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| opponent.ticks_per_min | 3.53 | 3.53 | **3.53** |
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
| depth.jostle_pair_ticks_per_10min | 198 | 198 | **198** |
| depth.max_cm | 7.73 | 7.73 | **7.73** |
| depth.mean_cm | 0.97 | 0.97 | **0.97** |
| depth.onset_closing_speed_deep_mean_mps | 0.18 | 0.18 | **0.18** |
| depth.onset_closing_speed_mean_mps | 4.56 | 4.56 | **4.56** |
| depth.onset_closing_speed_shallow_mean_mps | 4.92 | 4.92 | **4.92** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt5cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.36 | 41.22 | **39.79** |
| dual_chaser_pct_of_loose | 15.89 | 16.13 | **16.01** |
| dual_chaser_ticks_per_min | 344.3 | 349.0 | **346.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.14 | **0.07** |
| engagers3_ticks_per_min | 0 | 1.23 | **0.62** |
| mark_steal_per_defender_min | 0.15 | 0.35 | **0.25** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.67 | 8.33 | **10.50** |
| headers_clear | 0 | 2.67 | **1.33** |
| headers_pass | 11.33 | 4 | **7.67** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 8 | 22 | **15** |
| jumps_outfield | 33.67 | 19.33 | **26.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.85 | 20.73 | 31-46 |
| width_m | 18.17 | 17.39 | 35-48 |
| stretch_m | 10.03 | 10.03 | 7-16 |
| nearest_mate_mean_m | 11.00 | 10.99 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.90 | 4.27 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 14 / 11 | 10 / 11 | 14 / 3 |
| aerial.headers_clear | 0 / 4 | 0 / 3 | 0 / 1 |
| aerial.headers_pass | 11 / 4 | 9 / 6 | 14 / 2 |
| aerial.headers_shot | 3 / 3 | 1 / 2 | 0 / 0 |
| aerial.jumps_gk | 13 / 23 | 5 / 21 | 6 / 22 |
| aerial.jumps_outfield | 32 / 19 | 31 / 24 | 38 / 15 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.21 / 0.21 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.02 / 0.02 |
| collision.any.events_per_min | 0.60 / 0.60 | 0.60 / 0.60 | 1.30 / 1.30 |
| collision.any.stuck_mean_ticks | 29 / 29 | 16 / 16 | 0 / 0 |
| collision.any.stuck_pairs | 1 / 1 | 1 / 1 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0.50 / 0.50 |
| collision.any.ticks_per_min | 4.30 / 4.30 | 3.20 / 3.20 | 3.20 / 3.20 |
| collision.correction_vel_corrected_p50_mps | 6.88 / 0.52 | 0.53 / 0.55 | 0.50 / 0.60 |
| collision.correction_vel_corrected_p99_mps | 12.30 / 12.68 | 12.30 / 12.82 | 12.95 / 12.79 |
| collision.correction_vel_corrected_pct | 0.31 / 0.15 | 0.10 / 0.13 | 0.09 / 0.11 |
| collision.correction_vel_max_mps | 13.74 / 12.97 | 13.71 / 13.33 | 13.46 / 13.81 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.27 / 0.11 | 0.07 / 0.10 | 0.06 / 0.08 |
| collision.opponent.depth_max_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.21 / 0.21 |
| collision.opponent.depth_mean_m | 0.00 / 0.00 | 0.01 / 0.01 | 0.02 / 0.02 |
| collision.opponent.events_per_min | 0.50 / 0.50 | 0.60 / 0.60 | 1.30 / 1.30 |
| collision.opponent.stuck_mean_ticks | 29 / 29 | 16 / 16 | 0 / 0 |
| collision.opponent.stuck_pairs | 1 / 1 | 1 / 1 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0.50 / 0.50 |
| collision.opponent.ticks_per_min | 4.20 / 4.20 | 3.20 / 3.20 | 3.20 / 3.20 |
| collision.teammate.depth_max_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 1 / 1 | NaN / NaN | 1 / 1 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 165 / 165 | 155 / 155 | 274 / 274 |
| collisions.depth.max_cm | 1.00 / 1.00 | 1.00 / 1.00 | 21.19 / 21.19 |
| collisions.depth.mean_cm | 0.50 / 0.50 | 0.52 / 0.52 | 1.88 / 1.88 |
| collisions.depth.onset_closing_speed_deep_mean_mps | NaN / NaN | NaN / NaN | 0.18 / 0.18 |
| collisions.depth.onset_closing_speed_mean_mps | 4.68 / 4.68 | 2.90 / 2.90 | 6.11 / 6.11 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 4.68 / 4.68 | 2.90 / 2.90 | 7.19 / 7.19 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 2 / 2 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 3 / 3 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 2 / 2 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 3 / 3 |
| coord.cruise_over72_pct | 38.45 / 41.33 | 39.34 / 42.88 | 37.28 / 39.43 |
| coord.dual_chaser_pct_of_loose | 15.75 / 17.84 | 16.99 / 16.54 | 14.94 / 14.01 |
| coord.dual_chaser_ticks_per_min | 335 / 379.4 | 367.1 / 357.3 | 330.8 / 310.4 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0.32 | 0 / 0.11 | 0 / 0 |
| coord.engagers3_ticks_per_min | 0 / 2.80 | 0 / 0.90 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.30 / 0.10 | 0 / 0.22 | 0.14 / 0.71 |
| coord.max_simultaneous_chasers | 4 / 5 | 4 / 4 | 4 / 4 |
| gk.catch_share_pct | 20 / 46.67 | 25 / 68.57 | 33.33 / 79.31 |
| gk.catches | 2 / 14 | 1 / 24 | 1 / 23 |
| gk.claims_non_save | 17 / 4 | 12 / 2 | 23 / 2 |
| gk.dive.count | 12 / 28 | 7 / 25 | 6 / 24 |
| gk.dive.down_max_ticks | 47 / 46 | 41 / 41 | 41 / 60 |
| gk.dive.down_mean_ticks | 18.58 / 21.79 | 24.29 / 19.84 | 26.33 / 25.17 |
| gk.dive.duration_max_ticks | 72 / 72 | 57 / 57 | 57 / 95 |
| gk.dive.duration_mean_ticks | 29.58 / 29 | 31.14 / 26.88 | 37 / 35.54 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 1 |
| gk.dive.in_goal_scored_pct | 0 / 3.57 | 14.29 / 0 | 0 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 175 / 348 | 90 / 259 | 75 / 253 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 182 / 361 | 93 / 271 | 77 / 274 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 10 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 37 / 57 | 11 / 46 | 8 / 52 |
| gk.dive.live_ball_down_ticks | 219 / 418 | 104 / 327 | 85 / 326 |
| gk.dive.live_ball_down_ticks_per_10min | 219 / 418 | 104 / 327 | 85 / 326 |
| gk.dive.per_10min | 12 / 28 | 7 / 25 | 6 / 24 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 59.25 / 57.18 | 62.86 / 52.84 | 73.67 / 68.54 |
| gk.excursion_mean_s | 0.68 / 0.62 | 0.63 / 1.20 | 0.82 / 0.18 |
| gk.excursions_gt1s_per_10min | 2 / 0 | 0 / 1 | 3 / 0 |
| gk.gathers | 19 / 18 | 13 / 26 | 24 / 25 |
| gk.goals_conceded | 2 / 4 | 2 / 4 | 3 / 0 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 3 | 0 / 2 | 1 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 2.48 / 3.20 | 2.72 / 2.76 | 3.03 / 0 |
| gk.line_dist_max_m | 9.06 / 6.65 | 7.70 / 7.54 | 9.74 / 5.60 |
| gk.line_dist_mean_m | 3.10 / 2.94 | 3.03 / 2.92 | 3.11 / 2.99 |
| gk.parries | 8 / 16 | 3 / 11 | 2 / 6 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.pct_outside_6yd | 1.01 / 0.10 | 0.42 / 0.20 | 1.77 / 0.06 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 9 / 1 | 4 / 1 | 13 / 0 |
| gk.rush_per_10min | 9 / 1 | 4 / 1 | 13 / 0 |
| gk.saves | 10 / 30 | 4 / 35 | 3 / 29 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 1 / 0 | 0 / 0 | 2 / 0 |
| match.goals | 4 / 2 | 4 / 2 | 0 / 3 |
| match.offsides | 0 / 0 | 3 / 0 | 0 / 0 |
| match.passes_completed_pct | 76.43 / 77.84 | 77.14 / 79.89 | 78.77 / 78.75 |
| match.possession_pct | 58.96 / 41.04 | 57.22 / 42.78 | 54.67 / 45.33 |
| match.shots | 39 / 13 | 42 / 8 | 31 / 7 |
| match.shots_on_target | 29 / 12 | 34 / 6 | 22 / 6 |
| move.accel_from_pos_mean_mps2 | 12.11 / 11.64 | 11.84 / 11.94 | 12.71 / 12.22 |
| move.accel_gt10_pct | 51.61 / 53.46 | 50.79 / 54.79 | 54.46 / 57.01 |
| move.accel_mean_mps2 | 12.05 / 11.50 | 11.81 / 11.83 | 12.67 / 12.09 |
| move.class_time_pct.0 | 16.39 / 12.00 | 16.35 / 12.00 | 16.27 / 11.78 |
| move.class_time_pct.1 | 8.86 / 8.17 | 8.05 / 8.08 | 8.85 / 8.12 |
| move.class_time_pct.2 | 61.91 / 67.12 | 63.00 / 68.52 | 61.72 / 66.59 |
| move.class_time_pct.3 | 12.83 / 12.71 | 12.61 / 11.39 | 13.16 / 13.51 |
| move.dspeed_max_mps_per_tick | 4.01 / 6.46 | 5.04 / 6.46 | 3.87 / 4.67 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.72 / 3.49 | 3.72 / 3.46 | 3.81 / 3.54 |
| move.heading_change_pct.0_10 | 99.08 / 99.26 | 99.15 / 99.25 | 98.97 / 99.29 |
| move.heading_change_pct.10_45 | 0.89 / 0.70 | 0.82 / 0.72 | 1.00 / 0.67 |
| move.heading_change_pct.45_90 | 0.03 / 0.04 | 0.03 / 0.03 | 0.03 / 0.04 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0 / 0.00 | 0.00 / 0 |
| move.heading_sign_flips_per_player_min | 29.16 / 17.66 | 28.72 / 19.26 | 32.28 / 17.28 |
| move.lateral_accel_mean_mps2 | 8.71 / 8.38 | 8.76 / 8.42 | 9.05 / 8.91 |
| move.reversals_per_player_min | 0 / 0.04 | 0 / 0.04 | 0.04 / 0 |
| move.side_flips_by_class.0_per_player_min | 267.7 / 107.5 | 315.0 / 126.7 | 328.5 / 93.45 |
| move.side_flips_by_class.0_share_pct | 62.48 / 35.48 | 67.23 / 38.03 | 65.84 / 30.93 |
| move.side_flips_by_class.1_per_player_min | 121.4 / 38.98 | 115.4 / 42.36 | 135.6 / 47.12 |
| move.side_flips_by_class.1_share_pct | 15.31 / 8.76 | 12.13 / 8.57 | 14.78 / 10.74 |
| move.side_flips_by_class.2_per_player_min | 19.89 / 24.50 | 19.23 / 26.13 | 20.24 / 23.97 |
| move.side_flips_by_class.2_share_pct | 17.54 / 45.23 | 15.82 / 44.79 | 15.39 / 44.83 |
| move.side_flips_by_class.3_per_player_min | 25.59 / 30.10 | 29.23 / 30.23 | 24.64 / 35.56 |
| move.side_flips_by_class.3_share_pct | 4.68 / 10.52 | 4.81 / 8.62 | 4.00 / 13.50 |
| move.side_flips_cause.desired_per_player_min | 54.39 / 14.16 | 62.22 / 16.56 | 65.83 / 12.25 |
| move.side_flips_cause.filter_per_player_min | 11.62 / 17.68 | 11.07 / 18.38 | 11.31 / 18.74 |
| move.side_flips_cause.limiter_per_player_min | 2.92 / 2.30 | 2.06 / 2.62 | 2.64 / 2.54 |
| move.side_flips_cause.sampler_per_player_min | 1.30 / 2.20 | 1.22 / 2.40 | 1.38 / 2.06 |
| move.side_flips_per_player_min | 70.23 / 36.35 | 76.58 / 39.97 | 81.17 / 35.60 |
| move.side_flips_schmitt_per_player_min | 39.95 / 38.23 | 37.89 / 40.39 | 39.70 / 38.64 |
| move.side_flips_speed_ge3_per_player_min | 94.90 / 45.38 | 103.9 / 48.77 | 110.3 / 44.30 |
| move.side_flips_speed_lt3_per_player_min | 15.04 / 15.50 | 14.70 / 16.95 | 14.30 / 15.98 |
| move.speed_oscillation_pct | 4.39 / 4.50 | 4.34 / 4.46 | 4.50 / 4.31 |
| move.turn_rate_mean_deg_per_s | 104.7 / 104.6 | 102.7 / 103.2 | 109.8 / 110.9 |
| shape.attacking.anchor_dist_m.defender | 9.56 / 10.12 | 9.44 / 9.38 | 8.33 / 9.32 |
| shape.attacking.anchor_dist_m.forward | 12.24 / 17.13 | 12.40 / 18.74 | 12.13 / 15.05 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.34 / 1.42 | 1.20 / 1.55 | 1.37 / 1.41 |
| shape.attacking.anchor_dist_m.midfielder | 14.68 / 14.62 | 14.68 / 15.01 | 11.69 / 13.73 |
| shape.attacking.anchor_dist_shape_m.defender | 7.60 / 8.45 | 7.41 / 8.72 | 6.99 / 7.09 |
| shape.attacking.anchor_dist_shape_m.forward | 9.79 / 10.65 | 10.71 / 11.20 | 10.25 / 9.52 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.85 / 8.82 | 10.31 / 10.06 | 8.83 / 9.42 |
| shape.attacking.bbox_area_m2 | 410.8 / 308.4 | 422.1 / 294.6 | 443.2 / 369.8 |
| shape.attacking.bbox_depth_m | 22.69 / 17.76 | 21.57 / 16.19 | 21.48 / 19.41 |
| shape.attacking.bbox_width_m | 18.22 / 16.22 | 19.01 / 17.07 | 20.59 / 17.90 |
| shape.attacking.length_m | 22.69 / 17.76 | 21.57 / 16.19 | 21.48 / 19.41 |
| shape.attacking.nearest_mate_mean_m | 11.61 / 9.96 | 11.63 / 9.77 | 12.10 / 10.91 |
| shape.attacking.nearest_mate_p10_m | 3.96 / 3.53 | 3.78 / 3.69 | 4.39 / 4.01 |
| shape.attacking.pct_of_open_play | 56.29 / 43.71 | 54.18 / 45.82 | 60.24 / 39.76 |
| shape.attacking.stretch_m | 10.97 / 9.00 | 10.64 / 8.69 | 11.02 / 9.86 |
| shape.attacking.width_m | 18.22 / 16.22 | 19.01 / 17.07 | 20.59 / 17.90 |
| shape.defending.anchor_dist_m.defender | 7.83 / 8.59 | 8.64 / 9.69 | 8.54 / 8.84 |
| shape.defending.anchor_dist_m.forward | 13.52 / 14.98 | 12.37 / 15.87 | 11.94 / 13.50 |
| shape.defending.anchor_dist_m.goalkeeper | 1.32 / 1.50 | 1.24 / 1.62 | 1.30 / 1.45 |
| shape.defending.anchor_dist_m.midfielder | 14.75 / 11.39 | 14.81 / 14.27 | 12.77 / 10.96 |
| shape.defending.anchor_dist_shape_m.defender | 7.96 / 8.45 | 8.13 / 9.72 | 7.81 / 8.47 |
| shape.defending.anchor_dist_shape_m.forward | 10.57 / 10.28 | 9.86 / 11.19 | 10.05 / 10.37 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.88 / 7.67 | 9.69 / 10.73 | 8.64 / 8.66 |
| shape.defending.bbox_area_m2 | 425.3 / 327.4 | 413.4 / 285.2 | 430.8 / 303.3 |
| shape.defending.bbox_depth_m | 23.93 / 18.63 | 23.88 / 16.06 | 24.65 / 17.24 |
| shape.defending.bbox_width_m | 17.80 / 17.10 | 17.28 / 17.11 | 18.05 / 17.03 |
| shape.defending.length_m | 23.93 / 18.63 | 23.88 / 16.06 | 24.65 / 17.24 |
| shape.defending.line_x_std_m | 7.91 / 5.10 | 7.79 / 4.46 | 8.39 / 4.65 |
| shape.defending.line_x_variance_m2 | 86.76 / 43.61 | 83.70 / 31.74 | 96.39 / 32.77 |
| shape.defending.nearest_mate_mean_m | 12.00 / 10.39 | 11.83 / 9.53 | 12.24 / 9.99 |
| shape.defending.nearest_mate_p10_m | 4.90 / 3.59 | 4.90 / 3.72 | 4.43 / 4.05 |
| shape.defending.pct_of_open_play | 43.71 / 56.29 | 45.82 / 54.18 | 39.76 / 60.24 |
| shape.defending.pct_outfield_behind_ball | 71.36 / 64.61 | 72.08 / 61.47 | 70.93 / 70.96 |
| shape.defending.stretch_m | 10.97 / 9.39 | 10.92 / 8.65 | 11.31 / 8.95 |
| shape.defending.swarm2_pct | 1.24 / 1.50 | 0.28 / 0.58 | 1.18 / 0.42 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 17.80 / 17.10 | 17.28 / 17.11 | 18.05 / 17.03 |
| support.carrier_pct_of_open_play | 19.13 / 13.51 | 21.16 / 13.12 | 18.37 / 12.31 |
| support.cluster_pct | 6.91 / 9.65 | 6.43 / 8.51 | 2.87 / 9.59 |
| support.depth_m | 22.36 / 18.95 | 21.69 / 16.99 | 21.31 / 19.32 |
| support.forward_options_mean | 0.29 / 0.34 | 0.28 / 0.35 | 0.40 / 0.33 |
| support.nearest_option_dist_m | 13.60 / 11.93 | 13.63 / 11.91 | 12.98 / 13.90 |
| support.open_options_mean | 1.17 / 1.05 | 1.20 / 1.06 | 1.40 / 0.92 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 75.26 / 56.70 | 67.80 / 61.05 | 71.94 / 48.78 |
| support.passes_completed_tracked | 97 / 97 | 118 / 95 | 139 / 82 |
| support.release_pass_completed_pct | 100 / 20 | 66.67 / 66.67 | 62.50 / 75 |
| support.releases_per_10min | 4 / 5 | 3 / 3 | 8 / 5 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 7 / 6 | 7 / 6 | 6 / 5 |
| support.ticks_with_le1_option_pct | 59.67 / 61.76 | 60.97 / 62.49 | 48.57 / 68.33 |
| support.width_m | 17.11 / 14.91 | 17.50 / 16.09 | 17.90 / 17.43 |
| trans.count_per_10min | 43 / 55 | 46 / 57 | 47 / 54 |
| trans.counterpress_pct | 65.12 / 52.73 | 60.87 / 50.88 | 59.57 / 53.70 |
| trans.forward_recovery_speed_mps_0_5s | 6.66 / 6.16 | 7.11 / 6.25 | 6.77 / 6.23 |
| trans.forward_sprint_share_0_5s | 65.84 / 58.22 | 73.74 / 58.97 | 65.66 / 56.20 |
| trans.forward_sprint_share_0_5s_7mps | 53.01 / 43.89 | 62.69 / 45.06 | 54.04 / 41.41 |
| trans.forwards_staying_high_mean | 0.67 / 0.55 | 0.78 / 0.25 | 0.80 / 0.36 |
| trans.in_shape_at_turnover_pct | 81.82 / 42.86 | 86.05 / 48.39 | 78.95 / 60.61 |
| trans.mid_recovery_speed_mps_0_5s | 6.56 / 6.09 | 6.64 / 6.29 | 6.51 / 5.93 |
| trans.mid_sprint_share_0_5s | 63.60 / 56.35 | 65.79 / 60.47 | 62.50 / 51.93 |
| trans.mid_sprint_share_0_5s_7mps | 52.29 / 42.81 | 53.75 / 46.23 | 52.40 / 39.43 |
| trans.outfield_stamina_end_permille | 931.8 / 904 | 793.8 / 694 | 829.5 / 852 |
| trans.pct_outfield_behind_ball_at_3s | 54.35 / 63.46 | 59.38 / 55.43 | 65 / 77.63 |
| trans.pct_outfield_behind_ball_at_6s | 61.11 / 75 | 69.44 / 93.75 | 40 / 84.09 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 23.26 / 36.36 | 6.52 / 45.61 | 19.15 / 38.89 |
| trans.time_to_shape_s | 0.29 / 0.76 | 0.26 / 0.64 | 0.29 / 0.59 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 25.58 / 40 | 15.22 / 50.88 | 23.40 / 37.04 |
| trans.time_to_shape_static_s | 0.22 / 0.40 | 0.02 / 0.39 | 0.21 / 0.58 |

GK scenario field: not present in the public state.

## 11v11 autopilot-normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3b3b237689c5d7cb` | 2-3 |
| 2 | `32ded63db06b0d58` | 1-2 |
| 3 | `6153e47dcebc2549` | 0-2 |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.46, shots_total = 26, ticks_simulated = 38168

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1 | 2.33 | **1.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 79.48 | 76.04 | **77.76** |
| possession_pct | 59.61 | 40.39 | **50** |
| shots | 19.67 | 6.33 | **13** |
| shots_on_target | 13 | 4.67 | **8.83** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 79.25 | **64.62** |
| catches | 1 | 9.67 | **5.33** |
| claims_non_save | 8 | 1 | **4.50** |
| dive.count | 4.33 | 11.67 | **8** |
| dive.down_max_ticks | 43.67 | 48.33 | **46** |
| dive.down_mean_ticks | 38.08 | 28.68 | **33.38** |
| dive.duration_max_ticks | 62.67 | 73.67 | **68.17** |
| dive.duration_mean_ticks | 53.53 | 38.36 | **45.94** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 5.37 | **2.69** |
| dive.live_ball_down.airborne_ticks_per_10min | 63.93 | 102.1 | **83.02** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 64.60 | 105.1 | **84.85** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4 | 18.62 | **11.31** |
| dive.live_ball_down_ticks | 68.67 | 124 | **96.33** |
| dive.live_ball_down_ticks_per_10min | 68.60 | 123.7 | **96.16** |
| dive.per_10min | 4.33 | 11.64 | **7.98** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 102.0 | 76.75 | **89.39** |
| excursion_mean_s | 1.26 | 1.48 | **1.37** |
| excursions_gt1s_per_10min | 2.33 | 5.99 | **4.16** |
| gathers | 9 | 10.67 | **9.83** |
| goals_conceded | 2.33 | 1 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.67 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.23 | 2.33 | **2.78** |
| line_dist_max_m | 9.56 | 7.33 | **8.45** |
| line_dist_mean_m | 4.35 | 4.45 | **4.40** |
| parries | 1 | 3 | **2** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.70 | 1.88 | **1.29** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 7.33 | **5.33** |
| rush_per_10min | 3.33 | 7.32 | **5.32** |
| saves | 2 | 12.67 | **7.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.43 | 18.32 | **19.87** |
| attacking.anchor_dist_m.forward | 23.54 | 20.70 | **22.12** |
| attacking.anchor_dist_m.goalkeeper | 2.36 | 2.29 | **2.32** |
| attacking.anchor_dist_m.midfielder | 18.66 | 19.07 | **18.86** |
| attacking.anchor_dist_shape_m.defender | 18.70 | 13.85 | **16.27** |
| attacking.anchor_dist_shape_m.forward | 19.37 | 15.78 | **17.58** |
| attacking.anchor_dist_shape_m.midfielder | 13.63 | 11.94 | **12.79** |
| attacking.bbox_area_m2 | 2215.0 | 2107.1 | **2161.1** |
| attacking.bbox_depth_m | 46.89 | 44.65 | **45.77** |
| attacking.bbox_width_m | 46.26 | 46.20 | **46.23** |
| attacking.length_m | 46.89 | 44.65 | **45.77** |
| attacking.nearest_mate_mean_m | 12.78 | 12.39 | **12.59** |
| attacking.nearest_mate_p10_m | 6.19 | 4.98 | **5.59** |
| attacking.pct_of_open_play | 62.15 | 37.85 | **50** |
| attacking.stretch_m | 20.71 | 20.47 | **20.59** |
| attacking.width_m | 46.26 | 46.20 | **46.23** |
| defending.anchor_dist_m.defender | 21.63 | 19.69 | **20.66** |
| defending.anchor_dist_m.forward | 22.98 | 22.74 | **22.86** |
| defending.anchor_dist_m.goalkeeper | 2.57 | 2.55 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.20 | 17.46 | **17.33** |
| defending.anchor_dist_shape_m.defender | 18.59 | 16.37 | **17.48** |
| defending.anchor_dist_shape_m.forward | 18.84 | 19.11 | **18.98** |
| defending.anchor_dist_shape_m.midfielder | 12.17 | 11.54 | **11.86** |
| defending.bbox_area_m2 | 1761.5 | 1431.1 | **1596.3** |
| defending.bbox_depth_m | 43.79 | 37.81 | **40.80** |
| defending.bbox_width_m | 39.52 | 36.49 | **38.00** |
| defending.length_m | 43.79 | 37.81 | **40.80** |
| defending.line_x_std_m | 7.23 | 4.76 | **6.00** |
| defending.line_x_variance_m2 | 87.38 | 43.02 | **65.20** |
| defending.nearest_mate_mean_m | 11.14 | 10.08 | **10.61** |
| defending.nearest_mate_p10_m | 5.93 | 4.68 | **5.30** |
| defending.pct_of_open_play | 37.85 | 62.15 | **50** |
| defending.pct_outfield_behind_ball | 72.62 | 76.70 | **74.66** |
| defending.stretch_m | 18.46 | 16.06 | **17.26** |
| defending.swarm2_pct | 1.26 | 0.11 | **0.68** |
| defending.swarm3_pct | 0.46 | 0 | **0.23** |
| defending.width_m | 39.52 | 36.49 | **38.00** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.96 | 33.62 | **30.29** |
| counterpress_pct | 62.29 | 39.65 | **50.97** |
| forward_recovery_speed_mps_0_5s | 7.17 | 7.06 | **7.11** |
| forward_sprint_share_0_5s | 69.82 | 68.56 | **69.19** |
| forward_sprint_share_0_5s_7mps | 59.92 | 57.44 | **58.68** |
| forwards_staying_high_mean | 0.97 | 1.18 | **1.08** |
| in_shape_at_turnover_pct | 80.52 | 52.88 | **66.70** |
| mid_recovery_speed_mps_0_5s | 6.33 | 6.56 | **6.44** |
| mid_sprint_share_0_5s | 57.55 | 62.21 | **59.88** |
| mid_sprint_share_0_5s_7mps | 46.07 | 49.28 | **47.68** |
| outfield_stamina_end_permille | 918.3 | 897.7 | **908.0** |
| pct_outfield_behind_ball_at_3s | 75.83 | 72.70 | **74.27** |
| pct_outfield_behind_ball_at_6s | 86.25 | 78.44 | **82.34** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 23.47 | 26.64 | **25.05** |
| time_to_shape_s | 0.56 | 0.91 | **0.74** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.75 | 35.56 | **30.15** |
| time_to_shape_static_s | 0.42 | 0.63 | **0.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.45 | 11.16 | **13.81** |
| cluster_pct | 5.22 | 13.29 | **9.26** |
| depth_m | 44.32 | 42.75 | **43.54** |
| forward_options_mean | 0.83 | 0.50 | **0.66** |
| nearest_option_dist_m | 13.08 | 11.82 | **12.45** |
| open_options_mean | 3.44 | 2.02 | **2.73** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.76 | 46.87 | **59.81** |
| passes_completed_tracked | 126.7 | 74.33 | **100.5** |
| release_pass_completed_pct | 50 | 50 | **50** |
| releases_per_10min | 0.67 | 1.33 | **1.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.66 | 2.33 | **3.99** |
| ticks_with_le1_option_pct | 23.06 | 50.60 | **36.83** |
| width_m | 44.00 | 45.96 | **44.98** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.15 | 10.42 | **10.29** |
| accel_gt10_pct | 47.34 | 51.19 | **49.26** |
| accel_mean_mps2 | 10.14 | 10.39 | **10.27** |
| class_time_pct.0 | 7.76 | 5.19 | **6.48** |
| class_time_pct.1 | 3.41 | 3.87 | **3.64** |
| class_time_pct.2 | 66.25 | 74.72 | **70.48** |
| class_time_pct.3 | 22.57 | 16.21 | **19.39** |
| dspeed_max_mps_per_tick | 4.05 | 5.29 | **4.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.24 | 3.21 | **3.23** |
| heading_change_pct.0_10 | 99.58 | 99.68 | **99.63** |
| heading_change_pct.10_45 | 0.40 | 0.31 | **0.35** |
| heading_change_pct.45_90 | 0.01 | 0.02 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.44 | 10.23 | **13.33** |
| lateral_accel_mean_mps2 | 7.34 | 7.85 | **7.59** |
| reversals_per_player_min | 0.02 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 305.5 | 94.72 | **200.1** |
| side_flips_by_class.0_share_pct | 57.12 | 21.91 | **39.52** |
| side_flips_by_class.1_per_player_min | 119.9 | 37.62 | **78.75** |
| side_flips_by_class.1_share_pct | 9.88 | 6.48 | **8.18** |
| side_flips_by_class.2_per_player_min | 14.92 | 16.76 | **15.84** |
| side_flips_by_class.2_share_pct | 23.82 | 55.61 | **39.71** |
| side_flips_by_class.3_per_player_min | 16.93 | 22.23 | **19.58** |
| side_flips_by_class.3_share_pct | 9.18 | 16.00 | **12.59** |
| side_flips_cause.desired_per_player_min | 28.72 | 5.87 | **17.30** |
| side_flips_cause.filter_per_player_min | 10.52 | 14.28 | **12.40** |
| side_flips_cause.limiter_per_player_min | 1.50 | 1.27 | **1.39** |
| side_flips_cause.sampler_per_player_min | 0.74 | 1.08 | **0.91** |
| side_flips_per_player_min | 41.49 | 22.50 | **32.00** |
| side_flips_schmitt_per_player_min | 31.91 | 33.65 | **32.78** |
| side_flips_speed_ge3_per_player_min | 50.69 | 25.46 | **38.07** |
| side_flips_speed_lt3_per_player_min | 12.44 | 11.69 | **12.07** |
| speed_oscillation_pct | 3.25 | 3.25 | **3.25** |
| turn_rate_mean_deg_per_s | 86.64 | 91.61 | **89.12** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.14 | 0.14 | **0.14** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.66 | 1.66 | **1.66** |
| any.stuck_mean_ticks | 29.06 | 29.06 | **29.06** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 5.38 | 5.38 | **5.38** |
| any.ticks_per_min | 23.70 | 23.70 | **23.70** |
| correction_vel_corrected_p50_mps | 0.53 | 0.69 | **0.61** |
| correction_vel_corrected_p99_mps | 10.07 | 11.64 | **10.85** |
| correction_vel_corrected_pct | 0.05 | 0.06 | **0.05** |
| correction_vel_max_mps | 13.36 | 13.31 | **13.34** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.14 | 0.14 | **0.14** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.66 | 1.66 | **1.66** |
| opponent.stuck_mean_ticks | 29.06 | 29.06 | **29.06** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 5.38 | 5.38 | **5.38** |
| opponent.ticks_per_min | 23.70 | 23.70 | **23.70** |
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
| depth.jostle_pair_ticks_per_10min | 630.6 | 630.6 | **630.6** |
| depth.max_cm | 14.13 | 14.13 | **14.13** |
| depth.mean_cm | 0.66 | 0.66 | **0.66** |
| depth.onset_closing_speed_deep_mean_mps | 0.33 | 0.33 | **0.33** |
| depth.onset_closing_speed_mean_mps | 3.64 | 3.64 | **3.64** |
| depth.onset_closing_speed_shallow_mean_mps | 3.83 | 3.83 | **3.83** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.68 | 41.19 | **41.44** |
| dual_chaser_pct_of_loose | 13.31 | 13.49 | **13.40** |
| dual_chaser_ticks_per_min | 319.3 | 322.2 | **320.7** |
| engagers3_pct_of_carrier_ticks | 0.66 | 0.03 | **0.35** |
| engagers3_ticks_per_min | 3.20 | 0.20 | **1.70** |
| mark_steal_per_defender_min | 0.07 | 0.12 | **0.09** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 8.67 | **11.83** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 13.67 | 6.67 | **10.17** |
| headers_shot | 0.33 | 1.67 | **1** |
| jumps_gk | 4.33 | 9.33 | **6.83** |
| jumps_outfield | 41.33 | 23.67 | **32.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 45.77 | 40.80 | 31-46 |
| width_m | 46.23 | 38.00 | 35-48 |
| stretch_m | 20.59 (outside) | 17.26 (outside) | 7-16 |
| nearest_mate_mean_m | 12.59 | 10.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.59 | 5.30 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 21 / 3 | 11 / 10 | 13 / 13 |
| aerial.headers_clear | 1 / 0 | 0 / 1 | 2 / 0 |
| aerial.headers_pass | 19 / 3 | 11 / 9 | 11 / 8 |
| aerial.headers_shot | 1 / 0 | 0 / 0 | 0 / 5 |
| aerial.jumps_gk | 4 / 16 | 3 / 7 | 6 / 5 |
| aerial.jumps_outfield | 42 / 19 | 41 / 28 | 41 / 24 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.18 / 0.18 | 0.01 / 0.01 | 0.23 / 0.23 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.00 / 0.00 | 0.01 / 0.01 |
| collision.any.events_per_min | 2.89 / 2.89 | 0.80 / 0.80 | 1.30 / 1.30 |
| collision.any.stuck_mean_ticks | 37.25 / 37.25 | 17.67 / 17.67 | 32.25 / 32.25 |
| collision.any.stuck_pairs | 12 / 12 | 3 / 3 | 4 / 4 |
| collision.any.ticks_gt1cm_per_min | 14.94 / 14.94 | 0.10 / 0.10 | 1.10 / 1.10 |
| collision.any.ticks_per_min | 49.39 / 49.39 | 7 / 7 | 14.70 / 14.70 |
| collision.correction_vel_corrected_p50_mps | 0.64 / 0.90 | 0.45 / 0.70 | 0.50 / 0.47 |
| collision.correction_vel_corrected_p99_mps | 5.60 / 11.30 | 12.30 / 12.21 | 12.30 / 11.42 |
| collision.correction_vel_corrected_pct | 0.08 / 0.09 | 0.03 / 0.05 | 0.04 / 0.04 |
| collision.correction_vel_max_mps | 12.45 / 14.04 | 13.92 / 13.05 | 13.71 / 12.84 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 / 0.07 | 0.02 / 0.03 | 0.02 / 0.02 |
| collision.opponent.depth_max_m | 0.18 / 0.18 | 0.01 / 0.01 | 0.23 / 0.23 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.00 / 0.00 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 2.89 / 2.89 | 0.80 / 0.80 | 1.30 / 1.30 |
| collision.opponent.stuck_mean_ticks | 37.25 / 37.25 | 17.67 / 17.67 | 32.25 / 32.25 |
| collision.opponent.stuck_pairs | 12 / 12 | 3 / 3 | 4 / 4 |
| collision.opponent.ticks_gt1cm_per_min | 14.94 / 14.94 | 0.10 / 0.10 | 1.10 / 1.10 |
| collision.opponent.ticks_per_min | 49.39 / 49.39 | 7 / 7 | 14.70 / 14.70 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | NaN / NaN | 1 / 1 | 1 / 1 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 1001.8 / 1001.8 | 389 / 389 | 501 / 501 |
| collisions.depth.max_cm | 18.24 / 18.24 | 1.20 / 1.20 | 22.94 / 22.94 |
| collisions.depth.mean_cm | 0.80 / 0.80 | 0.43 / 0.43 | 0.75 / 0.75 |
| collisions.depth.onset_closing_speed_deep_mean_mps | -0.96 / -0.96 | NaN / NaN | 1.63 / 1.63 |
| collisions.depth.onset_closing_speed_mean_mps | 3.18 / 3.18 | 4.73 / 4.73 | 3.01 / 3.01 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 3.49 / 3.49 | 4.73 / 4.73 | 3.26 / 3.26 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 1.99 / 1.99 | 0 / 0 | 1 / 1 |
| collisions.depth.running_ticks_gt5cm_per_10min | 1.99 / 1.99 | 0 / 0 | 2 / 2 |
| collisions.depth.ticks_gt10cm_per_10min | 1.99 / 1.99 | 0 / 0 | 1 / 1 |
| collisions.depth.ticks_gt5cm_per_10min | 1.99 / 1.99 | 0 / 0 | 2 / 2 |
| coord.cruise_over72_pct | 43.54 / 42.30 | 41.15 / 41.27 | 40.36 / 40.00 |
| coord.dual_chaser_pct_of_loose | 10.97 / 14.47 | 14.59 / 13.65 | 14.38 / 12.33 |
| coord.dual_chaser_ticks_per_min | 256.1 / 337.9 | 343.8 / 321.7 | 357.9 / 306.9 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0.13 / 0 | 1.86 / 0.10 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0.60 / 0 | 9 / 0.60 |
| coord.mark_steal_per_defender_min | 0.14 / 0.14 | 0.08 / 0.09 | 0 / 0.11 |
| coord.max_simultaneous_chasers | 4 / 4 | 3 / 4 | 4 / 4 |
| gk.catch_share_pct | NaN / 68.42 | 50 / 81.82 | 50 / 87.50 |
| gk.catches | 0 / 13 | 1 / 9 | 2 / 7 |
| gk.claims_non_save | 6 / 1 | 6 / 1 | 12 / 1 |
| gk.dive.count | 4 / 20 | 3 / 9 | 6 / 6 |
| gk.dive.down_max_ticks | 39 / 58 | 51 / 40 | 41 / 47 |
| gk.dive.down_mean_ticks | 34.75 / 28.60 | 51 / 25.78 | 28.50 / 31.67 |
| gk.dive.duration_max_ticks | 55 / 93 | 76 / 56 | 57 / 72 |
| gk.dive.duration_mean_ticks | 46.75 / 38.35 | 76 / 32.89 | 37.83 / 43.83 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 1 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 5 | 0 / 11.11 | 0 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 48.80 / 168.3 | 57 / 87 | 86 / 51 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 48.80 / 174.3 | 57 / 89 | 88 / 52 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 0 / 30.87 | 0 / 24 | 12 / 1 |
| gk.dive.live_ball_down_ticks | 49 / 206 | 57 / 113 | 100 / 53 |
| gk.dive.live_ball_down_ticks_per_10min | 48.80 / 205.1 | 57 / 113 | 100 / 53 |
| gk.dive.per_10min | 3.98 / 19.92 | 3 / 9 | 6 / 6 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 91.75 / 76.75 | 148 / 67.33 | 66.33 / 86.17 |
| gk.excursion_mean_s | 1.38 / 1.41 | 1.53 / 1.58 | 0.89 / 1.44 |
| gk.excursions_gt1s_per_10min | 1.99 / 8.96 | 2 / 6 | 3 / 3 |
| gk.gathers | 6 / 14 | 7 / 10 | 14 / 8 |
| gk.goals_conceded | 3 / 2 | 2 / 1 | 2 / 0 |
| gk.goals_conceded_gk_gt3m_off_line | 3 / 2 | 2 / 0 | 1 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 3.49 / 4.96 | 3.47 / 2.03 | 2.71 / 0 |
| gk.line_dist_max_m | 9.75 / 7.27 | 10.80 / 7.45 | 8.14 / 7.27 |
| gk.line_dist_mean_m | 4.50 / 4.38 | 4.39 / 4.47 | 4.16 / 4.51 |
| gk.parries | 0 / 6 | 1 / 2 | 2 / 1 |
| gk.parry_central_rest_pct | NaN / 0 | 0 / 50 | 0 / 0 |
| gk.pct_outside_6yd | 0.46 / 2.58 | 0.77 / 1.84 | 0.89 / 1.20 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 2 / 11 | 2 / 7 | 6 / 4 |
| gk.rush_per_10min | 1.99 / 10.95 | 2 / 7 | 6 / 4 |
| gk.saves | 0 / 19 | 2 / 11 | 4 / 8 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 2 / 3 | 1 / 2 | 0 / 2 |
| match.offsides | 0 / 1 | 0 / 0 | 0 / 0 |
| match.passes_completed_pct | 80.95 / 76.32 | 79.25 / 76.81 | 78.24 / 75 |
| match.possession_pct | 60.13 / 39.87 | 62.14 / 37.86 | 56.56 / 43.44 |
| match.shots | 34 / 5 | 15 / 4 | 10 / 10 |
| match.shots_on_target | 20 / 3 | 12 / 4 | 7 / 7 |
| move.accel_from_pos_mean_mps2 | 10.10 / 10.49 | 9.88 / 10.22 | 10.48 / 10.54 |
| move.accel_gt10_pct | 47.00 / 51.62 | 45.87 / 50.06 | 49.14 / 51.88 |
| move.accel_mean_mps2 | 10.09 / 10.45 | 9.86 / 10.21 | 10.47 / 10.52 |
| move.class_time_pct.0 | 7.71 / 5.43 | 7.81 / 5.14 | 7.76 / 5.01 |
| move.class_time_pct.1 | 3.34 / 3.63 | 3.65 / 3.88 | 3.25 / 4.12 |
| move.class_time_pct.2 | 67.33 / 75.93 | 64.95 / 74.78 | 66.47 / 73.45 |
| move.class_time_pct.3 | 21.62 / 15.00 | 23.58 / 16.21 | 22.52 / 17.42 |
| move.dspeed_max_mps_per_tick | 3.84 / 6.22 | 3.88 / 4.77 | 4.43 / 4.88 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.22 / 3.21 | 3.24 / 3.20 | 3.27 / 3.23 |
| move.heading_change_pct.0_10 | 99.58 / 99.67 | 99.60 / 99.69 | 99.57 / 99.67 |
| move.heading_change_pct.10_45 | 0.40 / 0.31 | 0.39 / 0.29 | 0.42 / 0.31 |
| move.heading_change_pct.45_90 | 0.02 / 0.02 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0.00 / 0.00 | 0 / 0 | 0.00 / 0 |
| move.heading_sign_flips_per_player_min | 17.28 / 10.12 | 15.37 / 9.70 | 16.67 / 10.86 |
| move.lateral_accel_mean_mps2 | 7.37 / 7.83 | 7.21 / 7.73 | 7.43 / 7.98 |
| move.reversals_per_player_min | 0.02 / 0.01 | 0 / 0 | 0.04 / 0 |
| move.side_flips_by_class.0_per_player_min | 307.6 / 95.40 | 286.5 / 93.29 | 322.3 / 95.47 |
| move.side_flips_by_class.0_share_pct | 57.59 / 22.94 | 56.07 / 22.60 | 57.71 / 20.20 |
| move.side_flips_by_class.1_per_player_min | 123.3 / 38.42 | 117.3 / 37.31 | 119.0 / 37.14 |
| move.side_flips_by_class.1_share_pct | 9.98 / 6.17 | 10.74 / 6.82 | 8.92 / 6.45 |
| move.side_flips_by_class.2_per_player_min | 14.28 / 16.62 | 15.00 / 15.60 | 15.47 / 18.06 |
| move.side_flips_by_class.2_share_pct | 23.33 / 55.85 | 24.41 / 54.97 | 23.71 / 55.99 |
| move.side_flips_by_class.3_per_player_min | 17.35 / 22.65 | 14.85 / 20.43 | 18.59 / 23.60 |
| move.side_flips_by_class.3_share_pct | 9.10 / 15.04 | 8.78 / 15.61 | 9.65 / 17.36 |
| move.side_flips_cause.desired_per_player_min | 28.32 / 6.08 | 27.96 / 5.61 | 29.87 / 5.92 |
| move.side_flips_cause.filter_per_player_min | 10.35 / 13.91 | 9.84 / 13.47 | 11.38 / 15.46 |
| move.side_flips_cause.limiter_per_player_min | 1.79 / 1.49 | 1.31 / 1.08 | 1.41 / 1.26 |
| move.side_flips_cause.sampler_per_player_min | 0.74 / 1.12 | 0.79 / 1.05 | 0.69 / 1.06 |
| move.side_flips_per_player_min | 41.21 / 22.60 | 39.91 / 21.21 | 43.36 / 23.69 |
| move.side_flips_schmitt_per_player_min | 31.62 / 33.78 | 30.98 / 32.72 | 33.15 / 34.45 |
| move.side_flips_speed_ge3_per_player_min | 49.41 / 24.89 | 50.04 / 24.45 | 52.60 / 27.06 |
| move.side_flips_speed_lt3_per_player_min | 13.68 / 13.73 | 9.88 / 9.68 | 13.76 / 11.66 |
| move.speed_oscillation_pct | 3.19 / 3.25 | 3.22 / 3.30 | 3.33 / 3.20 |
| move.turn_rate_mean_deg_per_s | 86.20 / 91.54 | 84.73 / 89.48 | 88.99 / 93.81 |
| shape.attacking.anchor_dist_m.defender | 19.87 / 17.19 | 20.70 / 17.00 | 23.73 / 20.76 |
| shape.attacking.anchor_dist_m.forward | 22.36 / 21.56 | 23.45 / 21.81 | 24.80 / 18.71 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.29 / 2.34 | 2.40 / 2.28 | 2.39 / 2.26 |
| shape.attacking.anchor_dist_m.midfielder | 15.85 / 18.93 | 20.67 / 19.53 | 19.45 / 18.74 |
| shape.attacking.anchor_dist_shape_m.defender | 15.79 / 14.59 | 18.35 / 12.85 | 21.95 / 14.12 |
| shape.attacking.anchor_dist_shape_m.forward | 18.28 / 14.38 | 19.52 / 17.03 | 20.32 / 15.94 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.57 / 11.46 | 16.51 / 12.75 | 13.81 / 11.60 |
| shape.attacking.bbox_area_m2 | 2167.8 / 2052.3 | 2257.6 / 2066.4 | 2219.5 / 2202.7 |
| shape.attacking.bbox_depth_m | 46.82 / 44.29 | 47.19 / 43.34 | 46.67 / 46.33 |
| shape.attacking.bbox_width_m | 45.46 / 44.84 | 46.83 / 46.76 | 46.50 / 47.01 |
| shape.attacking.length_m | 46.82 / 44.29 | 47.19 / 43.34 | 46.67 / 46.33 |
| shape.attacking.nearest_mate_mean_m | 12.61 / 12.26 | 12.91 / 12.32 | 12.84 / 12.58 |
| shape.attacking.nearest_mate_p10_m | 6.21 / 5.01 | 6.40 / 4.73 | 5.95 / 5.21 |
| shape.attacking.pct_of_open_play | 60.10 / 39.90 | 63.33 / 36.67 | 63.03 / 36.97 |
| shape.attacking.stretch_m | 20.50 / 20.16 | 20.95 / 20.26 | 20.68 / 20.98 |
| shape.attacking.width_m | 45.46 / 44.84 | 46.83 / 46.76 | 46.50 / 47.01 |
| shape.defending.anchor_dist_m.defender | 21.18 / 17.64 | 21.34 / 19.75 | 22.37 / 21.69 |
| shape.defending.anchor_dist_m.forward | 21.42 / 23.27 | 22.81 / 22.51 | 24.70 / 22.42 |
| shape.defending.anchor_dist_m.goalkeeper | 2.50 / 2.60 | 2.60 / 2.54 | 2.61 / 2.49 |
| shape.defending.anchor_dist_m.midfielder | 15.33 / 16.93 | 18.99 / 17.76 | 17.29 / 17.69 |
| shape.defending.anchor_dist_shape_m.defender | 16.21 / 15.67 | 18.53 / 16.23 | 21.04 / 17.20 |
| shape.defending.anchor_dist_shape_m.forward | 17.50 / 17.80 | 19.06 / 19.25 | 19.97 / 20.28 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.90 / 10.80 | 14.28 / 12.18 | 12.33 / 11.65 |
| shape.defending.bbox_area_m2 | 1924.5 / 1479.0 | 1753.3 / 1466.1 | 1606.8 / 1348.2 |
| shape.defending.bbox_depth_m | 46.60 / 37.73 | 43.26 / 38.97 | 41.51 / 36.74 |
| shape.defending.bbox_width_m | 40.57 / 37.45 | 39.68 / 36.58 | 38.31 / 35.43 |
| shape.defending.length_m | 46.60 / 37.73 | 43.26 / 38.97 | 41.51 / 36.74 |
| shape.defending.line_x_std_m | 8.60 / 4.83 | 7.27 / 5.10 | 5.84 / 4.36 |
| shape.defending.line_x_variance_m2 | 120.8 / 42.66 | 84.11 / 48.44 | 57.20 / 37.96 |
| shape.defending.nearest_mate_mean_m | 11.98 / 10.40 | 10.96 / 10.11 | 10.47 / 9.72 |
| shape.defending.nearest_mate_p10_m | 6.47 / 4.73 | 5.95 / 4.65 | 5.36 / 4.65 |
| shape.defending.pct_of_open_play | 39.90 / 60.10 | 36.67 / 63.33 | 36.97 / 63.03 |
| shape.defending.pct_outfield_behind_ball | 77.29 / 72.00 | 71.66 / 76.31 | 68.93 / 81.79 |
| shape.defending.stretch_m | 19.33 / 16.34 | 18.31 / 16.20 | 17.74 / 15.62 |
| shape.defending.swarm2_pct | 0.28 / 0.08 | 1.36 / 0 | 2.13 / 0.24 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 1.37 / 0 |
| shape.defending.width_m | 40.57 / 37.45 | 39.68 / 36.58 | 38.31 / 35.43 |
| support.carrier_pct_of_open_play | 18.87 / 10.83 | 15.19 / 11.01 | 15.29 / 11.65 |
| support.cluster_pct | 4.66 / 10.65 | 4.66 / 13.30 | 6.34 / 15.92 |
| support.depth_m | 45.15 / 42.93 | 44.11 / 41.25 | 43.71 / 44.08 |
| support.forward_options_mean | 0.68 / 0.54 | 0.84 / 0.53 | 0.97 / 0.43 |
| support.nearest_option_dist_m | 14.23 / 11.55 | 12.66 / 11.63 | 12.35 / 12.28 |
| support.open_options_mean | 3.13 / 2.24 | 3.37 / 2.18 | 3.84 / 1.63 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 70.80 / 51.22 | 78.05 / 43.66 | 69.44 / 45.71 |
| support.passes_completed_tracked | 113 / 82 | 123 / 71 | 144 / 70 |
| support.release_pass_completed_pct | NaN / 100 | 50 / NaN | NaN / 0 |
| support.releases_per_10min | 0 / 1.00 | 2 / 0 | 0 / 3 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 5.98 / 2.99 | 6 / 1 | 5 / 3 |
| support.ticks_with_le1_option_pct | 28.25 / 47.98 | 22.48 / 47.72 | 18.46 / 56.09 |
| support.width_m | 43.26 / 44.36 | 44.27 / 46.01 | 44.48 / 47.50 |
| trans.count_per_10min | 29.88 / 34.85 | 26 / 33 | 25 / 33 |
| trans.counterpress_pct | 73.33 / 37.14 | 61.54 / 39.39 | 52 / 42.42 |
| trans.forward_recovery_speed_mps_0_5s | 7.03 / 6.84 | 7.31 / 7.15 | 7.17 / 7.18 |
| trans.forward_sprint_share_0_5s | 66.84 / 65.08 | 72.39 / 70.89 | 70.24 / 69.72 |
| trans.forward_sprint_share_0_5s_7mps | 57.91 / 53.35 | 63.15 / 59.35 | 58.68 / 59.61 |
| trans.forwards_staying_high_mean | 0.67 / 0.71 | 1 / 1.46 | 1.25 / 1.36 |
| trans.in_shape_at_turnover_pct | 82.61 / 45.83 | 80 / 46.15 | 78.95 / 66.67 |
| trans.mid_recovery_speed_mps_0_5s | 6.00 / 6.37 | 6.64 / 6.60 | 6.35 / 6.69 |
| trans.mid_sprint_share_0_5s | 52.27 / 59.60 | 63.04 / 62.31 | 57.34 / 64.71 |
| trans.mid_sprint_share_0_5s_7mps | 40.71 / 45.74 | 51.71 / 50.20 | 45.79 / 51.90 |
| trans.outfield_stamina_end_permille | 903.8 / 891.6 | 920.5 / 890.3 | 930.7 / 911.2 |
| trans.pct_outfield_behind_ball_at_3s | 82.86 / 72.40 | 77.14 / 71.50 | 67.50 / 74.21 |
| trans.pct_outfield_behind_ball_at_6s | 86.67 / 83.57 | 88.33 / 75.38 | 83.75 / 76.36 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 23.33 / 31.43 | 23.08 / 21.21 | 24 / 27.27 |
| trans.time_to_shape_s | 0.35 / 1.12 | 0.58 / 0.88 | 0.76 / 0.74 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 23.33 / 40 | 26.92 / 36.36 | 24 / 30.30 |
| trans.time_to_shape_static_s | 0.36 / 0.78 | 0.28 / 0.42 | 0.63 / 0.69 |

GK scenario field: not present in the public state.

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
- **coord.cruise_over72_pct**: Over outfielder-ticks of eligible players (not the ball carrier, more than 8 m from the ball, and not one of the side's two outfielders closest to the ball, ties by slot): % with speed > 0.72 * top speed. Top speed approximates the sim's step_all_players at full stamina with full sprint throttle and no carrier/jockey/direction penalty: (5.45 + 0.026 * pace) m/s * 1.205 (5v5) or * 1.220 (11v11); stamina, the facing-alignment scale and run boosts are ignored, so a tired player's real top speed is lower than assumed (the metric is a lower bound on violations).
- **coord.dual_chaser_ticks_per_min / dual_chaser_pct_of_loose**: Open-play ticks with ball.owner == None (includes passes and shots in flight) on which >= 2 of this side's on-pitch players (GK included) are within 8 m of the ball (xy) and closing on it at > 1.5 m/s (vel . unit(ball - pos)); per open-play minute, and as % of loose-ball ticks.
- **coord.engagers3_ticks_per_min / engagers3_pct_of_carrier_ticks**: Open-play ticks where the opponent owns the ball and >= 3 of this side's outfielders are within 2.5 m of the carrier; per open-play minute, and as % of ticks with an opposing carrier (same denominator as swarm3_pct).
- **coord.mark_steal_per_defender_min**: Round 4 (area T). Changes of a defender's mark target (TeamAiMemory::mark_of goes from opponent A to a different opponent B, both not AI_NONE) while A is still within 1.35 x the marking zone (9 m in 11v11, 7 m in 5v5) of the defender's position, per defender-minute; defender-minutes count on-pitch outfielder ticks of open play while the opponent owns the ball. The FIFA 12 'steal' failure mode.
- **coord.max_simultaneous_chasers**: Maximum number of this side's players meeting the chaser condition on one loose-ball tick.
- **final_hashes**: MatchSimulation::state_hash() after the final tick, one per seed, hex. Identical hashes on a rerun prove determinism; any sim change will change them.
- **general.autopilot**: Round 4. --home-controller / --away-controller autopilot sets that side to SideController::Human and, before every tick, feeds it psfc_sim::ai::suggest_cpu_input(sim.state(), side, difficulty) (the side-effect-free CPU input, computed from the state after the previous tick, i.e. one tick of input latency; the other side's frame is idle and ignored). This drives the human-side paths (auto-switch, controlled player, teammate contain) that CPU-vs-CPU never runs. Config ids/labels name such a side 'autopilot-<difficulty>'; CPU-only ids are unchanged. Final hashes are deterministic: the unit test autopilot_match_is_deterministic runs the same autopilot config twice and asserts identical state_hash.
- **general.means**: mean_home / mean_away are means over seeds; mean_teams is the mean of mean_home and mean_away (for *_max keys this is a mean of per-match maxima).
- **general.phase**: Per side and open-play tick: 'attacking' if ball.owner is that side, else (ball loose) if ball.last_touch_team is that side; 'defending' if the owner / last toucher is the opponent; ticks with no owner and no last touch are excluded from phase metrics.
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
- **gk.line_dist_at_conceded_shot_mean_m**: Mean GK line distance at the attributed shot tick over conceded goals with a shot found.
- **gk.line_dist_mean_m / gk.line_dist_max_m**: GK distance |gk.x - own_goal_x| in metres over open-play ticks (mean / max).
- **gk.parry_central_rest_pct**: % of this keeper's parries (Save events classified as parry, including blocks off his body on the ground) whose ball comes to rest in the central channel, or goes in: the ball is followed from the save until it is owned, touched by anyone, slower than 1 m/s, out of open play or 240 ticks old; central = a goal conceded meanwhile, or at that moment within 6 m of the goal line and between the posts. Omitted without parries. Report target <= 15 %.
- **gk.pct_outside_6yd**: % of open-play ticks where the GK (slot 0) is outside the goal area: depth from own goal line > 5.5 m OR |y| > goal_width/2 + 5.5 m. Same FIFA goal-area geometry for 5v5 and 11v11 (MatchFormat has no goal-area field).
- **gk.pct_outside_box**: % of open-play ticks where the GK is outside the penalty area: depth > penalty_box_depth OR |y| > penalty_box_width/2 (from MatchFormat).
- **gk.rebound_goals_conceded**: Round-5 fix. Goals conceded within 120 ticks (2 s) of this side's keeper's own parry or tip-over (MatchEventType::Save not classified as a catch): the rebound the keeper could not get up for.
- **gk.rush_count / gk.rush_per_10min**: Rush event = open-play tick where the GK was inside the goal area on the previous open-play tick, is outside it now, and dot(gk.vel, ball.xy - gk.pos) > 0 (moving toward the ball). Per 10 min = count * 10 / open-play minutes.
- **gk.saves**: PlayerMatchStats.saves of the GK slot's footballer.
- **gk.scenario_switches_per_10min / gk.scenario_distinct_values**: Only present when a GK scenario field exists in the public state: the first serde key of the GK PlayerState (then of MatchState; per-side arrays indexed by side) containing 'scenario', 'gk_mode', 'keeper_mode' or equal to 'gk_state'. Switches = open-play ticks where the serialized value differs from the previous sample (MatchState fields are sampled every 30 ticks). seed reports also list ticks per value.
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
- **shape.<phase>.anchor_dist_m.<role>**: Mean distance in metres between each player and psfc_sim::ai::world_anchor_for_player(state, side, idx, 0) (static formation slot, no shift) by PlayerRole.
- **shape.<phase>.anchor_dist_shape_m.<role>**: Same for outfielders after subtracting the outfield block's mean x-offset from anchors on that tick: measures loss of shape independent of the whole team pushing up / dropping as a unit.
- **shape.<phase>.bbox_area_m2 / bbox_depth_m / bbox_width_m**: Axis-aligned bounding box of on-pitch outfielders (GK excluded): depth = x-extent, width = y-extent, area = depth * width.
- **shape.<phase>.length_m / width_m / stretch_m**: Round 3 team shape over on-pitch outfielders (GK excluded): length = x extent, width = y extent (same numbers as bbox_depth_m / bbox_width_m, named after the literature), stretch index = mean distance of outfielders to their centroid. Phase attacking = in possession, defending = out of possession (general.phase). Peer-reviewed 11v11 envelope: length 31-46 m, width 35-48 m, stretch 7-16 m; there is no published 5v5 envelope.
- **shape.<phase>.nearest_mate_mean_m / nearest_mate_p10_m**: For every on-pitch outfielder and tick of the phase, distance to the nearest other outfielder of the same side; mean and 10th percentile (nearest rank).
- **shape.<phase>.pct_of_open_play**: % of the side's open-play ticks classified in that phase.
- **shape.defending.line_x_variance_m2 / line_x_std_m**: Population variance (and std dev) of x of the back line while defending. Back line = outfielders with role Defender; if fewer than 2 (5v5 1-2-1 has one), the 2 outfielders with the deepest base_anchor_permille.x.
- **shape.defending.pct_outfield_behind_ball**: Mean % of the side's outfielders strictly goal-side of the ball ((x - ball.x) * attack_sign < 0) while defending.
- **shape.defending.swarm2_pct / swarm3_pct**: % of defending ticks where the opponent owns the ball (a carrier exists) with >= 2 (>= 3) of this side's outfielders within 1.6 m of the carrier.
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

