# Match analytics

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 5 | 6.33 | **0.79** | 0.79 | n/a |
| match.shots_on_target | 2.33 | 3.33 | **0.70** | 0.70 | n/a |
| match.goals | 1.33 | 1.67 | **0.80** | 0.80 | n/a |
| shot.xg | 1.54 | 1.75 | **0.88** | 0.88 | n/a |
| match.possession_pct | 52.37 | 47.63 | **1.10** | 1.10 | n/a |
| def.tackles_won_per_10min | 8.67 | 5.67 | **1.53** | 1.53 | n/a |
| ref.fouls_per_10min | 1.67 | 1 | **1.67** | 1.67 | n/a |
| def.interceptions_per_10min | 34.67 | 36.67 | **0.95** | 0.95 | n/a |
| contact.initiated_per_10min | 55 | 60 | **0.92** | 0.92 | n/a |
| contact.carrier_episodes_per_10min | 12.67 | 11.67 | **1.09** | 1.09 | n/a |
| contact.controlled_player_episodes_per_10min | 85.67 | 85.33 | **1.00** | 1.00 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 4.67 | 10 | **0.47** | 0.47 | n/a |
| match.shots_on_target | 2 | 5.33 | **0.38** | 0.38 | n/a |
| match.goals | 0.67 | 2.33 | **0.29** | 0.29 | n/a |
| shot.xg | 0.93 | 2.31 | **0.40** | 0.40 | n/a |
| match.possession_pct | 48.75 | 51.25 | **0.95** | 0.95 | n/a |
| def.tackles_won_per_10min | 20.33 | 31 | **0.66** | 0.66 | n/a |
| ref.fouls_per_10min | 0.67 | 1 | **0.67** | 0.67 | n/a |
| def.interceptions_per_10min | 22.67 | 15.33 | **1.48** | 1.48 | n/a |
| contact.initiated_per_10min | 59.67 | 61.67 | **0.97** | 0.97 | n/a |
| contact.carrier_episodes_per_10min | 23.33 | 21 | **1.11** | 1.11 | n/a |
| contact.controlled_player_episodes_per_10min | 75 | 77 | **0.97** | 0.97 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 9.33 / 10.33 | 70.51 **high** / 55.74 **high** | 0.33 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 88.31 / 86.93 |
| 5v5_professional_vs_professional_10min_3x1 | 11.33 / 13.67 **high** | 55.56 **high** / 49.07 | 0.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 88.55 / 88.48 |
| 11v11_professional_vs_professional_10min_3x1 | 5.67 / 5 | 66.67 **high** / 33.33 **low** | 2.67 **high** / 1.33 | 0.67 **high** / 0 **low** | 0 / 0 | 74.02 **low** / 75.17 **low** |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 4.67 **low** / 10 | 40 / 52.22 **high** | 0.67 / 1 | 0 **low** / 0.33 | 0 / 0 | 88.53 / 85.52 |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 5 / 6.33 | 49.44 / 63.49 **high** | 1.67 / 1 | 0 **low** / 0.33 | 0 / 0 | 73.91 **low** / 74.36 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `861f05e58a58b340` | |
| 2 | `de2bdaba86ea0e2e` | |
| 3 | `e4d79f97d720c35c` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.94, shots_total = 19.67, ticks_simulated = 38343

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.33 | **0.83** |
| goals | 2.33 | 3 | **2.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 88.25 | 86.82 | **87.54** |
| possession_pct | 48.09 | 51.91 | **50** |
| shots | 9.33 | 10.33 | **9.83** |
| shots_on_target | 6.33 | 5.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.33 | 10.33 | **9.83** |
| goals_per_shot | 0.29 | 0.29 | **0.29** |
| mean_distance_m | 10.10 | 10.80 | **10.45** |
| outside_box_pct | 35.04 | 48.52 | **41.78** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 9.33 | 10.33 | **9.83** |
| sot_pct | 70.51 | 55.74 | **63.13** |
| xg | 2.21 | 2.26 | **2.24** |
| xg_per_10min | 2.21 | 2.26 | **2.24** |
| xg_per_shot | 0.25 | 0.22 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 218.3 | 216.9 | **217.6** |
| clearances_per_10min | 1.33 | 2.33 | **1.83** |
| completion.ground_pct | 92.97 | 90.81 | **91.89** |
| completion.lofted_pct | 52.22 | 46.23 | **49.23** |
| completion.switch_pct | 58.33 | 25 | **41.67** |
| completion.through_pct | 84.10 | 83.29 | **83.70** |
| completion_pct | 88.31 | 86.93 | **87.62** |
| forward_share_pct | 51.69 | 50.73 | **51.21** |
| ground_share_pct | 56.84 | 63.60 | **60.22** |
| intercepted_pct | 9.11 | 9.84 | **9.47** |
| lofted_share_pct | 2.44 | 3.23 | **2.83** |
| mean_length_m | 12.30 | 12.10 | **12.20** |
| restart_passes_per_10min | 10.66 | 9.66 | **10.16** |
| switch_share_pct | 1.09 | 0.93 | **1.01** |
| through_share_pct | 40.73 | 33.17 | **36.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.66 | 16.99 | **16.83** |
| interceptions_per_10min | 21.33 | 19.99 | **20.66** |
| tackle_attempts_per_10min | 39.65 | 42.31 | **40.98** |
| tackle_success_pct | 67.74 | 63.82 | **65.78** |
| tackles_won_per_10min | 26.99 | 27.32 | **27.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.28 | **0.29** |
| closing_down_median_s | 0.05 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 46.60 | 48.13 | **47.37** |
| pressure_share_pct | 30.94 | 31.25 | **31.09** |
| receptions_per_10min | 244.2 | 245.2 | **244.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.08 | 6.39 | **6.24** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 11.33 | 12.33 | **11.83** |
| shot_pct_of_high_turnovers | 20.61 | 26.75 | **23.68** |
| shots_within_10s_per_10min | 3.00 | 3.33 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1.33 | **0.83** |
| fouls.challenge_per_10min | 0 | 1.00 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.33 | **0.83** |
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
| carrier_episodes_per_10min | 22.66 | 23.66 | **23.16** |
| controlled_player_episodes_per_10min | 87.29 | 81.63 | **84.46** |
| episodes_per_10min | 128.6 | 128.6 | **128.6** |
| initiated_per_10min | 62.97 | 65.64 | **64.31** |
| off_ball_episodes_per_10min | 82.30 | 82.30 | **82.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.11 | 54.29 | **45.20** |
| catches | 1.67 | 2 | **1.83** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 6.33 | 5 | **5.67** |
| dive.down_max_ticks | 46.67 | 46.33 | **46.50** |
| dive.down_mean_ticks | 21.93 | 24.26 | **23.10** |
| dive.duration_max_ticks | 69 | 67.33 | **68.17** |
| dive.duration_mean_ticks | 37.18 | 34.64 | **35.91** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 9.52 | 16.67 | **13.10** |
| dive.live_ball_down.airborne_ticks_per_10min | 73.31 | 68.31 | **70.81** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.31 | 70.64 | **77.47** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 15.66 | **11.49** |
| dive.live_ball_down_ticks | 91.67 | 86.33 | **89** |
| dive.live_ball_down_ticks_per_10min | 91.64 | 86.29 | **88.97** |
| dive.per_10min | 6.33 | 5.00 | **5.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.19 | 71.09 | **72.64** |
| excursion_mean_s | 0.33 | 0.22 | **0.28** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 3 | 2.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2 | 1.56 | **1.78** |
| hands.hold_mean_s | 1.68 | 1.26 | **1.47** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.31 | 2.90 | **3.10** |
| line_dist_max_m | 5.59 | 5.82 | **5.71** |
| line_dist_mean_m | 3.12 | 3.12 | **3.12** |
| parries | 2.67 | 2.67 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.06 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 4.67 | 4.67 | **4.67** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.71 | 8.74 | **8.73** |
| attacking.anchor_dist_m.forward | 12.10 | 12.86 | **12.48** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.19 | 16.97 | **16.58** |
| attacking.anchor_dist_shape_m.defender | 5.35 | 5.46 | **5.40** |
| attacking.anchor_dist_shape_m.forward | 9.49 | 10.15 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 11.10 | 11.70 | **11.40** |
| attacking.bbox_area_m2 | 315.2 | 315.5 | **315.4** |
| attacking.bbox_depth_m | 19.09 | 18.75 | **18.92** |
| attacking.bbox_width_m | 16.07 | 16.36 | **16.21** |
| attacking.length_m | 19.09 | 18.75 | **18.92** |
| attacking.nearest_mate_mean_m | 10.36 | 10.31 | **10.33** |
| attacking.nearest_mate_p10_m | 4.08 | 3.94 | **4.01** |
| attacking.pct_of_open_play | 49.49 | 50.51 | **50** |
| attacking.stretch_m | 9.22 | 9.19 | **9.20** |
| attacking.width_m | 16.07 | 16.36 | **16.21** |
| defending.anchor_dist_m.defender | 7.86 | 7.48 | **7.67** |
| defending.anchor_dist_m.forward | 14.95 | 14.79 | **14.87** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.25 | 16.05 | **15.65** |
| defending.anchor_dist_shape_m.defender | 8.00 | 7.68 | **7.84** |
| defending.anchor_dist_shape_m.forward | 9.58 | 9.29 | **9.43** |
| defending.anchor_dist_shape_m.midfielder | 10.30 | 11.34 | **10.82** |
| defending.bbox_area_m2 | 244.9 | 247.5 | **246.2** |
| defending.bbox_depth_m | 15.03 | 15.58 | **15.30** |
| defending.bbox_width_m | 15.69 | 15.20 | **15.44** |
| defending.length_m | 15.03 | 15.58 | **15.30** |
| defending.line_x_std_m | 4.36 | 4.61 | **4.49** |
| defending.line_x_variance_m2 | 29.38 | 32.53 | **30.96** |
| defending.nearest_mate_mean_m | 9.28 | 9.26 | **9.27** |
| defending.nearest_mate_p10_m | 4.06 | 3.87 | **3.97** |
| defending.pct_of_open_play | 50.51 | 49.49 | **50** |
| defending.pct_outfield_behind_ball | 66.09 | 65.92 | **66.00** |
| defending.stretch_m | 7.94 | 7.99 | **7.96** |
| defending.swarm2_pct | 1.46 | 2.04 | **1.75** |
| defending.swarm3_pct | 0.01 | 0 | **0.00** |
| defending.width_m | 15.69 | 15.20 | **15.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.98 | 43.32 | **43.15** |
| counterpress_pct | 50.41 | 56.92 | **53.66** |
| forward_recovery_speed_mps_0_5s | 5.98 | 5.81 | **5.89** |
| forward_sprint_share_0_5s | 50.53 | 47.50 | **49.01** |
| forward_sprint_share_0_5s_7mps | 38.81 | 35.42 | **37.12** |
| forwards_staying_high_mean | 0.84 | 0.82 | **0.83** |
| in_shape_at_turnover_pct | 47.04 | 51.21 | **49.12** |
| mid_recovery_speed_mps_0_5s | 6.00 | 6.10 | **6.05** |
| mid_sprint_share_0_5s | 51.81 | 53.77 | **52.79** |
| mid_sprint_share_0_5s_7mps | 39.92 | 42.61 | **41.27** |
| outfield_stamina_end_permille | 967.8 | 979.8 | **973.8** |
| pct_outfield_behind_ball_at_3s | 67.15 | 61.82 | **64.49** |
| pct_outfield_behind_ball_at_6s | 64.80 | 62.60 | **63.70** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.54 | 12.46 | **15.50** |
| time_to_shape_s | 0.73 | 0.69 | **0.71** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.92 | 25.60 | **26.76** |
| time_to_shape_static_s | 0.90 | 0.78 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.36 | 23.10 | **22.23** |
| cluster_pct | 3.26 | 5.02 | **4.14** |
| depth_m | 19.33 | 18.98 | **19.16** |
| forward_options_mean | 0.23 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.55 | 12.31 | **12.43** |
| open_options_mean | 1.25 | 1.27 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.99 | 59.14 | **61.56** |
| passes_completed_tracked | 189.3 | 185.7 | **187.5** |
| release_pass_completed_pct | 68.14 | 68.56 | **68.35** |
| releases_per_10min | 42.65 | 35.32 | **38.99** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.00 | 5.33 | **6.16** |
| ticks_with_le1_option_pct | 56.99 | 57.42 | **57.21** |
| width_m | 16.16 | 16.14 | **16.15** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.40 | 13.56 | **13.48** |
| accel_gt10_pct | 50.61 | 50.98 | **50.80** |
| accel_mean_mps2 | 13.28 | 13.43 | **13.36** |
| class_time_pct.0 | 12.53 | 12.99 | **12.76** |
| class_time_pct.1 | 9.32 | 8.69 | **9.01** |
| class_time_pct.2 | 59.60 | 59.53 | **59.56** |
| class_time_pct.3 | 18.55 | 18.80 | **18.67** |
| dspeed_max_mps_per_tick | 6.55 | 6.47 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 4.67 | 4.78 | **4.72** |
| heading_change_pct.0_10 | 97.79 | 97.74 | **97.76** |
| heading_change_pct.10_45 | 2.20 | 2.25 | **2.23** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.96 | 16.06 | **16.01** |
| lateral_accel_mean_mps2 | 8.96 | 9.12 | **9.04** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 116.1 | 113.4 | **114.8** |
| side_flips_by_class.0_share_pct | 40.66 | 40.00 | **40.33** |
| side_flips_by_class.1_per_player_min | 34.16 | 35.73 | **34.95** |
| side_flips_by_class.1_share_pct | 8.89 | 8.44 | **8.67** |
| side_flips_by_class.2_per_player_min | 24.55 | 25.23 | **24.89** |
| side_flips_by_class.2_share_pct | 40.84 | 40.84 | **40.84** |
| side_flips_by_class.3_per_player_min | 18.54 | 21.05 | **19.80** |
| side_flips_by_class.3_share_pct | 9.61 | 10.71 | **10.16** |
| side_flips_cause.desired_per_player_min | 16.36 | 16.46 | **16.41** |
| side_flips_cause.filter_per_player_min | 15.73 | 16.49 | **16.11** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.38 | **1.32** |
| side_flips_cause.sampler_per_player_min | 2.43 | 2.47 | **2.45** |
| side_flips_per_player_min | 35.78 | 36.80 | **36.29** |
| side_flips_schmitt_per_player_min | 47.44 | 48.56 | **48.00** |
| side_flips_speed_ge3_per_player_min | 46.16 | 47.38 | **46.77** |
| side_flips_speed_lt3_per_player_min | 14.72 | 15.52 | **15.12** |
| speed_oscillation_pct | 5.38 | 5.42 | **5.40** |
| turn_rate_mean_deg_per_s | 116.5 | 118.3 | **117.4** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.86 | 13.00 | **12.93** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.40 | 14.07 | **14.23** |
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
| cruise_over72_pct | 30.39 | 31.02 | **30.71** |
| dual_chaser_pct_of_loose | 19.89 | 21.64 | **20.77** |
| dual_chaser_ticks_per_min | 391.5 | 425.8 | **408.6** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.10 | **0.12** |
| engagers3_ticks_per_min | 1.17 | 0.80 | **0.98** |
| mark_steal_per_defender_min | 0.03 | 0.04 | **0.04** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.67 | 3.67 | **3.17** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 0 | 1.33 | **0.67** |
| headers_shot | 2.33 | 2 | **2.17** |
| jumps_gk | 6 | 3.67 | **4.83** |
| jumps_outfield | 8.33 | 8.67 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.92 | 15.30 | 31-46 |
| width_m | 16.21 | 15.44 | 35-48 |
| stretch_m | 9.20 | 7.96 | 7-16 |
| nearest_mate_mean_m | 10.33 | 9.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.01 | 3.97 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d7da9aae7643b81a` | |
| 2 | `5ce3f8b3270c5f80` | |
| 3 | `b8f9dac6256a284a` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.16, shots_total = 25, ticks_simulated = 39087.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 3 | 4.67 | **3.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 88.88 | 88.42 | **88.65** |
| possession_pct | 48.05 | 51.95 | **50** |
| shots | 11.33 | 13.67 | **12.50** |
| shots_on_target | 6.33 | 6.67 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.33 | 13.67 | **12.50** |
| goals_per_shot | 0.27 | 0.33 | **0.30** |
| mean_distance_m | 9.82 | 9.58 | **9.70** |
| outside_box_pct | 32.22 | 35.37 | **33.80** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11.33 | 13.67 | **12.50** |
| sot_pct | 55.56 | 49.07 | **52.31** |
| xg | 2.83 | 3.39 | **3.11** |
| xg_per_10min | 2.83 | 3.39 | **3.11** |
| xg_per_shot | 0.25 | 0.25 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 199.3 | 199.6 | **199.5** |
| clearances_per_10min | 2.33 | 2.33 | **2.33** |
| completion.ground_pct | 94.27 | 90.84 | **92.56** |
| completion.lofted_pct | 51.39 | 66.67 | **59.03** |
| completion.switch_pct | 25 | 77.78 | **51.39** |
| completion.through_pct | 84.57 | 85.87 | **85.22** |
| completion_pct | 88.55 | 88.48 | **88.52** |
| forward_share_pct | 54.63 | 49.52 | **52.08** |
| ground_share_pct | 53.82 | 59.91 | **56.87** |
| intercepted_pct | 10.62 | 10.86 | **10.74** |
| lofted_share_pct | 3.11 | 2.32 | **2.71** |
| mean_length_m | 12.07 | 12.07 | **12.07** |
| restart_passes_per_10min | 11.33 | 10.33 | **10.83** |
| switch_share_pct | 1.06 | 1.34 | **1.20** |
| through_share_pct | 43.07 | 37.77 | **40.42** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 20.00 | **20.66** |
| interceptions_per_10min | 21.66 | 20.66 | **21.16** |
| tackle_attempts_per_10min | 30.99 | 29.99 | **30.49** |
| tackle_success_pct | 55.56 | 67.65 | **61.60** |
| tackles_won_per_10min | 17.00 | 20.33 | **18.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.34 | **0.29** |
| closing_down_median_s | 0.03 | 0.11 | **0.07** |
| closing_down_unpressed_pct | 44.29 | 42.82 | **43.55** |
| pressure_share_pct | 35.96 | 31.90 | **33.93** |
| receptions_per_10min | 227.0 | 225.6 | **226.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 13.25 | **9.40** |
| goals_within_10s_per_10min | 0.33 | 2.00 | **1.17** |
| high_turnovers_won_per_10min | 6.00 | 14.66 | **10.33** |
| shot_pct_of_high_turnovers | 48.15 | 25.78 | **36.97** |
| shots_within_10s_per_10min | 3.00 | 4.67 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 17.33 | 20.00 | **18.66** |
| controlled_player_episodes_per_10min | 69.66 | 69.99 | **69.82** |
| episodes_per_10min | 97.65 | 97.65 | **97.65** |
| initiated_per_10min | 51.99 | 45.66 | **48.83** |
| off_ball_episodes_per_10min | 60.33 | 60.33 | **60.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 20.83 | 40.32 | **30.58** |
| catches | 1.33 | 1.67 | **1.50** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 6 | **6.33** |
| dive.down_max_ticks | 30.67 | 41 | **35.83** |
| dive.down_mean_ticks | 13.87 | 19.43 | **16.65** |
| dive.duration_max_ticks | 49.67 | 60.33 | **55** |
| dive.duration_mean_ticks | 27.70 | 29.86 | **28.78** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.06 | 13.10 | **9.58** |
| dive.live_ball_down.airborne_ticks_per_10min | 91.66 | 82.98 | **87.32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 113.0 | 95.97 | **104.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 20.67 | 20.99 | **20.83** |
| dive.live_ball_down_ticks | 133.7 | 117 | **125.3** |
| dive.live_ball_down_ticks_per_10min | 133.7 | 117.0 | **125.3** |
| dive.per_10min | 6.67 | 6.00 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 47.41 | 57.57 | **52.49** |
| excursion_mean_s | 0.12 | 0.24 | **0.18** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.33 | 2 | **1.67** |
| goals_conceded | 4.67 | 3 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 2 | **1.83** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.25 | 2.19 | **1.72** |
| hands.hold_mean_s | 1.71 | 1.89 | **1.80** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.24 | 3.14 | **2.69** |
| line_dist_max_m | 5.38 | 5.69 | **5.53** |
| line_dist_mean_m | 3.08 | 3.13 | **3.10** |
| parries | 2 | 2.67 | **2.33** |
| parry_central_rest_pct | 0 | 6.67 | **3.33** |
| pct_outside_6yd | 0.04 | 0.04 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 5 | 5 | **5** |
| tips_over | 1.67 | 0.67 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.07 | 9.01 | **8.54** |
| attacking.anchor_dist_m.forward | 13.32 | 11.27 | **12.30** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.08 | **1.09** |
| attacking.anchor_dist_m.midfielder | 15.47 | 15.61 | **15.54** |
| attacking.anchor_dist_shape_m.defender | 5.08 | 4.69 | **4.89** |
| attacking.anchor_dist_shape_m.forward | 9.62 | 9.13 | **9.38** |
| attacking.anchor_dist_shape_m.midfielder | 10.22 | 9.67 | **9.94** |
| attacking.bbox_area_m2 | 330.8 | 352.2 | **341.5** |
| attacking.bbox_depth_m | 19.63 | 20.47 | **20.05** |
| attacking.bbox_width_m | 16.49 | 17.20 | **16.84** |
| attacking.length_m | 19.63 | 20.47 | **20.05** |
| attacking.nearest_mate_mean_m | 10.65 | 11.08 | **10.87** |
| attacking.nearest_mate_p10_m | 4.30 | 4.17 | **4.23** |
| attacking.pct_of_open_play | 48.50 | 51.50 | **50** |
| attacking.stretch_m | 9.46 | 9.93 | **9.69** |
| attacking.width_m | 16.49 | 17.20 | **16.84** |
| defending.anchor_dist_m.defender | 7.42 | 8.27 | **7.84** |
| defending.anchor_dist_m.forward | 15.85 | 14.00 | **14.93** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.28 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.67 | 14.45 | **14.56** |
| defending.anchor_dist_shape_m.defender | 7.26 | 7.28 | **7.27** |
| defending.anchor_dist_shape_m.forward | 9.11 | 9.16 | **9.13** |
| defending.anchor_dist_shape_m.midfielder | 9.06 | 8.92 | **8.99** |
| defending.bbox_area_m2 | 249.3 | 263.9 | **256.6** |
| defending.bbox_depth_m | 15.56 | 16.43 | **16.00** |
| defending.bbox_width_m | 15.60 | 15.88 | **15.74** |
| defending.length_m | 15.56 | 16.43 | **16.00** |
| defending.line_x_std_m | 4.52 | 5.01 | **4.76** |
| defending.line_x_variance_m2 | 29.03 | 36.22 | **32.62** |
| defending.nearest_mate_mean_m | 9.46 | 9.78 | **9.62** |
| defending.nearest_mate_p10_m | 4.59 | 4.79 | **4.69** |
| defending.pct_of_open_play | 51.50 | 48.50 | **50** |
| defending.pct_outfield_behind_ball | 60.20 | 64.08 | **62.14** |
| defending.stretch_m | 8.08 | 8.36 | **8.22** |
| defending.swarm2_pct | 0.09 | 0.25 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.60 | 15.88 | **15.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.66 | 37.99 | **38.83** |
| counterpress_pct | 44.49 | 51.35 | **47.92** |
| forward_recovery_speed_mps_0_5s | 5.95 | 5.81 | **5.88** |
| forward_sprint_share_0_5s | 50.80 | 47.58 | **49.19** |
| forward_sprint_share_0_5s_7mps | 39.23 | 35.70 | **37.47** |
| forwards_staying_high_mean | 0.87 | 0.94 | **0.90** |
| in_shape_at_turnover_pct | 40.07 | 32.41 | **36.24** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.21 | **6.18** |
| mid_sprint_share_0_5s | 55.22 | 55.41 | **55.32** |
| mid_sprint_share_0_5s_7mps | 43.78 | 44.13 | **43.95** |
| outfield_stamina_end_permille | 962.5 | 987.9 | **975.2** |
| pct_outfield_behind_ball_at_3s | 55.35 | 63.96 | **59.66** |
| pct_outfield_behind_ball_at_6s | 53.65 | 56.76 | **55.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.37 | 15.54 | **16.45** |
| time_to_shape_s | 1.09 | 1.26 | **1.18** |
| time_to_shape_static_capped_pct | 0 | 1.28 | **0.64** |
| time_to_shape_static_excluded_pct | 32.45 | 34.92 | **33.68** |
| time_to_shape_static_s | 0.87 | 1.01 | **0.94** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.49 | 25.23 | **24.36** |
| cluster_pct | 2.89 | 2.17 | **2.53** |
| depth_m | 19.62 | 20.04 | **19.83** |
| forward_options_mean | 0.20 | 0.17 | **0.18** |
| nearest_option_dist_m | 12.73 | 13.09 | **12.91** |
| open_options_mean | 1.26 | 1.17 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 54.90 | 62.48 | **58.69** |
| passes_completed_tracked | 175 | 175 | **175** |
| release_pass_completed_pct | 59.49 | 64.78 | **62.14** |
| releases_per_10min | 25.00 | 32.99 | **28.99** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.33 | 5.00 | **5.67** |
| ticks_with_le1_option_pct | 56.92 | 59.70 | **58.31** |
| width_m | 16.37 | 17.04 | **16.70** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.40 | 12.22 | **12.31** |
| accel_gt10_pct | 46.44 | 45.27 | **45.86** |
| accel_mean_mps2 | 12.30 | 12.14 | **12.22** |
| class_time_pct.0 | 12.48 | 12.52 | **12.50** |
| class_time_pct.1 | 7.81 | 7.42 | **7.61** |
| class_time_pct.2 | 61.38 | 60.52 | **60.95** |
| class_time_pct.3 | 18.33 | 19.54 | **18.94** |
| dspeed_max_mps_per_tick | 6.60 | 6.55 | **6.57** |
| heading_change_p95_deg_per_tick_gt3mps | 4.50 | 4.52 | **4.51** |
| heading_change_pct.0_10 | 97.96 | 97.98 | **97.97** |
| heading_change_pct.10_45 | 2.04 | 2.01 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.42 | 13.74 | **14.08** |
| lateral_accel_mean_mps2 | 8.28 | 8.34 | **8.31** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.6 | 109.3 | **111.4** |
| side_flips_by_class.0_share_pct | 44.66 | 43.03 | **43.84** |
| side_flips_by_class.1_per_player_min | 25.93 | 29.13 | **27.53** |
| side_flips_by_class.1_share_pct | 6.36 | 6.78 | **6.57** |
| side_flips_by_class.2_per_player_min | 20.46 | 21.09 | **20.78** |
| side_flips_by_class.2_share_pct | 39.62 | 40.23 | **39.92** |
| side_flips_by_class.3_per_player_min | 16.22 | 16.18 | **16.20** |
| side_flips_by_class.3_share_pct | 9.37 | 9.96 | **9.67** |
| side_flips_cause.desired_per_player_min | 15.31 | 14.90 | **15.10** |
| side_flips_cause.filter_per_player_min | 13.29 | 13.31 | **13.30** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.29 | **1.27** |
| side_flips_cause.sampler_per_player_min | 1.88 | 2.24 | **2.06** |
| side_flips_per_player_min | 31.73 | 31.73 | **31.73** |
| side_flips_schmitt_per_player_min | 44.31 | 43.96 | **44.13** |
| side_flips_speed_ge3_per_player_min | 41.04 | 40.96 | **41.00** |
| side_flips_speed_lt3_per_player_min | 13.39 | 13.83 | **13.61** |
| speed_oscillation_pct | 5.24 | 5.19 | **5.22** |
| turn_rate_mean_deg_per_s | 108.8 | 107.7 | **108.3** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 12.72 | 13.38 | **13.05** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.27 | 13.47 | **13.37** |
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
| cruise_over72_pct | 29.84 | 31.15 | **30.50** |
| dual_chaser_pct_of_loose | 20.78 | 19.63 | **20.21** |
| dual_chaser_ticks_per_min | 376.5 | 356.2 | **366.4** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.33 | 0 | **0.17** |
| mark_steal_per_defender_min | 0.15 | 0.07 | **0.11** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.33 | **4.17** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 1.33 | 2 | **1.67** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 6.67 | 6 | **6.33** |
| jumps_outfield | 8 | 8.33 | **8.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.05 | 16.00 | 31-46 |
| width_m | 16.84 | 15.74 | 35-48 |
| stretch_m | 9.69 | 8.22 | 7-16 |
| nearest_mate_mean_m | 10.87 | 9.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.23 | 4.69 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8a20b1816e0542be` | |
| 2 | `879ed1b104a093a7` | |
| 3 | `8f9fc21ade788348` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.29, shots_total = 10.67, ticks_simulated = 37389

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 1.33 | **2** |
| goals | 2 | 0.67 | **1.33** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 78.69 | 79.81 | **79.25** |
| possession_pct | 51.12 | 48.88 | **50** |
| shots | 5.67 | 5 | **5.33** |
| shots_on_target | 3.33 | 2 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 5 | **5.33** |
| goals_per_shot | 0.35 | 0.11 | **0.23** |
| mean_distance_m | 10.20 | 12.78 | **11.49** |
| outside_box_pct | 4.76 | 5.56 | **5.16** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.67 | 5 | **5.33** |
| sot_pct | 66.67 | 33.33 | **50** |
| xg | 1.45 | 1.06 | **1.25** |
| xg_per_10min | 1.45 | 1.06 | **1.25** |
| xg_per_shot | 0.25 | 0.21 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.7 | 169 | **161.8** |
| clearances_per_10min | 4.67 | 4.33 | **4.50** |
| completion.ground_pct | 93.81 | 96.00 | **94.91** |
| completion.lofted_pct | 32.14 | 34.80 | **33.47** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 87.65 | 90.18 | **88.91** |
| completion_pct | 74.02 | 75.17 | **74.60** |
| forward_share_pct | 63.44 | 57.59 | **60.51** |
| ground_share_pct | 34.96 | 34.70 | **34.83** |
| intercepted_pct | 22.56 | 21.27 | **21.92** |
| lofted_share_pct | 28.77 | 30.97 | **29.87** |
| mean_length_m | 15.28 | 16.39 | **15.83** |
| restart_passes_per_10min | 6.67 | 8.33 | **7.50** |
| switch_share_pct | 0.42 | 0.20 | **0.31** |
| through_share_pct | 36.27 | 34.34 | **35.30** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.33 | 28.33 | **28.83** |
| interceptions_per_10min | 36 | 34.67 | **35.33** |
| tackle_attempts_per_10min | 23 | 20.67 | **21.83** |
| tackle_success_pct | 52.98 | 54.00 | **53.49** |
| tackles_won_per_10min | 12.33 | 11.33 | **11.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.38 | **0.33** |
| closing_down_median_s | 0.01 | 0.07 | **0.04** |
| closing_down_unpressed_pct | 46.42 | 47.41 | **46.92** |
| pressure_share_pct | 30.22 | 31.85 | **31.03** |
| receptions_per_10min | 185.3 | 171.7 | **178.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.74 | 0 | **7.87** |
| goals_within_10s_per_10min | 1.33 | 0 | **0.67** |
| high_turnovers_won_per_10min | 8.33 | 16.33 | **12.33** |
| shot_pct_of_high_turnovers | 31.48 | 9.72 | **20.60** |
| shots_within_10s_per_10min | 2.67 | 1.33 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 1.33 | **2** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0.67 | **1** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.67 | 1.33 | **2** |
| fouls_per_yellow | 3.50 | NaN | **3.50** |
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
| carrier_episodes_per_10min | 15 | 14.67 | **14.83** |
| controlled_player_episodes_per_10min | 99 | 96.67 | **97.83** |
| episodes_per_10min | 134.3 | 134.3 | **134.3** |
| initiated_per_10min | 68.67 | 65.67 | **67.17** |
| off_ball_episodes_per_10min | 104.7 | 104.7 | **104.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 66.67 | **58.33** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 1.67 | 2 | **1.83** |
| dive.down_max_ticks | 25 | 30 | **27.50** |
| dive.down_mean_ticks | 27.33 | 20.67 | **24** |
| dive.duration_max_ticks | 38 | 38 | **38** |
| dive.duration_mean_ticks | 41 | 31.83 | **36.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 23 | 7.33 | **15.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 23.67 | 8 | **15.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.67 | 7.33 | **4.50** |
| dive.live_ball_down_ticks | 25.33 | 15.33 | **20.33** |
| dive.live_ball_down_ticks_per_10min | 25.33 | 15.33 | **20.33** |
| dive.per_10min | 1.67 | 2 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 81 | 68.17 | **74.58** |
| excursion_mean_s | 0.79 | 0.96 | **0.88** |
| excursions_gt1s_per_10min | 1 | 1.33 | **1.17** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 0.67 | 2 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 1 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.17 | **1.13** |
| hands.hold_mean_s | 1.29 | 1.17 | **1.23** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 0.62 | 3.07 | **1.85** |
| line_dist_max_m | 7.58 | 7.86 | **7.72** |
| line_dist_mean_m | 4.55 | 4.64 | **4.59** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.49 | 0.69 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 4.33 | **4** |
| rush_per_10min | 3.67 | 4.33 | **4** |
| saves | 1.33 | 1.67 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.68 | 19.22 | **18.45** |
| attacking.anchor_dist_m.forward | 23.96 | 18.85 | **21.40** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.43 | 16.02 | **15.72** |
| attacking.anchor_dist_shape_m.defender | 15.06 | 13.68 | **14.37** |
| attacking.anchor_dist_shape_m.forward | 18.09 | 14.72 | **16.41** |
| attacking.anchor_dist_shape_m.midfielder | 8.85 | 10.00 | **9.43** |
| attacking.bbox_area_m2 | 1742.4 | 1866.7 | **1804.5** |
| attacking.bbox_depth_m | 39.31 | 40.21 | **39.76** |
| attacking.bbox_width_m | 43.16 | 45.16 | **44.16** |
| attacking.length_m | 39.31 | 40.21 | **39.76** |
| attacking.nearest_mate_mean_m | 11.68 | 12.25 | **11.97** |
| attacking.nearest_mate_p10_m | 6.01 | 6.15 | **6.08** |
| attacking.pct_of_open_play | 48.80 | 51.20 | **50** |
| attacking.stretch_m | 18.47 | 19.06 | **18.77** |
| attacking.width_m | 43.16 | 45.16 | **44.16** |
| defending.anchor_dist_m.defender | 15.40 | 17.84 | **16.62** |
| defending.anchor_dist_m.forward | 27.95 | 22.17 | **25.06** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.45 | **2.46** |
| defending.anchor_dist_m.midfielder | 15.70 | 16.58 | **16.14** |
| defending.anchor_dist_shape_m.defender | 15.50 | 14.72 | **15.11** |
| defending.anchor_dist_shape_m.forward | 19.56 | 16.11 | **17.84** |
| defending.anchor_dist_shape_m.midfielder | 8.39 | 9.87 | **9.13** |
| defending.bbox_area_m2 | 1329.2 | 1455.5 | **1392.3** |
| defending.bbox_depth_m | 35.07 | 36.26 | **35.66** |
| defending.bbox_width_m | 36.63 | 38.39 | **37.51** |
| defending.length_m | 35.07 | 36.26 | **35.66** |
| defending.line_x_std_m | 4.62 | 5.33 | **4.98** |
| defending.line_x_variance_m2 | 41.84 | 47.64 | **44.74** |
| defending.nearest_mate_mean_m | 10.23 | 10.79 | **10.51** |
| defending.nearest_mate_p10_m | 5.99 | 5.91 | **5.95** |
| defending.pct_of_open_play | 51.20 | 48.80 | **50** |
| defending.pct_outfield_behind_ball | 72.55 | 69.55 | **71.05** |
| defending.stretch_m | 15.95 | 16.65 | **16.30** |
| defending.swarm2_pct | 0.01 | 0.31 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.63 | 38.39 | **37.51** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.67 | 28.33 | **31** |
| counterpress_pct | 57.56 | 60.64 | **59.10** |
| forward_recovery_speed_mps_0_5s | 6.60 | 6.91 | **6.76** |
| forward_sprint_share_0_5s | 60.32 | 65.48 | **62.90** |
| forward_sprint_share_0_5s_7mps | 50.89 | 56.39 | **53.64** |
| forwards_staying_high_mean | 1.46 | 1.95 | **1.70** |
| in_shape_at_turnover_pct | 57.28 | 63.74 | **60.51** |
| mid_recovery_speed_mps_0_5s | 6.03 | 6.29 | **6.16** |
| mid_sprint_share_0_5s | 52.84 | 57.23 | **55.04** |
| mid_sprint_share_0_5s_7mps | 40.28 | 44.08 | **42.18** |
| outfield_stamina_end_permille | 892.2 | 885.1 | **888.6** |
| pct_outfield_behind_ball_at_3s | 75.44 | 70.14 | **72.79** |
| pct_outfield_behind_ball_at_6s | 73.22 | 65.32 | **69.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.62 | 14.42 | **10.02** |
| time_to_shape_s | 0.88 | 1.00 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.42 | 21.68 | **19.05** |
| time_to_shape_static_s | 0.54 | 0.63 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.18 | 17.54 | **17.86** |
| cluster_pct | 3.78 | 4.41 | **4.09** |
| depth_m | 38.93 | 38.25 | **38.59** |
| forward_options_mean | 0.50 | 0.52 | **0.51** |
| nearest_option_dist_m | 13.27 | 13.09 | **13.18** |
| open_options_mean | 3.23 | 3.35 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.91 | 65.88 | **64.89** |
| passes_completed_tracked | 114.7 | 127 | **120.8** |
| release_pass_completed_pct | 22.22 | 47.62 | **34.92** |
| releases_per_10min | 2.67 | 5.33 | **4** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 30.21 | 26.46 | **28.33** |
| width_m | 42.75 | 44.14 | **43.44** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.32 | 10.10 | **10.21** |
| accel_gt10_pct | 36.51 | 35.40 | **35.96** |
| accel_mean_mps2 | 10.29 | 10.07 | **10.18** |
| class_time_pct.0 | 6.33 | 6.39 | **6.36** |
| class_time_pct.1 | 2.87 | 2.77 | **2.82** |
| class_time_pct.2 | 71.40 | 71.64 | **71.52** |
| class_time_pct.3 | 19.40 | 19.21 | **19.30** |
| dspeed_max_mps_per_tick | 6.82 | 7.53 | **7.17** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.80 | **3.82** |
| heading_change_pct.0_10 | 98.59 | 98.67 | **98.63** |
| heading_change_pct.10_45 | 1.40 | 1.32 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.80 | 6.33 | **6.56** |
| lateral_accel_mean_mps2 | 6.27 | 6.14 | **6.20** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.87 | 99.10 | **99.48** |
| side_flips_by_class.0_share_pct | 38.78 | 40.61 | **39.70** |
| side_flips_by_class.1_per_player_min | 32.01 | 28.08 | **30.04** |
| side_flips_by_class.1_share_pct | 5.62 | 4.94 | **5.28** |
| side_flips_by_class.2_per_player_min | 10.22 | 9.70 | **9.96** |
| side_flips_by_class.2_share_pct | 44.77 | 44.54 | **44.66** |
| side_flips_by_class.3_per_player_min | 9.11 | 8.03 | **8.57** |
| side_flips_by_class.3_share_pct | 10.83 | 9.91 | **10.37** |
| side_flips_cause.desired_per_player_min | 6.38 | 6.55 | **6.46** |
| side_flips_cause.filter_per_player_min | 8.24 | 7.61 | **7.93** |
| side_flips_cause.limiter_per_player_min | 0.95 | 0.77 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.65 | **0.69** |
| side_flips_per_player_min | 16.30 | 15.59 | **15.94** |
| side_flips_schmitt_per_player_min | 34.89 | 33.22 | **34.06** |
| side_flips_speed_ge3_per_player_min | 18.00 | 17.41 | **17.70** |
| side_flips_speed_lt3_per_player_min | 10.80 | 9.68 | **10.24** |
| speed_oscillation_pct | 3.51 | 3.56 | **3.53** |
| turn_rate_mean_deg_per_s | 82.71 | 79.64 | **81.18** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.40 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 12.27 | 12.41 | **12.34** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.43 | 13.60 | **13.52** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.07 | 0 | **0.03** |
| teammate.events_per_min | 0.17 | 0 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.23 | 0 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.46 | 9.46 | **9.46** |
| depth.onset_closing_speed_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.onset_closing_speed_shallow_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.34 | 40.32 | **39.33** |
| dual_chaser_pct_of_loose | 15.75 | 15.52 | **15.64** |
| dual_chaser_ticks_per_min | 361.1 | 356.0 | **358.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.11 | 0.16 | **0.14** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.67 | 26.67 | **26.67** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 25 | 24.33 | **24.67** |
| headers_shot | 0.67 | 2 | **1.33** |
| jumps_gk | 1.33 | 2.33 | **1.83** |
| jumps_outfield | 62.33 | 59.67 | **61** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.76 | 35.66 | 31-46 |
| width_m | 44.16 | 37.51 | 35-48 |
| stretch_m | 18.77 (outside) | 16.30 (outside) | 7-16 |
| nearest_mate_mean_m | 11.97 | 10.51 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.08 | 5.95 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4dd4766610e6dc9d` | |
| 2 | `629ba359fb2ff19c` | |
| 3 | `14171497f56c14df` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 95.24, shots_total = 14.67, ticks_simulated = 37803

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 0.67 | 2.33 | **1.50** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 88.42 | 85.74 | **87.08** |
| possession_pct | 48.75 | 51.25 | **50** |
| shots | 4.67 | 10 | **7.33** |
| shots_on_target | 2 | 5.33 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 10 | **7.33** |
| goals_per_shot | 0.11 | 0.23 | **0.17** |
| mean_distance_m | 10.83 | 10.08 | **10.45** |
| outside_box_pct | 35.56 | 26.94 | **31.25** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.67 | 10 | **7.33** |
| sot_pct | 40 | 52.22 | **46.11** |
| xg | 0.93 | 2.31 | **1.62** |
| xg_per_10min | 0.93 | 2.31 | **1.62** |
| xg_per_shot | 0.20 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 219.3 | 218.7 | **219** |
| clearances_per_10min | 1.67 | 1.33 | **1.50** |
| completion.ground_pct | 89.61 | 91.25 | **90.43** |
| completion.lofted_pct | 71.11 | 50 | **60.56** |
| completion.switch_pct | 68.52 | 11.11 | **39.81** |
| completion.through_pct | 87.61 | 78.41 | **83.01** |
| completion_pct | 88.53 | 85.52 | **87.03** |
| forward_share_pct | 48.41 | 49.72 | **49.06** |
| ground_share_pct | 59.04 | 61.44 | **60.24** |
| intercepted_pct | 7.08 | 10.35 | **8.71** |
| lofted_share_pct | 1.69 | 2.60 | **2.15** |
| mean_length_m | 12.76 | 12.11 | **12.43** |
| restart_passes_per_10min | 14 | 10.33 | **12.17** |
| switch_share_pct | 3.87 | 0.77 | **2.32** |
| through_share_pct | 39.27 | 35.96 | **37.61** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 11 | **16.17** |
| interceptions_per_10min | 22.67 | 15.33 | **19** |
| tackle_attempts_per_10min | 32.33 | 40 | **36.17** |
| tackle_success_pct | 62.93 | 77.51 | **70.22** |
| tackles_won_per_10min | 20.33 | 31 | **25.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.30 | **0.33** |
| closing_down_median_s | 0.08 | 0.09 | **0.08** |
| closing_down_unpressed_pct | 47.77 | 48.93 | **48.35** |
| pressure_share_pct | 32.22 | 30.24 | **31.23** |
| receptions_per_10min | 239.3 | 246.7 | **243** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 6.08 | **5.42** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 5.33 | 16 | **10.67** |
| shot_pct_of_high_turnovers | 32.86 | 25.26 | **29.06** |
| shots_within_10s_per_10min | 1.67 | 4.67 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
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
| carrier_episodes_per_10min | 23.33 | 21 | **22.17** |
| controlled_player_episodes_per_10min | 75 | 77 | **76** |
| episodes_per_10min | 121.3 | 121.3 | **121.3** |
| initiated_per_10min | 59.67 | 61.67 | **60.67** |
| off_ball_episodes_per_10min | 77 | 77 | **77** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.11 | 44.44 | **42.78** |
| catches | 2 | 0.67 | **1.33** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 6 | 2.67 | **4.33** |
| dive.down_max_ticks | 42 | 23 | **32.50** |
| dive.down_mean_ticks | 22.18 | 19.94 | **21.06** |
| dive.duration_max_ticks | 60.67 | 26.67 | **43.67** |
| dive.duration_mean_ticks | 30.52 | 23.11 | **26.81** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 11.11 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 87 | 30.67 | **58.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 89.33 | 32.67 | **61** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12 | 0.67 | **6.33** |
| dive.live_ball_down_ticks | 101.3 | 33.33 | **67.33** |
| dive.live_ball_down_ticks_per_10min | 101.3 | 33.33 | **67.33** |
| dive.per_10min | 6 | 2.67 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.39 | 50 | **55.70** |
| excursion_mean_s | 0.35 | 0.07 | **0.21** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 1.33 | **2.33** |
| goals_conceded | 2.33 | 0.67 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.17 | 1.03 | **1.10** |
| hands.hold_mean_s | 1.07 | 1.26 | **1.16** |
| hands.holds | 2.33 | 1 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 3.00 | 1.07 | **2.03** |
| line_dist_max_m | 6.25 | 5.48 | **5.86** |
| line_dist_mean_m | 3.09 | 3.12 | **3.10** |
| parries | 2.67 | 1 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.10 | 0.02 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 0.67 | **1** |
| rush_per_10min | 1.33 | 0.67 | **1** |
| saves | 4.67 | 1.67 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.91 | 9.33 | **9.12** |
| attacking.anchor_dist_m.forward | 13.13 | 12.13 | **12.63** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.09 | **1.10** |
| attacking.anchor_dist_m.midfielder | 16.22 | 18.29 | **17.25** |
| attacking.anchor_dist_shape_m.defender | 5.74 | 5.77 | **5.75** |
| attacking.anchor_dist_shape_m.forward | 10.17 | 9.98 | **10.08** |
| attacking.anchor_dist_shape_m.midfielder | 11.25 | 13.31 | **12.28** |
| attacking.bbox_area_m2 | 316.6 | 332.6 | **324.6** |
| attacking.bbox_depth_m | 18.67 | 18.97 | **18.82** |
| attacking.bbox_width_m | 16.45 | 16.96 | **16.71** |
| attacking.length_m | 18.67 | 18.97 | **18.82** |
| attacking.nearest_mate_mean_m | 10.28 | 10.63 | **10.46** |
| attacking.nearest_mate_p10_m | 3.87 | 4.16 | **4.01** |
| attacking.pct_of_open_play | 49.18 | 50.82 | **50** |
| attacking.stretch_m | 9.20 | 9.40 | **9.30** |
| attacking.width_m | 16.45 | 16.96 | **16.71** |
| defending.anchor_dist_m.defender | 7.98 | 7.77 | **7.88** |
| defending.anchor_dist_m.forward | 15.28 | 14.02 | **14.65** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.59 | 15.71 | **15.15** |
| defending.anchor_dist_shape_m.defender | 8.30 | 7.51 | **7.91** |
| defending.anchor_dist_shape_m.forward | 9.93 | 9.30 | **9.61** |
| defending.anchor_dist_shape_m.midfielder | 9.81 | 11.33 | **10.57** |
| defending.bbox_area_m2 | 236.4 | 264.1 | **250.2** |
| defending.bbox_depth_m | 14.69 | 16.22 | **15.46** |
| defending.bbox_width_m | 15.54 | 15.63 | **15.58** |
| defending.length_m | 14.69 | 16.22 | **15.46** |
| defending.line_x_std_m | 4.36 | 4.62 | **4.49** |
| defending.line_x_variance_m2 | 28.58 | 31.75 | **30.17** |
| defending.nearest_mate_mean_m | 9.11 | 9.61 | **9.36** |
| defending.nearest_mate_p10_m | 3.81 | 3.70 | **3.76** |
| defending.pct_of_open_play | 50.82 | 49.18 | **50** |
| defending.pct_outfield_behind_ball | 66.40 | 67.87 | **67.14** |
| defending.stretch_m | 7.84 | 8.26 | **8.05** |
| defending.swarm2_pct | 2.05 | 1.45 | **1.75** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.54 | 15.63 | **15.58** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42 | 36.67 | **39.33** |
| counterpress_pct | 45.11 | 54.55 | **49.83** |
| forward_recovery_speed_mps_0_5s | 6.00 | 6.17 | **6.08** |
| forward_sprint_share_0_5s | 51.68 | 53.47 | **52.57** |
| forward_sprint_share_0_5s_7mps | 39.60 | 41.71 | **40.65** |
| forwards_staying_high_mean | 0.71 | 0.96 | **0.83** |
| in_shape_at_turnover_pct | 44.18 | 44.32 | **44.25** |
| mid_recovery_speed_mps_0_5s | 6.05 | 6.20 | **6.12** |
| mid_sprint_share_0_5s | 51.70 | 55.62 | **53.66** |
| mid_sprint_share_0_5s_7mps | 40.51 | 45.36 | **42.94** |
| outfield_stamina_end_permille | 983.8 | 983.7 | **983.8** |
| pct_outfield_behind_ball_at_3s | 67.92 | 68.32 | **68.12** |
| pct_outfield_behind_ball_at_6s | 67.70 | 62.43 | **65.07** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.55 | 15.39 | **14.47** |
| time_to_shape_s | 0.78 | 0.88 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 1.19 | **0.60** |
| time_to_shape_static_excluded_pct | 27.97 | 23.07 | **25.52** |
| time_to_shape_static_s | 0.66 | 1.13 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.63 | 23.13 | **22.38** |
| cluster_pct | 4.45 | 4.48 | **4.46** |
| depth_m | 18.99 | 19.04 | **19.01** |
| forward_options_mean | 0.26 | 0.21 | **0.23** |
| nearest_option_dist_m | 12.48 | 12.64 | **12.56** |
| open_options_mean | 1.27 | 1.28 | **1.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.86 | 64.50 | **66.68** |
| passes_completed_tracked | 191.7 | 185 | **188.3** |
| release_pass_completed_pct | 70.69 | 62.09 | **66.39** |
| releases_per_10min | 33 | 40.67 | **36.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 5.67 | 3.67 | **4.67** |
| ticks_with_le1_option_pct | 57.30 | 53.95 | **55.62** |
| width_m | 16.53 | 17.04 | **16.79** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.50 | 13.31 | **13.40** |
| accel_gt10_pct | 50.94 | 50.06 | **50.50** |
| accel_mean_mps2 | 13.33 | 13.23 | **13.28** |
| class_time_pct.0 | 12.52 | 12.70 | **12.61** |
| class_time_pct.1 | 9.47 | 8.77 | **9.12** |
| class_time_pct.2 | 61.03 | 59.84 | **60.43** |
| class_time_pct.3 | 16.98 | 18.70 | **17.84** |
| dspeed_max_mps_per_tick | 6.95 | 6.88 | **6.92** |
| heading_change_p95_deg_per_tick_gt3mps | 4.64 | 4.67 | **4.66** |
| heading_change_pct.0_10 | 97.84 | 97.88 | **97.86** |
| heading_change_pct.10_45 | 2.15 | 2.11 | **2.13** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.85 | 15.92 | **16.38** |
| lateral_accel_mean_mps2 | 8.91 | 8.94 | **8.92** |
| reversals_per_player_min | 0.04 | 0.01 | **0.03** |
| side_flips_by_class.0_per_player_min | 128.8 | 116.9 | **122.9** |
| side_flips_by_class.0_share_pct | 43.28 | 42.06 | **42.67** |
| side_flips_by_class.1_per_player_min | 29.78 | 35.39 | **32.58** |
| side_flips_by_class.1_share_pct | 7.60 | 8.80 | **8.20** |
| side_flips_by_class.2_per_player_min | 24.84 | 23.34 | **24.09** |
| side_flips_by_class.2_share_pct | 40.70 | 39.58 | **40.14** |
| side_flips_by_class.3_per_player_min | 18.46 | 18.04 | **18.25** |
| side_flips_by_class.3_share_pct | 8.41 | 9.56 | **8.99** |
| side_flips_cause.desired_per_player_min | 18.23 | 16.19 | **17.21** |
| side_flips_cause.filter_per_player_min | 15.38 | 15.29 | **15.33** |
| side_flips_cause.limiter_per_player_min | 1.47 | 1.39 | **1.43** |
| side_flips_cause.sampler_per_player_min | 2.19 | 2.41 | **2.30** |
| side_flips_per_player_min | 37.27 | 35.28 | **36.27** |
| side_flips_schmitt_per_player_min | 47.85 | 47.87 | **47.86** |
| side_flips_speed_ge3_per_player_min | 47.23 | 45.45 | **46.34** |
| side_flips_speed_lt3_per_player_min | 15.99 | 14.17 | **15.08** |
| speed_oscillation_pct | 5.29 | 5.27 | **5.28** |
| turn_rate_mean_deg_per_s | 115.3 | 114.9 | **115.1** |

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
| correction_vel_corrected_p50_mps | 0.42 | 0.37 | **0.39** |
| correction_vel_corrected_p99_mps | 12.81 | 12.61 | **12.71** |
| correction_vel_corrected_pct | 0.10 | 0.09 | **0.10** |
| correction_vel_max_mps | 13.15 | 13.06 | **13.10** |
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
| cruise_over72_pct | 32.69 | 31.75 | **32.22** |
| dual_chaser_pct_of_loose | 21.18 | 17.43 | **19.31** |
| dual_chaser_ticks_per_min | 416.1 | 342.7 | **379.4** |
| engagers3_pct_of_carrier_ticks | 0.21 | 0.13 | **0.17** |
| engagers3_ticks_per_min | 1.70 | 1.07 | **1.38** |
| mark_steal_per_defender_min | 0.03 | 0.08 | **0.06** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.67 | 2 | **2.33** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 0.67 | 0.67 | **0.67** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 5.67 | 1.67 | **3.67** |
| jumps_outfield | 5 | 5 | **5** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.82 | 15.46 | 31-46 |
| width_m | 16.71 | 15.58 | 35-48 |
| stretch_m | 9.30 | 8.05 | 7-16 |
| nearest_mate_mean_m | 10.46 | 9.36 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.01 | 3.76 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `50102727059f2ce3` | |
| 2 | `57f5649dd4fb929c` | |
| 3 | `5686e8bbf4b421a5` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.27, shots_total = 11.33, ticks_simulated = 37395.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1 | **1.33** |
| goals | 1.33 | 1.67 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.32 | 79.62 | **79.47** |
| possession_pct | 52.37 | 47.63 | **50** |
| shots | 5 | 6.33 | **5.67** |
| shots_on_target | 2.33 | 3.33 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6.33 | **5.67** |
| goals_per_shot | 0.26 | 0.27 | **0.27** |
| mean_distance_m | 9.14 | 11.19 | **10.16** |
| outside_box_pct | 5.56 | 3.70 | **4.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 6.33 | **5.67** |
| sot_pct | 49.44 | 63.49 | **56.47** |
| xg | 1.54 | 1.75 | **1.65** |
| xg_per_10min | 1.54 | 1.75 | **1.65** |
| xg_per_shot | 0.31 | 0.26 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.7 | 145.3 | **148** |
| clearances_per_10min | 9.67 | 6 | **7.83** |
| completion.ground_pct | 93.00 | 93.10 | **93.05** |
| completion.lofted_pct | 30.17 | 33.05 | **31.61** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 86.89 | 86.39 | **86.64** |
| completion_pct | 73.91 | 74.36 | **74.14** |
| forward_share_pct | 59.89 | 64.40 | **62.15** |
| ground_share_pct | 39.08 | 37.43 | **38.26** |
| intercepted_pct | 24.31 | 23.63 | **23.97** |
| lofted_share_pct | 27.07 | 27.39 | **27.23** |
| mean_length_m | 16.46 | 16.03 | **16.24** |
| restart_passes_per_10min | 6.33 | 6.33 | **6.33** |
| switch_share_pct | 0.23 | 0.45 | **0.34** |
| through_share_pct | 33.85 | 35.18 | **34.51** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26 | 27.67 | **26.83** |
| interceptions_per_10min | 34.67 | 36.67 | **35.67** |
| tackle_attempts_per_10min | 16.67 | 13 | **14.83** |
| tackle_success_pct | 50.80 | 44.80 | **47.80** |
| tackles_won_per_10min | 8.67 | 5.67 | **7.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.41 | **0.42** |
| closing_down_median_s | 0.04 | 0.03 | **0.04** |
| closing_down_unpressed_pct | 50.93 | 51.90 | **51.41** |
| pressure_share_pct | 24.79 | 26.44 | **25.61** |
| receptions_per_10min | 160.3 | 168 | **164.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.59 | 9.17 | **7.38** |
| goals_within_10s_per_10min | 0.67 | 1.33 | **1** |
| high_turnovers_won_per_10min | 11 | 10.33 | **10.67** |
| shot_pct_of_high_turnovers | 13.00 | 20.83 | **16.92** |
| shots_within_10s_per_10min | 1.33 | 2.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1 | **1.33** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1 | **1.33** |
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
| carrier_episodes_per_10min | 12.67 | 11.67 | **12.17** |
| controlled_player_episodes_per_10min | 85.67 | 85.33 | **85.50** |
| episodes_per_10min | 115 | 115 | **115** |
| initiated_per_10min | 55 | 60 | **57.50** |
| off_ball_episodes_per_10min | 90.67 | 90.67 | **90.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 70.83 | 50 | **60.42** |
| catches | 1.67 | 1 | **1.33** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 2 | 2.33 | **2.17** |
| dive.down_max_ticks | 32.67 | 37.33 | **35** |
| dive.down_mean_ticks | 38.25 | 26.56 | **32.40** |
| dive.duration_max_ticks | 49.67 | 54.33 | **52** |
| dive.duration_mean_ticks | 51.75 | 37.22 | **44.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 8.33 | 55.56 | **31.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 35 | 29 | **32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 35 | 29.67 | **32.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down_ticks | 35 | 30 | **32.50** |
| dive.live_ball_down_ticks_per_10min | 35 | 30 | **32.50** |
| dive.per_10min | 2 | 2.33 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 105.8 | 73.89 | **89.82** |
| excursion_mean_s | 1.05 | 0.96 | **1.01** |
| excursions_gt1s_per_10min | 1.67 | 2 | **1.83** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 1.67 | 1.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.67 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.55 | 1.58 | **1.56** |
| hands.hold_mean_s | 1.68 | 1.58 | **1.63** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.80 | 2.27 | **2.03** |
| line_dist_max_m | 7.74 | 8.76 | **8.25** |
| line_dist_mean_m | 4.51 | 4.59 | **4.55** |
| parries | 0.67 | 1 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.61 | 0.63 | **0.62** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 4 | **3.67** |
| rush_per_10min | 3.33 | 4 | **3.67** |
| saves | 2.33 | 2 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.06 | 19.14 | **18.10** |
| attacking.anchor_dist_m.forward | 20.91 | 19.84 | **20.37** |
| attacking.anchor_dist_m.goalkeeper | 2.18 | 2.26 | **2.22** |
| attacking.anchor_dist_m.midfielder | 15.50 | 15.47 | **15.49** |
| attacking.anchor_dist_shape_m.defender | 13.09 | 14.65 | **13.87** |
| attacking.anchor_dist_shape_m.forward | 15.37 | 14.44 | **14.90** |
| attacking.anchor_dist_shape_m.midfielder | 8.63 | 8.91 | **8.77** |
| attacking.bbox_area_m2 | 1938.9 | 1800.2 | **1869.6** |
| attacking.bbox_depth_m | 42.16 | 39.13 | **40.64** |
| attacking.bbox_width_m | 44.81 | 44.51 | **44.66** |
| attacking.length_m | 42.16 | 39.13 | **40.64** |
| attacking.nearest_mate_mean_m | 12.49 | 11.93 | **12.21** |
| attacking.nearest_mate_p10_m | 6.48 | 6.05 | **6.26** |
| attacking.pct_of_open_play | 52.71 | 47.29 | **50** |
| attacking.stretch_m | 19.47 | 18.78 | **19.13** |
| attacking.width_m | 44.81 | 44.51 | **44.66** |
| defending.anchor_dist_m.defender | 15.22 | 17.77 | **16.49** |
| defending.anchor_dist_m.forward | 24.72 | 22.23 | **23.48** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.44 | **2.45** |
| defending.anchor_dist_m.midfielder | 15.62 | 15.81 | **15.71** |
| defending.anchor_dist_shape_m.defender | 14.00 | 15.05 | **14.52** |
| defending.anchor_dist_shape_m.forward | 16.66 | 15.94 | **16.30** |
| defending.anchor_dist_shape_m.midfielder | 8.10 | 8.53 | **8.32** |
| defending.bbox_area_m2 | 1443.1 | 1363.1 | **1403.1** |
| defending.bbox_depth_m | 36.89 | 35.39 | **36.14** |
| defending.bbox_width_m | 37.71 | 36.99 | **37.35** |
| defending.length_m | 36.89 | 35.39 | **36.14** |
| defending.line_x_std_m | 5.05 | 4.22 | **4.63** |
| defending.line_x_variance_m2 | 45.52 | 33.85 | **39.69** |
| defending.nearest_mate_mean_m | 10.80 | 10.43 | **10.62** |
| defending.nearest_mate_p10_m | 6.10 | 5.96 | **6.03** |
| defending.pct_of_open_play | 47.29 | 52.71 | **50** |
| defending.pct_outfield_behind_ball | 69.61 | 73.62 | **71.62** |
| defending.stretch_m | 16.63 | 16.03 | **16.33** |
| defending.swarm2_pct | 0.10 | 0.19 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.71 | 36.99 | **37.35** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.33 | 27.33 | **25.33** |
| counterpress_pct | 63.51 | 53.16 | **58.33** |
| forward_recovery_speed_mps_0_5s | 6.75 | 6.67 | **6.71** |
| forward_sprint_share_0_5s | 62.54 | 61.56 | **62.05** |
| forward_sprint_share_0_5s_7mps | 53.24 | 52.50 | **52.87** |
| forwards_staying_high_mean | 1.76 | 1.45 | **1.61** |
| in_shape_at_turnover_pct | 43.68 | 61.39 | **52.54** |
| mid_recovery_speed_mps_0_5s | 6.13 | 6.08 | **6.11** |
| mid_sprint_share_0_5s | 54.58 | 53.10 | **53.84** |
| mid_sprint_share_0_5s_7mps | 42.18 | 41.10 | **41.64** |
| outfield_stamina_end_permille | 924.8 | 917.8 | **921.3** |
| pct_outfield_behind_ball_at_3s | 74.14 | 76.76 | **75.45** |
| pct_outfield_behind_ball_at_6s | 72.12 | 76.72 | **74.42** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.04 | 10.09 | **9.56** |
| time_to_shape_s | 0.99 | 0.83 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.29 | 18.38 | **20.33** |
| time_to_shape_static_s | 0.76 | 0.49 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.21 | 16.95 | **17.58** |
| cluster_pct | 3.19 | 4.99 | **4.09** |
| depth_m | 40.03 | 37.64 | **38.83** |
| forward_options_mean | 0.56 | 0.53 | **0.54** |
| nearest_option_dist_m | 13.43 | 13.12 | **13.28** |
| open_options_mean | 3.39 | 3.63 | **3.51** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.66 | 68.27 | **66.96** |
| passes_completed_tracked | 115.3 | 108 | **111.7** |
| release_pass_completed_pct | 37.50 | 28.33 | **32.92** |
| releases_per_10min | 2 | 4 | **3** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 23.90 | 22.44 | **23.17** |
| width_m | 44.03 | 43.56 | **43.79** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.86 | 9.80 | **9.83** |
| accel_gt10_pct | 34.68 | 34.44 | **34.56** |
| accel_mean_mps2 | 9.85 | 9.78 | **9.81** |
| class_time_pct.0 | 6.43 | 6.32 | **6.38** |
| class_time_pct.1 | 2.64 | 2.85 | **2.74** |
| class_time_pct.2 | 69.71 | 71.62 | **70.66** |
| class_time_pct.3 | 21.21 | 19.22 | **20.21** |
| dspeed_max_mps_per_tick | 6.51 | 6.78 | **6.64** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.87 | **3.84** |
| heading_change_pct.0_10 | 98.64 | 98.68 | **98.66** |
| heading_change_pct.10_45 | 1.35 | 1.31 | **1.33** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.10 | 5.93 | **6.01** |
| lateral_accel_mean_mps2 | 6.12 | 6.14 | **6.13** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.50 | 92.92 | **95.71** |
| side_flips_by_class.0_share_pct | 41.66 | 39.14 | **40.40** |
| side_flips_by_class.1_per_player_min | 24.99 | 28.53 | **26.76** |
| side_flips_by_class.1_share_pct | 4.34 | 5.47 | **4.91** |
| side_flips_by_class.2_per_player_min | 9.77 | 9.22 | **9.50** |
| side_flips_by_class.2_share_pct | 44.63 | 44.54 | **44.59** |
| side_flips_by_class.3_per_player_min | 6.89 | 8.36 | **7.62** |
| side_flips_by_class.3_share_pct | 9.36 | 10.85 | **10.11** |
| side_flips_cause.desired_per_player_min | 6.65 | 5.83 | **6.24** |
| side_flips_cause.filter_per_player_min | 7.43 | 7.59 | **7.51** |
| side_flips_cause.limiter_per_player_min | 0.58 | 0.83 | **0.70** |
| side_flips_cause.sampler_per_player_min | 0.59 | 0.63 | **0.61** |
| side_flips_per_player_min | 15.24 | 14.88 | **15.06** |
| side_flips_schmitt_per_player_min | 33.05 | 32.94 | **33.00** |
| side_flips_speed_ge3_per_player_min | 17.48 | 16.88 | **17.18** |
| side_flips_speed_lt3_per_player_min | 9.17 | 9.23 | **9.20** |
| speed_oscillation_pct | 3.64 | 3.46 | **3.55** |
| turn_rate_mean_deg_per_s | 80.55 | 80.02 | **80.29** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.45 | **0.41** |
| correction_vel_corrected_p99_mps | 11.44 | 10.87 | **11.16** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.60 | 12.08 | **12.34** |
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
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0 | **0.07** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 10.02 | 10.02 | **10.02** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.28 | 37.98 | **37.63** |
| dual_chaser_pct_of_loose | 15.03 | 14.29 | **14.66** |
| dual_chaser_ticks_per_min | 344.9 | 329.9 | **337.4** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0.00 | **0.01** |
| engagers3_ticks_per_min | 0.07 | 0.03 | **0.05** |
| mark_steal_per_defender_min | 0.15 | 0.24 | **0.19** |
| max_simultaneous_chasers | 3.67 | 4.67 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26 | 27.67 | **26.83** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 24.33 | 24.33 | **24.33** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 2 | 2.67 | **2.33** |
| jumps_outfield | 57.67 | 59.67 | **58.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.64 | 36.14 | 31-46 |
| width_m | 44.66 | 37.35 | 35-48 |
| stretch_m | 19.13 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 12.21 | 10.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.26 | 6.03 | none published (in-possession mean near 9-10 m, estimate) |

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

