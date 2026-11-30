# Match analytics

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 14.67 | 4 | **3.67** | 3.67 | n/a |
| match.shots_on_target | 11.33 | 2.67 | **4.25** | 4.25 | n/a |
| match.goals | 6.67 | 1.33 | **5.00** | 5.00 | n/a |
| shot.xg | 2.74 | 0.87 | **3.15** | 3.15 | n/a |
| match.possession_pct | 62.74 | 37.26 | **1.68** | 1.68 | n/a |
| def.tackles_won_per_10min | 17.30 | 6.66 | **2.60** | 2.60 | n/a |
| def.interceptions_per_10min | 32.95 | 29.95 | **1.10** | 1.10 | n/a |
| contact.initiated_per_10min | 132.1 | 65.90 | **2.01** | 2.01 | n/a |
| contact.carrier_episodes_per_10min | 22.63 | 56.58 | **0.40** | 0.40 | n/a |
| contact.controlled_player_episodes_per_10min | 131.5 | 116.8 | **1.13** | 1.13 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 23.67 | 6.33 | **3.74** | 3.74 | n/a |
| match.shots_on_target | 16.33 | 4 | **4.08** | 4.08 | n/a |
| match.goals | 6 | 2.67 | **2.25** | 2.25 | n/a |
| shot.xg | 5.47 | 2.21 | **2.47** | 2.47 | n/a |
| match.possession_pct | 61.63 | 38.37 | **1.61** | 1.61 | n/a |
| def.tackles_won_per_10min | 35.29 | 16.32 | **2.16** | 2.16 | n/a |
| def.interceptions_per_10min | 28.96 | 27.30 | **1.06** | 1.06 | n/a |
| contact.initiated_per_10min | 236.8 | 62.61 | **3.78** | 3.78 | n/a |
| contact.carrier_episodes_per_10min | 29.96 | 163.9 | **0.18** | 0.18 | n/a |
| contact.controlled_player_episodes_per_10min | 246.4 | 230.5 | **1.07** | 1.07 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 16 **high** / 17.67 **high** | 63.02 **high** / 67.86 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 88.89 / 88.46 |
| 5v5_professional_vs_professional_10min_3x1 | 14.33 **high** / 17.67 **high** | 54.89 **high** / 37.98 **low** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 83.19 / 85.62 |
| 11v11_professional_vs_professional_10min_3x1 | 5 / 6 | 43.89 **low** / 48.61 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 78.28 / 78.70 |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 23.67 **high** / 6.33 **low** | 68.90 **high** / 75.56 **high** | 1.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 75.54 **low** / 76.33 **low** |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 14.67 **high** / 4 | 75.97 **high** / 75.56 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 73.36 **low** / 72.86 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6f4efc66c8355c45` | |
| 2 | `4213df94be060b1d` | |
| 3 | `401110ad9dec749a` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.72, shots_total = 33.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 3 | 2.67 | **2.83** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 89.91 | 88.70 | **89.30** |
| possession_pct | 49.02 | 50.98 | **50** |
| shots | 16 | 17.67 | **16.83** |
| shots_on_target | 9.67 | 12 | **10.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 17.67 | **16.83** |
| goals_per_shot | 0.18 | 0.16 | **0.17** |
| mean_distance_m | 10.55 | 10.65 | **10.60** |
| outside_box_pct | 27.89 | 26.89 | **27.39** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.97 | 17.64 | **16.80** |
| sot_pct | 63.02 | 67.86 | **65.44** |
| xg | 3.50 | 3.36 | **3.43** |
| xg_per_10min | 3.50 | 3.35 | **3.42** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.0 | 181.7 | **183.9** |
| clearances_per_10min | 4.33 | 1.99 | **3.16** |
| completion.ground_pct | 93.06 | 91.63 | **92.35** |
| completion.lofted_pct | 47.17 | 50.15 | **48.66** |
| completion.switch_pct | 69.44 | 92.86 | **81.15** |
| completion.through_pct | 93.67 | 91.86 | **92.77** |
| completion_pct | 88.89 | 88.46 | **88.68** |
| forward_share_pct | 58.53 | 55.86 | **57.20** |
| ground_share_pct | 48.93 | 50.54 | **49.73** |
| intercepted_pct | 6.98 | 7.52 | **7.25** |
| lofted_share_pct | 10.04 | 7.70 | **8.87** |
| mean_length_m | 12.60 | 12.21 | **12.40** |
| restart_passes_per_10min | 12.64 | 17.63 | **15.14** |
| switch_share_pct | 3.22 | 1.46 | **2.34** |
| through_share_pct | 41.03 | 41.77 | **41.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.97 | 9.65 | **10.81** |
| interceptions_per_10min | 13.64 | 12.98 | **13.31** |
| tackle_attempts_per_10min | 18.97 | 16.97 | **17.97** |
| tackle_success_pct | 72.14 | 65.37 | **68.75** |
| tackles_won_per_10min | 13.64 | 10.98 | **12.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.37 | **0.35** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 60.51 | 59.87 | **60.19** |
| pressure_share_pct | 22.75 | 18.84 | **20.79** |
| receptions_per_10min | 199.0 | 205.6 | **202.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10 | 4.76 | **7.38** |
| goals_within_10s_per_10min | 1.33 | 0.33 | **0.83** |
| high_turnovers_won_per_10min | 9.65 | 5.66 | **7.65** |
| shot_pct_of_high_turnovers | 53.33 | 42.06 | **47.70** |
| shots_within_10s_per_10min | 5.99 | 2.66 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.66 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.66 | 0.33 | **0.50** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.98 | 12.31 | **12.15** |
| controlled_player_episodes_per_10min | 55.56 | 56.90 | **56.23** |
| episodes_per_10min | 113.5 | 113.5 | **113.5** |
| initiated_per_10min | 56.23 | 57.23 | **56.73** |
| off_ball_episodes_per_10min | 89.17 | 89.17 | **89.17** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.82 | **1.94** |
| hands.hold_mean_s | 1.17 | 1.13 | **1.15** |
| hands.holds | 5.67 | 6.67 | **6.17** |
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

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2af487210a6edd01` | |
| 2 | `05831ea3aeef2bf4` | |
| 3 | `7306539e3bcfbbeb` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 95.34, shots_total = 32, ticks_simulated = 37769.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.08 | 88.68 | **87.38** |
| possession_pct | 46.83 | 53.17 | **50** |
| shots | 14.33 | 17.67 | **16** |
| shots_on_target | 8.33 | 6.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.33 | 17.67 | **16** |
| goals_per_shot | 0.04 | 0.08 | **0.06** |
| mean_distance_m | 11.24 | 11.31 | **11.27** |
| outside_box_pct | 46.57 | 40.16 | **43.36** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.33 | 17.67 | **16** |
| sot_pct | 54.89 | 37.98 | **46.43** |
| xg | 2.69 | 3.13 | **2.91** |
| xg_per_10min | 2.69 | 3.13 | **2.91** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 178.7 | **167.3** |
| clearances_per_10min | 6 | 3.67 | **4.83** |
| completion.ground_pct | 90.52 | 95.66 | **93.09** |
| completion.lofted_pct | 41.03 | 31.83 | **36.43** |
| completion.switch_pct | 68.06 | 60.16 | **64.11** |
| completion.through_pct | 87.52 | 88.96 | **88.24** |
| completion_pct | 83.19 | 85.62 | **84.40** |
| forward_share_pct | 56.98 | 58.07 | **57.52** |
| ground_share_pct | 47.49 | 50.06 | **48.78** |
| intercepted_pct | 13.86 | 11.92 | **12.89** |
| lofted_share_pct | 12.16 | 11.78 | **11.97** |
| mean_length_m | 12.32 | 12.43 | **12.37** |
| restart_passes_per_10min | 15.67 | 13.67 | **14.67** |
| switch_share_pct | 3.17 | 4.75 | **3.96** |
| through_share_pct | 40.34 | 38.16 | **39.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.33 | **17.33** |
| interceptions_per_10min | 21 | 21.67 | **21.33** |
| tackle_attempts_per_10min | 17.67 | 12.67 | **15.17** |
| tackle_success_pct | 51.32 | 69.35 | **60.33** |
| tackles_won_per_10min | 8.67 | 8.67 | **8.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.35 | **0.34** |
| closing_down_median_s | 0.08 | 0.19 | **0.13** |
| closing_down_unpressed_pct | 54.28 | 55.20 | **54.74** |
| pressure_share_pct | 24.92 | 21.11 | **23.02** |
| receptions_per_10min | 200 | 174.7 | **187.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.33 | 3.33 | **8.33** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 5.67 | 9.67 | **7.67** |
| shot_pct_of_high_turnovers | 51.43 | 32.86 | **42.14** |
| shots_within_10s_per_10min | 3 | 3.33 | **3.17** |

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
| carrier_episodes_per_10min | 12 | 14.33 | **13.17** |
| controlled_player_episodes_per_10min | 50.67 | 50.67 | **50.67** |
| episodes_per_10min | 106.3 | 106.3 | **106.3** |
| initiated_per_10min | 49.33 | 57 | **53.17** |
| off_ball_episodes_per_10min | 80 | 80 | **80** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 2.09 | **2.12** |
| hands.hold_mean_s | 1.36 | 1.27 | **1.31** |
| hands.holds | 3.67 | 7 | **5.33** |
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

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c44027b0343d457` | |
| 2 | `553f085eb8c1a6db` | |
| 3 | `9e2d4509cd3b8fec` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.27, shots_total = 11, ticks_simulated = 37012

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.97 | 82.46 | **82.22** |
| possession_pct | 50.92 | 49.08 | **50** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6 | **5.50** |
| goals_per_shot | 0 | 0.22 | **0.11** |
| mean_distance_m | 12.95 | 11.57 | **12.26** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 6 | **5.50** |
| sot_pct | 43.89 | 48.61 | **46.25** |
| xg | 0.74 | 1.08 | **0.91** |
| xg_per_10min | 0.74 | 1.08 | **0.91** |
| xg_per_shot | 0.15 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 138 | **146.8** |
| clearances_per_10min | 4.33 | 6.33 | **5.33** |
| completion.ground_pct | 89.82 | 93.09 | **91.46** |
| completion.lofted_pct | 39.61 | 36.60 | **38.11** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 91.81 | 90.86 | **91.34** |
| completion_pct | 78.28 | 78.70 | **78.49** |
| forward_share_pct | 59.48 | 62.61 | **61.04** |
| ground_share_pct | 40.07 | 38.99 | **39.53** |
| intercepted_pct | 17.06 | 18.65 | **17.85** |
| lofted_share_pct | 24.29 | 23.84 | **24.07** |
| mean_length_m | 15.77 | 16.73 | **16.25** |
| restart_passes_per_10min | 8.33 | 6.67 | **7.50** |
| switch_share_pct | 0.82 | 1.45 | **1.14** |
| through_share_pct | 35.63 | 37.16 | **36.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 23 | **20.67** |
| interceptions_per_10min | 25.67 | 26.33 | **26** |
| tackle_attempts_per_10min | 14 | 14.67 | **14.33** |
| tackle_success_pct | 66.51 | 62.31 | **64.41** |
| tackles_won_per_10min | 9.33 | 9 | **9.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.34 | **0.33** |
| closing_down_median_s | 0.01 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 62.39 | 60.46 | **61.42** |
| pressure_share_pct | 22.25 | 21.33 | **21.79** |
| receptions_per_10min | 155 | 166.7 | **160.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.54 | **3.77** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 5.67 | 9 | **7.33** |
| shot_pct_of_high_turnovers | 32.59 | 35.71 | **34.15** |
| shots_within_10s_per_10min | 1.33 | 3.33 | **2.33** |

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
| carrier_episodes_per_10min | 14.67 | 11 | **12.83** |
| controlled_player_episodes_per_10min | 60 | 62.33 | **61.17** |
| episodes_per_10min | 115.7 | 115.7 | **115.7** |
| initiated_per_10min | 50.67 | 65 | **57.83** |
| off_ball_episodes_per_10min | 90 | 90 | **90** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.56 | **1.33** |
| hands.hold_mean_s | 1.09 | 1.28 | **1.18** |
| hands.holds | 1.33 | 2 | **1.67** |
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

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2d28ef96510a0343` | |
| 2 | `88b7f4c393f34151` | |
| 3 | `28906181d877a096` | |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 89.38, shots_total = 30, ticks_simulated = 40377

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 6 | 2.67 | **4.33** |
| offsides | 1.33 | 0.33 | **0.83** |
| passes_completed_pct | 77.23 | 79.24 | **78.24** |
| possession_pct | 61.63 | 38.37 | **50** |
| shots | 23.67 | 6.33 | **15** |
| shots_on_target | 16.33 | 4 | **10.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23.67 | 6.33 | **15** |
| goals_per_shot | 0.26 | 0.36 | **0.31** |
| mean_distance_m | 9.51 | 10.25 | **9.88** |
| outside_box_pct | 16.91 | 46.67 | **31.79** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 23.63 | 6.33 | **14.98** |
| sot_pct | 68.90 | 75.56 | **72.23** |
| xg | 5.47 | 2.21 | **3.84** |
| xg_per_10min | 5.46 | 2.21 | **3.84** |
| xg_per_shot | 0.23 | 0.32 | **0.27** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 201.1 | 147.1 | **174.1** |
| clearances_per_10min | 6.33 | 11.31 | **8.82** |
| completion.ground_pct | 77.24 | 88.48 | **82.86** |
| completion.lofted_pct | 51.88 | 21.35 | **36.61** |
| completion.switch_pct | 61.11 | 50 | **55.56** |
| completion.through_pct | 88.95 | 80.31 | **84.63** |
| completion_pct | 75.54 | 76.33 | **75.93** |
| forward_share_pct | 54.05 | 57.97 | **56.01** |
| ground_share_pct | 58.88 | 53.10 | **55.99** |
| intercepted_pct | 13.60 | 19.71 | **16.65** |
| lofted_share_pct | 17.60 | 14.14 | **15.87** |
| mean_length_m | 12.48 | 12.00 | **12.24** |
| restart_passes_per_10min | 12.99 | 32.61 | **22.80** |
| switch_share_pct | 1.34 | 2.52 | **1.93** |
| through_share_pct | 23.52 | 32.76 | **28.14** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 30.62 | 17.32 | **23.97** |
| interceptions_per_10min | 28.96 | 27.30 | **28.13** |
| tackle_attempts_per_10min | 56.59 | 19.98 | **38.29** |
| tackle_success_pct | 62.56 | 82.07 | **72.32** |
| tackles_won_per_10min | 35.29 | 16.32 | **25.80** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.15 | 0.15 | **0.15** |
| closing_down_median_s | 0.07 | 0 | **0.04** |
| closing_down_unpressed_pct | 32.54 | 51.33 | **41.94** |
| pressure_share_pct | 53.78 | 28.10 | **40.94** |
| receptions_per_10min | 178.7 | 227.0 | **202.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.66 | 11.67 | **11.66** |
| goals_within_10s_per_10min | 4.66 | 1.33 | **3.00** |
| high_turnovers_won_per_10min | 38.61 | 8.99 | **23.80** |
| shot_pct_of_high_turnovers | 36.05 | 29.44 | **32.75** |
| shots_within_10s_per_10min | 14.98 | 3.00 | **8.99** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1.66 | 0.67 | **1.16** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.66 | 0.67 | **1.16** |
| fouls_per_yellow | 3 | NaN | **3** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 29.96 | 163.9 | **96.91** |
| controlled_player_episodes_per_10min | 246.4 | 230.5 | **238.4** |
| episodes_per_10min | 299.4 | 299.4 | **299.4** |
| initiated_per_10min | 236.8 | 62.61 | **149.7** |
| off_ball_episodes_per_10min | 105.5 | 105.5 | **105.5** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 2.18 | **1.78** |
| hands.hold_mean_s | 0.95 | 0.94 | **0.94** |
| hands.holds | 1.67 | 17.67 | **9.67** |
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

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `268c5815f263000d` | |
| 2 | `43b07ef1c57f4ef4` | |
| 3 | `bee51cb10e7d9d49` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.02, shots_total = 18.67, ticks_simulated = 39628.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6.67 | 1.33 | **4** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 75.01 | 77.05 | **76.03** |
| possession_pct | 62.74 | 37.26 | **50** |
| shots | 14.67 | 4 | **9.33** |
| shots_on_target | 11.33 | 2.67 | **7** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 4 | **9.33** |
| goals_per_shot | 0.47 | 0.51 | **0.49** |
| mean_distance_m | 10.76 | 9.24 | **10.00** |
| outside_box_pct | 1.59 | 0 | **0.79** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.64 | 4.00 | **9.32** |
| sot_pct | 75.97 | 75.56 | **75.76** |
| xg | 2.74 | 0.87 | **1.81** |
| xg_per_10min | 2.74 | 0.87 | **1.80** |
| xg_per_shot | 0.19 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 175.4 | 131.4 | **153.4** |
| clearances_per_10min | 6.99 | 9.32 | **8.16** |
| completion.ground_pct | 77.80 | 83.90 | **80.85** |
| completion.lofted_pct | 48.98 | 16.89 | **32.94** |
| completion.switch_pct | 0 | 100 | **50** |
| completion.through_pct | 91.40 | 89.03 | **90.22** |
| completion_pct | 73.36 | 72.86 | **73.11** |
| forward_share_pct | 52.53 | 59.95 | **56.24** |
| ground_share_pct | 40.24 | 50.08 | **45.16** |
| intercepted_pct | 17.36 | 25.39 | **21.37** |
| lofted_share_pct | 29.51 | 19.10 | **24.30** |
| mean_length_m | 16.30 | 14.65 | **15.47** |
| restart_passes_per_10min | 6.66 | 24.63 | **15.64** |
| switch_share_pct | 0.18 | 0.27 | **0.23** |
| through_share_pct | 30.25 | 30.82 | **30.54** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.96 | 28.29 | **29.13** |
| interceptions_per_10min | 32.95 | 29.95 | **31.45** |
| tackle_attempts_per_10min | 26.95 | 11.32 | **19.13** |
| tackle_success_pct | 65.33 | 53.24 | **59.28** |
| tackles_won_per_10min | 17.30 | 6.66 | **11.98** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.23 | **0.23** |
| closing_down_median_s | 0.08 | 0.01 | **0.05** |
| closing_down_unpressed_pct | 39.22 | 55.88 | **47.55** |
| pressure_share_pct | 46.80 | 29.05 | **37.93** |
| receptions_per_10min | 155.1 | 191.7 | **173.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.33 | 18.61 | **16.47** |
| goals_within_10s_per_10min | 3.99 | 1.00 | **2.50** |
| high_turnovers_won_per_10min | 26.63 | 6.99 | **16.81** |
| shot_pct_of_high_turnovers | 28.01 | 26.11 | **27.06** |
| shots_within_10s_per_10min | 9.32 | 1.67 | **5.49** |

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
| carrier_episodes_per_10min | 22.63 | 56.58 | **39.61** |
| controlled_player_episodes_per_10min | 131.5 | 116.8 | **124.1** |
| episodes_per_10min | 198.0 | 198.0 | **198.0** |
| initiated_per_10min | 132.1 | 65.90 | **99.02** |
| off_ball_episodes_per_10min | 118.8 | 118.8 | **118.8** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.55 | 1.26 | **0.91** |
| hands.hold_mean_s | 1.65 | 0.77 | **1.21** |
| hands.holds | 0.33 | 4.33 | **2.33** |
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



## Compare against docs/match-analytics-r6-baseline-baseline.json

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 14.67 | 4 | **3.67** | 3.67 | n/a |
| match.shots_on_target | 11.33 | 2.67 | **4.25** | 4.25 | n/a |
| match.goals | 6.67 | 1.33 | **5.00** | 5.00 | n/a |
| shot.xg | 2.74 | 0.87 | **3.15** | 3.15 | n/a |
| match.possession_pct | 62.74 | 37.26 | **1.68** | 1.68 | n/a |
| def.tackles_won_per_10min | 17.30 | 6.66 | **2.60** | 2.60 | n/a |
| def.interceptions_per_10min | 32.95 | 29.95 | **1.10** | 1.10 | n/a |
| contact.initiated_per_10min | 132.1 | 65.90 | **2.01** | 2.01 | n/a |
| contact.carrier_episodes_per_10min | 22.63 | 56.58 | **0.40** | 0.40 | n/a |
| contact.controlled_player_episodes_per_10min | 131.5 | 116.8 | **1.13** | 1.13 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 23.67 | 6.33 | **3.74** | 3.74 | n/a |
| match.shots_on_target | 16.33 | 4 | **4.08** | 4.08 | n/a |
| match.goals | 6 | 2.67 | **2.25** | 2.25 | n/a |
| shot.xg | 5.47 | 2.21 | **2.47** | 2.47 | n/a |
| match.possession_pct | 61.63 | 38.37 | **1.61** | 1.61 | n/a |
| def.tackles_won_per_10min | 35.29 | 16.32 | **2.16** | 2.16 | n/a |
| def.interceptions_per_10min | 28.96 | 27.30 | **1.06** | 1.06 | n/a |
| contact.initiated_per_10min | 236.8 | 62.61 | **3.78** | 3.78 | n/a |
| contact.carrier_episodes_per_10min | 29.96 | 163.9 | **0.18** | 0.18 | n/a |
| contact.controlled_player_episodes_per_10min | 246.4 | 230.5 | **1.07** | 1.07 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 16 **high** / 17.67 **high** | 63.02 **high** / 67.86 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 88.89 / 88.46 |
| 5v5_professional_vs_professional_10min_3x1 | 14.33 **high** / 17.67 **high** | 54.89 **high** / 37.98 **low** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 83.19 / 85.62 |
| 11v11_professional_vs_professional_10min_3x1 | 5 / 6 | 43.89 **low** / 48.61 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 78.28 / 78.70 |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 23.67 **high** / 6.33 **low** | 68.90 **high** / 75.56 **high** | 1.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 75.54 **low** / 76.33 **low** |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 14.67 **high** / 4 | 75.97 **high** / 75.56 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 73.36 **low** / 72.86 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6f4efc66c8355c45` | |
| 2 | `4213df94be060b1d` | |
| 3 | `401110ad9dec749a` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.72, shots_total = 33.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 3 | 2.67 | **2.83** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 89.91 | 88.70 | **89.30** |
| possession_pct | 49.02 | 50.98 | **50** |
| shots | 16 | 17.67 | **16.83** |
| shots_on_target | 9.67 | 12 | **10.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 17.67 | **16.83** |
| goals_per_shot | 0.18 | 0.16 | **0.17** |
| mean_distance_m | 10.55 | 10.65 | **10.60** |
| outside_box_pct | 27.89 | 26.89 | **27.39** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.97 | 17.64 | **16.80** |
| sot_pct | 63.02 | 67.86 | **65.44** |
| xg | 3.50 | 3.36 | **3.43** |
| xg_per_10min | 3.50 | 3.35 | **3.42** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.0 | 181.7 | **183.9** |
| clearances_per_10min | 4.33 | 1.99 | **3.16** |
| completion.ground_pct | 93.06 | 91.63 | **92.35** |
| completion.lofted_pct | 47.17 | 50.15 | **48.66** |
| completion.switch_pct | 69.44 | 92.86 | **81.15** |
| completion.through_pct | 93.67 | 91.86 | **92.77** |
| completion_pct | 88.89 | 88.46 | **88.68** |
| forward_share_pct | 58.53 | 55.86 | **57.20** |
| ground_share_pct | 48.93 | 50.54 | **49.73** |
| intercepted_pct | 6.98 | 7.52 | **7.25** |
| lofted_share_pct | 10.04 | 7.70 | **8.87** |
| mean_length_m | 12.60 | 12.21 | **12.40** |
| restart_passes_per_10min | 12.64 | 17.63 | **15.14** |
| switch_share_pct | 3.22 | 1.46 | **2.34** |
| through_share_pct | 41.03 | 41.77 | **41.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.97 | 9.65 | **10.81** |
| interceptions_per_10min | 13.64 | 12.98 | **13.31** |
| tackle_attempts_per_10min | 18.97 | 16.97 | **17.97** |
| tackle_success_pct | 72.14 | 65.37 | **68.75** |
| tackles_won_per_10min | 13.64 | 10.98 | **12.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.37 | **0.35** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 60.51 | 59.87 | **60.19** |
| pressure_share_pct | 22.75 | 18.84 | **20.79** |
| receptions_per_10min | 199.0 | 205.6 | **202.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10 | 4.76 | **7.38** |
| goals_within_10s_per_10min | 1.33 | 0.33 | **0.83** |
| high_turnovers_won_per_10min | 9.65 | 5.66 | **7.65** |
| shot_pct_of_high_turnovers | 53.33 | 42.06 | **47.70** |
| shots_within_10s_per_10min | 5.99 | 2.66 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.66 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.66 | 0.33 | **0.50** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.98 | 12.31 | **12.15** |
| controlled_player_episodes_per_10min | 55.56 | 56.90 | **56.23** |
| episodes_per_10min | 113.5 | 113.5 | **113.5** |
| initiated_per_10min | 56.23 | 57.23 | **56.73** |
| off_ball_episodes_per_10min | 89.17 | 89.17 | **89.17** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.82 | **1.94** |
| hands.hold_mean_s | 1.17 | 1.13 | **1.15** |
| hands.holds | 5.67 | 6.67 | **6.17** |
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

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2af487210a6edd01` | |
| 2 | `05831ea3aeef2bf4` | |
| 3 | `7306539e3bcfbbeb` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 95.34, shots_total = 32, ticks_simulated = 37769.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.08 | 88.68 | **87.38** |
| possession_pct | 46.83 | 53.17 | **50** |
| shots | 14.33 | 17.67 | **16** |
| shots_on_target | 8.33 | 6.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.33 | 17.67 | **16** |
| goals_per_shot | 0.04 | 0.08 | **0.06** |
| mean_distance_m | 11.24 | 11.31 | **11.27** |
| outside_box_pct | 46.57 | 40.16 | **43.36** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.33 | 17.67 | **16** |
| sot_pct | 54.89 | 37.98 | **46.43** |
| xg | 2.69 | 3.13 | **2.91** |
| xg_per_10min | 2.69 | 3.13 | **2.91** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 178.7 | **167.3** |
| clearances_per_10min | 6 | 3.67 | **4.83** |
| completion.ground_pct | 90.52 | 95.66 | **93.09** |
| completion.lofted_pct | 41.03 | 31.83 | **36.43** |
| completion.switch_pct | 68.06 | 60.16 | **64.11** |
| completion.through_pct | 87.52 | 88.96 | **88.24** |
| completion_pct | 83.19 | 85.62 | **84.40** |
| forward_share_pct | 56.98 | 58.07 | **57.52** |
| ground_share_pct | 47.49 | 50.06 | **48.78** |
| intercepted_pct | 13.86 | 11.92 | **12.89** |
| lofted_share_pct | 12.16 | 11.78 | **11.97** |
| mean_length_m | 12.32 | 12.43 | **12.37** |
| restart_passes_per_10min | 15.67 | 13.67 | **14.67** |
| switch_share_pct | 3.17 | 4.75 | **3.96** |
| through_share_pct | 40.34 | 38.16 | **39.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.33 | **17.33** |
| interceptions_per_10min | 21 | 21.67 | **21.33** |
| tackle_attempts_per_10min | 17.67 | 12.67 | **15.17** |
| tackle_success_pct | 51.32 | 69.35 | **60.33** |
| tackles_won_per_10min | 8.67 | 8.67 | **8.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.35 | **0.34** |
| closing_down_median_s | 0.08 | 0.19 | **0.13** |
| closing_down_unpressed_pct | 54.28 | 55.20 | **54.74** |
| pressure_share_pct | 24.92 | 21.11 | **23.02** |
| receptions_per_10min | 200 | 174.7 | **187.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.33 | 3.33 | **8.33** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 5.67 | 9.67 | **7.67** |
| shot_pct_of_high_turnovers | 51.43 | 32.86 | **42.14** |
| shots_within_10s_per_10min | 3 | 3.33 | **3.17** |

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
| carrier_episodes_per_10min | 12 | 14.33 | **13.17** |
| controlled_player_episodes_per_10min | 50.67 | 50.67 | **50.67** |
| episodes_per_10min | 106.3 | 106.3 | **106.3** |
| initiated_per_10min | 49.33 | 57 | **53.17** |
| off_ball_episodes_per_10min | 80 | 80 | **80** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 2.09 | **2.12** |
| hands.hold_mean_s | 1.36 | 1.27 | **1.31** |
| hands.holds | 3.67 | 7 | **5.33** |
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

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c44027b0343d457` | |
| 2 | `553f085eb8c1a6db` | |
| 3 | `9e2d4509cd3b8fec` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.27, shots_total = 11, ticks_simulated = 37012

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.97 | 82.46 | **82.22** |
| possession_pct | 50.92 | 49.08 | **50** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6 | **5.50** |
| goals_per_shot | 0 | 0.22 | **0.11** |
| mean_distance_m | 12.95 | 11.57 | **12.26** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 6 | **5.50** |
| sot_pct | 43.89 | 48.61 | **46.25** |
| xg | 0.74 | 1.08 | **0.91** |
| xg_per_10min | 0.74 | 1.08 | **0.91** |
| xg_per_shot | 0.15 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 138 | **146.8** |
| clearances_per_10min | 4.33 | 6.33 | **5.33** |
| completion.ground_pct | 89.82 | 93.09 | **91.46** |
| completion.lofted_pct | 39.61 | 36.60 | **38.11** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 91.81 | 90.86 | **91.34** |
| completion_pct | 78.28 | 78.70 | **78.49** |
| forward_share_pct | 59.48 | 62.61 | **61.04** |
| ground_share_pct | 40.07 | 38.99 | **39.53** |
| intercepted_pct | 17.06 | 18.65 | **17.85** |
| lofted_share_pct | 24.29 | 23.84 | **24.07** |
| mean_length_m | 15.77 | 16.73 | **16.25** |
| restart_passes_per_10min | 8.33 | 6.67 | **7.50** |
| switch_share_pct | 0.82 | 1.45 | **1.14** |
| through_share_pct | 35.63 | 37.16 | **36.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 23 | **20.67** |
| interceptions_per_10min | 25.67 | 26.33 | **26** |
| tackle_attempts_per_10min | 14 | 14.67 | **14.33** |
| tackle_success_pct | 66.51 | 62.31 | **64.41** |
| tackles_won_per_10min | 9.33 | 9 | **9.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.34 | **0.33** |
| closing_down_median_s | 0.01 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 62.39 | 60.46 | **61.42** |
| pressure_share_pct | 22.25 | 21.33 | **21.79** |
| receptions_per_10min | 155 | 166.7 | **160.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.54 | **3.77** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 5.67 | 9 | **7.33** |
| shot_pct_of_high_turnovers | 32.59 | 35.71 | **34.15** |
| shots_within_10s_per_10min | 1.33 | 3.33 | **2.33** |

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
| carrier_episodes_per_10min | 14.67 | 11 | **12.83** |
| controlled_player_episodes_per_10min | 60 | 62.33 | **61.17** |
| episodes_per_10min | 115.7 | 115.7 | **115.7** |
| initiated_per_10min | 50.67 | 65 | **57.83** |
| off_ball_episodes_per_10min | 90 | 90 | **90** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.56 | **1.33** |
| hands.hold_mean_s | 1.09 | 1.28 | **1.18** |
| hands.holds | 1.33 | 2 | **1.67** |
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

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2d28ef96510a0343` | |
| 2 | `88b7f4c393f34151` | |
| 3 | `28906181d877a096` | |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 89.38, shots_total = 30, ticks_simulated = 40377

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 6 | 2.67 | **4.33** |
| offsides | 1.33 | 0.33 | **0.83** |
| passes_completed_pct | 77.23 | 79.24 | **78.24** |
| possession_pct | 61.63 | 38.37 | **50** |
| shots | 23.67 | 6.33 | **15** |
| shots_on_target | 16.33 | 4 | **10.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23.67 | 6.33 | **15** |
| goals_per_shot | 0.26 | 0.36 | **0.31** |
| mean_distance_m | 9.51 | 10.25 | **9.88** |
| outside_box_pct | 16.91 | 46.67 | **31.79** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 23.63 | 6.33 | **14.98** |
| sot_pct | 68.90 | 75.56 | **72.23** |
| xg | 5.47 | 2.21 | **3.84** |
| xg_per_10min | 5.46 | 2.21 | **3.84** |
| xg_per_shot | 0.23 | 0.32 | **0.27** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 201.1 | 147.1 | **174.1** |
| clearances_per_10min | 6.33 | 11.31 | **8.82** |
| completion.ground_pct | 77.24 | 88.48 | **82.86** |
| completion.lofted_pct | 51.88 | 21.35 | **36.61** |
| completion.switch_pct | 61.11 | 50 | **55.56** |
| completion.through_pct | 88.95 | 80.31 | **84.63** |
| completion_pct | 75.54 | 76.33 | **75.93** |
| forward_share_pct | 54.05 | 57.97 | **56.01** |
| ground_share_pct | 58.88 | 53.10 | **55.99** |
| intercepted_pct | 13.60 | 19.71 | **16.65** |
| lofted_share_pct | 17.60 | 14.14 | **15.87** |
| mean_length_m | 12.48 | 12.00 | **12.24** |
| restart_passes_per_10min | 12.99 | 32.61 | **22.80** |
| switch_share_pct | 1.34 | 2.52 | **1.93** |
| through_share_pct | 23.52 | 32.76 | **28.14** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 30.62 | 17.32 | **23.97** |
| interceptions_per_10min | 28.96 | 27.30 | **28.13** |
| tackle_attempts_per_10min | 56.59 | 19.98 | **38.29** |
| tackle_success_pct | 62.56 | 82.07 | **72.32** |
| tackles_won_per_10min | 35.29 | 16.32 | **25.80** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.15 | 0.15 | **0.15** |
| closing_down_median_s | 0.07 | 0 | **0.04** |
| closing_down_unpressed_pct | 32.54 | 51.33 | **41.94** |
| pressure_share_pct | 53.78 | 28.10 | **40.94** |
| receptions_per_10min | 178.7 | 227.0 | **202.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.66 | 11.67 | **11.66** |
| goals_within_10s_per_10min | 4.66 | 1.33 | **3.00** |
| high_turnovers_won_per_10min | 38.61 | 8.99 | **23.80** |
| shot_pct_of_high_turnovers | 36.05 | 29.44 | **32.75** |
| shots_within_10s_per_10min | 14.98 | 3.00 | **8.99** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1.66 | 0.67 | **1.16** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.66 | 0.67 | **1.16** |
| fouls_per_yellow | 3 | NaN | **3** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 29.96 | 163.9 | **96.91** |
| controlled_player_episodes_per_10min | 246.4 | 230.5 | **238.4** |
| episodes_per_10min | 299.4 | 299.4 | **299.4** |
| initiated_per_10min | 236.8 | 62.61 | **149.7** |
| off_ball_episodes_per_10min | 105.5 | 105.5 | **105.5** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 2.18 | **1.78** |
| hands.hold_mean_s | 0.95 | 0.94 | **0.94** |
| hands.holds | 1.67 | 17.67 | **9.67** |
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

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `268c5815f263000d` | |
| 2 | `43b07ef1c57f4ef4` | |
| 3 | `bee51cb10e7d9d49` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.02, shots_total = 18.67, ticks_simulated = 39628.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6.67 | 1.33 | **4** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 75.01 | 77.05 | **76.03** |
| possession_pct | 62.74 | 37.26 | **50** |
| shots | 14.67 | 4 | **9.33** |
| shots_on_target | 11.33 | 2.67 | **7** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 4 | **9.33** |
| goals_per_shot | 0.47 | 0.51 | **0.49** |
| mean_distance_m | 10.76 | 9.24 | **10.00** |
| outside_box_pct | 1.59 | 0 | **0.79** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.64 | 4.00 | **9.32** |
| sot_pct | 75.97 | 75.56 | **75.76** |
| xg | 2.74 | 0.87 | **1.81** |
| xg_per_10min | 2.74 | 0.87 | **1.80** |
| xg_per_shot | 0.19 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 175.4 | 131.4 | **153.4** |
| clearances_per_10min | 6.99 | 9.32 | **8.16** |
| completion.ground_pct | 77.80 | 83.90 | **80.85** |
| completion.lofted_pct | 48.98 | 16.89 | **32.94** |
| completion.switch_pct | 0 | 100 | **50** |
| completion.through_pct | 91.40 | 89.03 | **90.22** |
| completion_pct | 73.36 | 72.86 | **73.11** |
| forward_share_pct | 52.53 | 59.95 | **56.24** |
| ground_share_pct | 40.24 | 50.08 | **45.16** |
| intercepted_pct | 17.36 | 25.39 | **21.37** |
| lofted_share_pct | 29.51 | 19.10 | **24.30** |
| mean_length_m | 16.30 | 14.65 | **15.47** |
| restart_passes_per_10min | 6.66 | 24.63 | **15.64** |
| switch_share_pct | 0.18 | 0.27 | **0.23** |
| through_share_pct | 30.25 | 30.82 | **30.54** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.96 | 28.29 | **29.13** |
| interceptions_per_10min | 32.95 | 29.95 | **31.45** |
| tackle_attempts_per_10min | 26.95 | 11.32 | **19.13** |
| tackle_success_pct | 65.33 | 53.24 | **59.28** |
| tackles_won_per_10min | 17.30 | 6.66 | **11.98** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.23 | **0.23** |
| closing_down_median_s | 0.08 | 0.01 | **0.05** |
| closing_down_unpressed_pct | 39.22 | 55.88 | **47.55** |
| pressure_share_pct | 46.80 | 29.05 | **37.93** |
| receptions_per_10min | 155.1 | 191.7 | **173.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.33 | 18.61 | **16.47** |
| goals_within_10s_per_10min | 3.99 | 1.00 | **2.50** |
| high_turnovers_won_per_10min | 26.63 | 6.99 | **16.81** |
| shot_pct_of_high_turnovers | 28.01 | 26.11 | **27.06** |
| shots_within_10s_per_10min | 9.32 | 1.67 | **5.49** |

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
| carrier_episodes_per_10min | 22.63 | 56.58 | **39.61** |
| controlled_player_episodes_per_10min | 131.5 | 116.8 | **124.1** |
| episodes_per_10min | 198.0 | 198.0 | **198.0** |
| initiated_per_10min | 132.1 | 65.90 | **99.02** |
| off_ball_episodes_per_10min | 118.8 | 118.8 | **118.8** |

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
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.55 | 1.26 | **0.91** |
| hands.hold_mean_s | 1.65 | 0.77 | **1.21** |
| hands.holds | 0.33 | 4.33 | **2.33** |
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


## 5v5 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 8 | 7.83 | -0.17 |
| aerial.headers_clear | 0.83 | 1.17 | +0.33 |
| aerial.headers_pass | 4.50 | 3 | -1.50 |
| aerial.headers_shot | 2.67 | 3.67 | +1.00 |
| aerial.jumps_gk | 17.33 | 10.50 | -6.83 |
| aerial.jumps_outfield | 17.67 | 17.83 | +0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.06 | +0.05 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.63 | 2.36 | +0.73 |
| collision.any.stuck_mean_ticks | 24.03 | 23.21 | -0.82 |
| collision.any.stuck_pairs | 6.67 | 6 | -0.67 |
| collision.any.ticks_gt1cm_per_min | 4.20 | 6.79 | +2.59 |
| collision.any.ticks_per_min | 19.30 | 21.87 | +2.57 |
| collision.correction_vel_corrected_p50_mps | 0.54 | 0.73 | +0.19 |
| collision.correction_vel_corrected_p99_mps | 12.84 | 13.16 | +0.32 |
| collision.correction_vel_corrected_pct | 0.08 | 0.09 | +0.02 |
| collision.correction_vel_max_mps | 13.17 | 14.00 | +0.84 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.08 | +0.02 |
| collision.opponent.depth_max_m | 0.02 | 0.06 | +0.05 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.60 | 2.33 | +0.73 |
| collision.opponent.stuck_mean_ticks | 24.03 | 23.21 | -0.82 |
| collision.opponent.stuck_pairs | 6.67 | 6 | -0.67 |
| collision.opponent.ticks_gt1cm_per_min | 4.20 | 6.79 | +2.59 |
| collision.opponent.ticks_per_min | 19.10 | 21.87 | +2.77 |
| collision.teammate.depth_max_m | 0.00 | 0.02 | +0.02 |
| collision.teammate.depth_mean_m | 0.00 | 0.01 | +0.01 |
| collision.teammate.events_per_min | 0.02 | 0.02 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.12 | +0.12 |
| collision.teammate.ticks_per_min | 0.10 | 0.13 | +0.03 |
| collisions.depth.carrier_episode_mean_ticks | 11.70 | 10.87 | -0.83 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 733.9 | 836.2 | +102.32 |
| collisions.depth.max_cm | 1.51 | 6.03 | +4.52 |
| collisions.depth.mean_cm | 0.61 | 0.77 | +0.15 |
| collisions.depth.onset_closing_speed_deep_mean_mps | n/a | 3.39 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | 2.23 | 1.50 | -0.73 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.23 | 1.45 | -0.78 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| contact.carrier_episodes_per_10min | 11.00 | 12.15 | +1.15 |
| contact.controlled_player_episodes_per_10min | 48.16 | 56.23 | +8.07 |
| contact.episodes_per_10min | 97.31 | 113.5 | +16.15 |
| contact.initiated_per_10min | 48.66 | 56.73 | +8.07 |
| contact.off_ball_episodes_per_10min | 75.32 | 89.17 | +13.85 |
| coord.cruise_over72_pct | 37.84 | 35.79 | -2.05 |
| coord.dual_chaser_pct_of_loose | 16.15 | 19.30 | +3.16 |
| coord.dual_chaser_ticks_per_min | 333.1 | 394.5 | +61.31 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.05 | +0.04 |
| coord.engagers3_ticks_per_min | 0.07 | 0.37 | +0.30 |
| coord.mark_steal_per_defender_min | 0.27 | 0.25 | -0.02 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 7.66 | 10.81 | +3.15 |
| def.interceptions_per_10min | 11.83 | 13.31 | +1.48 |
| def.tackle_attempts_per_10min | 8.00 | 17.97 | +9.97 |
| def.tackle_success_pct | 67.15 | 68.75 | +1.61 |
| def.tackles_won_per_10min | 5.17 | 12.31 | +7.15 |
| gk.catch_share_pct | 56.78 | 42.80 | -13.98 |
| gk.catches | 11.67 | 5 | -6.67 |
| gk.claims_non_save | 1.67 | 2.17 | +0.50 |
| gk.dive.count | 18.33 | 11.50 | -6.83 |
| gk.dive.down_max_ticks | 35.67 | 44 | +8.33 |
| gk.dive.down_mean_ticks | 23.01 | 18.46 | -4.54 |
| gk.dive.duration_max_ticks | 47.67 | 64.50 | +16.83 |
| gk.dive.duration_mean_ticks | 31.47 | 29.85 | -1.62 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 2.63 | 9.94 | +7.30 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 229.3 | 159.0 | -70.24 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 240.1 | 173.0 | -67.09 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 44.49 | 23.44 | -21.05 |
| gk.dive.live_ball_down_ticks | 284.7 | 196.8 | -87.83 |
| gk.dive.live_ball_down_ticks_per_10min | 284.6 | 196.5 | -88.14 |
| gk.dive.per_10min | 18.33 | 11.48 | -6.85 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 61.17 | 58.22 | -2.95 |
| gk.excursion_mean_s | 0.40 | 0.12 | -0.28 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 13.33 | 7.17 | -6.17 |
| gk.goals_conceded | 1.83 | 2.83 | +1.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 1.83 | +0.83 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.88 | 1.94 | +0.05 |
| gk.hands.hold_mean_s | 1.18 | 1.15 | -0.03 |
| gk.hands.holds | 12.67 | 6.17 | -6.50 |
| gk.line_dist_at_conceded_shot_mean_m | 1.98 | 3.25 | +1.28 |
| gk.line_dist_max_m | 5.83 | 5.57 | -0.25 |
| gk.line_dist_mean_m | 3.03 | 3.05 | +0.02 |
| gk.parries | 8.83 | 6 | -2.83 |
| gk.parry_central_rest_pct | 3.33 | 7.54 | +4.21 |
| gk.pct_outside_6yd | 0.07 | 0.04 | -0.03 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 0.33 | 0.50 | +0.17 |
| gk.rush_per_10min | 0.33 | 0.50 | +0.17 |
| gk.saves | 20.50 | 11.50 | -9.00 |
| gk.tips_over | 0 | 0.50 | +0.50 |
| match.fouls | 0.17 | 0.50 | +0.33 |
| match.goals | 1.83 | 2.83 | +1.00 |
| match.offsides | 1 | 1.33 | +0.33 |
| match.passes_completed_pct | 90.06 | 89.30 | -0.76 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 25.50 | 16.83 | -8.67 |
| match.shots_on_target | 21.33 | 10.83 | -10.50 |
| move.accel_from_pos_mean_mps2 | 10.86 | 11.39 | +0.53 |
| move.accel_gt10_pct | 50.76 | 53.29 | +2.53 |
| move.accel_mean_mps2 | 10.84 | 11.33 | +0.49 |
| move.class_time_pct.0 | 12.07 | 12.41 | +0.34 |
| move.class_time_pct.1 | 7.53 | 7.62 | +0.10 |
| move.class_time_pct.2 | 66.07 | 65.25 | -0.82 |
| move.class_time_pct.3 | 14.34 | 14.71 | +0.38 |
| move.dspeed_max_mps_per_tick | 3.85 | 4.38 | +0.52 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.48 | +0.07 |
| move.heading_change_pct.0_10 | 99.45 | 99.35 | -0.10 |
| move.heading_change_pct.10_45 | 0.53 | 0.62 | +0.09 |
| move.heading_change_pct.45_90 | 0.02 | 0.03 | +0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 16.71 | 20.61 | +3.90 |
| move.lateral_accel_mean_mps2 | 8.15 | 8.61 | +0.46 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 110.0 | 125.8 | +15.75 |
| move.side_flips_by_class.0_share_pct | 36.78 | 37.69 | +0.91 |
| move.side_flips_by_class.1_per_player_min | 45.69 | 49.01 | +3.31 |
| move.side_flips_by_class.1_share_pct | 9.53 | 9.03 | -0.50 |
| move.side_flips_by_class.2_per_player_min | 24.16 | 28.24 | +4.08 |
| move.side_flips_by_class.2_share_pct | 44.24 | 44.47 | +0.23 |
| move.side_flips_by_class.3_per_player_min | 23.82 | 24.83 | +1.01 |
| move.side_flips_by_class.3_share_pct | 9.45 | 8.81 | -0.64 |
| move.side_flips_cause.desired_per_player_min | 14.79 | 17.75 | +2.95 |
| move.side_flips_cause.filter_per_player_min | 17.56 | 19.27 | +1.71 |
| move.side_flips_cause.limiter_per_player_min | 2.09 | 2.25 | +0.16 |
| move.side_flips_cause.sampler_per_player_min | 1.63 | 2.16 | +0.53 |
| move.side_flips_per_player_min | 36.08 | 41.43 | +5.35 |
| move.side_flips_schmitt_per_player_min | 40.03 | 41.90 | +1.87 |
| move.side_flips_speed_ge3_per_player_min | 46.75 | 53.85 | +7.10 |
| move.side_flips_speed_lt3_per_player_min | 11.89 | 14.39 | +2.49 |
| move.speed_oscillation_pct | 4.45 | 4.72 | +0.27 |
| move.turn_rate_mean_deg_per_s | 100.2 | 106.5 | +6.29 |
| pass.attempts_per_10min | 161.8 | 183.9 | +22.05 |
| pass.clearances_per_10min | 2.50 | 3.16 | +0.66 |
| pass.completion.ground_pct | 94.15 | 92.35 | -1.81 |
| pass.completion.lofted_pct | 42.10 | 48.66 | +6.56 |
| pass.completion.switch_pct | 69.93 | 81.15 | +11.22 |
| pass.completion.through_pct | 93.50 | 92.77 | -0.73 |
| pass.completion_pct | 87.81 | 88.68 | +0.87 |
| pass.forward_share_pct | 64.76 | 57.20 | -7.57 |
| pass.ground_share_pct | 45.48 | 49.73 | +4.25 |
| pass.intercepted_pct | 7.38 | 7.25 | -0.13 |
| pass.lofted_share_pct | 11.27 | 8.87 | -2.40 |
| pass.mean_length_m | 13.70 | 12.40 | -1.30 |
| pass.restart_passes_per_10min | 13.33 | 15.14 | +1.81 |
| pass.switch_share_pct | 5.75 | 2.34 | -3.41 |
| pass.through_share_pct | 43.25 | 41.40 | -1.85 |
| press.closing_down_mean_s | 0.37 | 0.35 | -0.03 |
| press.closing_down_median_s | 0.18 | 0.09 | -0.09 |
| press.closing_down_unpressed_pct | 63.52 | 60.19 | -3.33 |
| press.pressure_share_pct | 18.29 | 20.79 | +2.50 |
| press.receptions_per_10min | 176.5 | 202.3 | +25.85 |
| punish.goal_pct_of_high_turnovers | 16.67 | 7.38 | -9.29 |
| punish.goals_within_10s_per_10min | 0.67 | 0.83 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 7.65 | +3.15 |
| punish.shot_pct_of_high_turnovers | 81.94 | 47.70 | -34.25 |
| punish.shots_within_10s_per_10min | 3.67 | 4.33 | +0.66 |
| ref.advantages_played | 0.17 | 0.50 | +0.33 |
| ref.fouls | 0.17 | 0.50 | +0.33 |
| ref.fouls.challenge_per_10min | 0.17 | 0.50 | +0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.50 | +0.33 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 7.83 | 7.34 | -0.49 |
| shape.attacking.anchor_dist_m.forward | 15.01 | 13.78 | -1.23 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 | 1.17 | -0.09 |
| shape.attacking.anchor_dist_m.midfielder | 16.19 | 17.34 | +1.15 |
| shape.attacking.anchor_dist_shape_m.defender | 6.88 | 7.38 | +0.51 |
| shape.attacking.anchor_dist_shape_m.forward | 10.24 | 9.70 | -0.54 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.22 | 11.77 | +0.55 |
| shape.attacking.bbox_area_m2 | 342.7 | 359.5 | +16.80 |
| shape.attacking.bbox_depth_m | 19.19 | 21.58 | +2.39 |
| shape.attacking.bbox_width_m | 17.03 | 16.14 | -0.89 |
| shape.attacking.length_m | 19.19 | 21.58 | +2.39 |
| shape.attacking.nearest_mate_mean_m | 10.56 | 10.86 | +0.30 |
| shape.attacking.nearest_mate_p10_m | 3.96 | 3.72 | -0.24 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.51 | 10.01 | +0.50 |
| shape.attacking.width_m | 17.03 | 16.14 | -0.89 |
| shape.defending.anchor_dist_m.defender | 7.26 | 7.30 | +0.04 |
| shape.defending.anchor_dist_m.forward | 14.55 | 16.96 | +2.41 |
| shape.defending.anchor_dist_m.goalkeeper | 1.35 | 1.40 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 15.24 | 15.26 | +0.03 |
| shape.defending.anchor_dist_shape_m.defender | 8.06 | 8.85 | +0.79 |
| shape.defending.anchor_dist_shape_m.forward | 9.42 | 9.98 | +0.56 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.83 | 10.00 | -0.83 |
| shape.defending.bbox_area_m2 | 334.6 | 280.2 | -54.45 |
| shape.defending.bbox_depth_m | 20.20 | 17.16 | -3.04 |
| shape.defending.bbox_width_m | 16.19 | 15.65 | -0.54 |
| shape.defending.length_m | 20.20 | 17.16 | -3.04 |
| shape.defending.line_x_std_m | 6.25 | 5.18 | -1.07 |
| shape.defending.line_x_variance_m2 | 60.38 | 46.53 | -13.84 |
| shape.defending.nearest_mate_mean_m | 10.60 | 9.61 | -1.00 |
| shape.defending.nearest_mate_p10_m | 4.33 | 3.68 | -0.65 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.56 | 66.82 | +0.26 |
| shape.defending.stretch_m | 9.61 | 8.66 | -0.95 |
| shape.defending.swarm2_pct | 0.11 | 0.63 | +0.51 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.19 | 15.65 | -0.54 |
| shot.count | 25.50 | 16.83 | -8.67 |
| shot.goals_per_shot | 0.07 | 0.17 | +0.10 |
| shot.mean_distance_m | 13.57 | 10.60 | -2.97 |
| shot.outside_box_pct | 67.27 | 27.39 | -39.88 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 25.49 | 16.80 | -8.69 |
| shot.sot_pct | 83.86 | 65.44 | -18.42 |
| shot.xg | 3.38 | 3.43 | +0.06 |
| shot.xg_per_10min | 3.37 | 3.42 | +0.05 |
| shot.xg_per_shot | 0.13 | 0.20 | +0.07 |
| support.carrier_pct_of_open_play | 18.83 | 20.42 | +1.59 |
| support.cluster_pct | 4.66 | 5.68 | +1.02 |
| support.depth_m | 20.56 | 22.43 | +1.86 |
| support.forward_options_mean | 0.30 | 0.23 | -0.07 |
| support.nearest_option_dist_m | 12.23 | 12.83 | +0.61 |
| support.open_options_mean | 1.49 | 1.33 | -0.17 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 74.82 | 74.48 | -0.34 |
| support.passes_completed_tracked | 129.8 | 155.3 | +25.50 |
| support.release_pass_completed_pct | 77.99 | 78.14 | +0.15 |
| support.releases_per_10min | 15.83 | 21.30 | +5.47 |
| support.run_abandon_per_10min | 0 | 0.33 | +0.33 |
| support.runs_in_behind_per_10min | 2.33 | 4.50 | +2.16 |
| support.ticks_with_le1_option_pct | 47.31 | 54.68 | +7.37 |
| support.width_m | 16.49 | 15.97 | -0.52 |
| trans.count_per_10min | 26.16 | 25.45 | -0.71 |
| trans.counterpress_pct | 30.02 | 41.73 | +11.71 |
| trans.forward_recovery_speed_mps_0_5s | 6.39 | 6.46 | +0.07 |
| trans.forward_sprint_share_0_5s | 62.52 | 61.61 | -0.90 |
| trans.forward_sprint_share_0_5s_7mps | 47.38 | 46.91 | -0.47 |
| trans.forwards_staying_high_mean | 0.78 | 0.74 | -0.04 |
| trans.in_shape_at_turnover_pct | 77.88 | 58.59 | -19.30 |
| trans.mid_recovery_speed_mps_0_5s | 6.33 | 6.26 | -0.07 |
| trans.mid_sprint_share_0_5s | 62.18 | 59.70 | -2.49 |
| trans.mid_sprint_share_0_5s_7mps | 50.82 | 47.45 | -3.36 |
| trans.outfield_stamina_end_permille | 757.8 | 822.3 | +64.50 |
| trans.pct_outfield_behind_ball_at_3s | 66.69 | 62.65 | -4.05 |
| trans.pct_outfield_behind_ball_at_6s | 65.47 | 72.21 | +6.74 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 11.59 | 12.75 | +1.16 |
| trans.time_to_shape_s | 0.55 | 0.90 | +0.36 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.81 | 21.21 | +1.41 |
| trans.time_to_shape_static_s | 0.19 | 0.77 | +0.58 |

Final hashes identical to baseline: false

## 5v5 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.67 | 10 | +0.33 |
| aerial.headers_clear | 0.83 | 0.83 | +0.00 |
| aerial.headers_pass | 6.50 | 6.83 | +0.33 |
| aerial.headers_shot | 2.33 | 2.33 | +0.00 |
| aerial.jumps_gk | 16.50 | 10.33 | -6.17 |
| aerial.jumps_outfield | 18.67 | 16.83 | -1.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.77 | 1.40 | -1.37 |
| collision.any.stuck_mean_ticks | 24.02 | 22.81 | -1.21 |
| collision.any.stuck_pairs | 10.33 | 6.33 | -4.00 |
| collision.any.ticks_gt1cm_per_min | 9.87 | 3.77 | -6.10 |
| collision.any.ticks_per_min | 32.87 | 17.20 | -15.67 |
| collision.correction_vel_corrected_p50_mps | 0.52 | 0.62 | +0.10 |
| collision.correction_vel_corrected_p99_mps | 4.90 | 12.86 | +7.96 |
| collision.correction_vel_corrected_pct | 0.11 | 0.08 | -0.03 |
| collision.correction_vel_max_mps | 8.67 | 13.15 | +4.48 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.09 | 0.06 | -0.02 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.77 | 1.40 | -1.37 |
| collision.opponent.stuck_mean_ticks | 24.02 | 22.81 | -1.21 |
| collision.opponent.stuck_pairs | 10.33 | 6.33 | -4.00 |
| collision.opponent.ticks_gt1cm_per_min | 9.87 | 3.77 | -6.10 |
| collision.opponent.ticks_per_min | 32.87 | 17.20 | -15.67 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 13.28 | 19.06 | +5.77 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 1050.3 | 688 | -362.32 |
| collisions.depth.max_cm | 1.78 | 1.77 | -0.01 |
| collisions.depth.mean_cm | 0.69 | 0.65 | -0.04 |
| collisions.depth.onset_closing_speed_mean_mps | 1.16 | 1.38 | +0.21 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.16 | 1.38 | +0.21 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 15.33 | 13.17 | -2.17 |
| contact.controlled_player_episodes_per_10min | 58.50 | 50.67 | -7.83 |
| contact.episodes_per_10min | 104.0 | 106.3 | +2.33 |
| contact.initiated_per_10min | 52.00 | 53.17 | +1.17 |
| contact.off_ball_episodes_per_10min | 73.33 | 80 | +6.67 |
| coord.cruise_over72_pct | 37.20 | 36.43 | -0.77 |
| coord.dual_chaser_pct_of_loose | 17.94 | 20.24 | +2.30 |
| coord.dual_chaser_ticks_per_min | 356.6 | 404.3 | +47.69 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.04 | +0.03 |
| coord.engagers3_ticks_per_min | 0.08 | 0.28 | +0.20 |
| coord.mark_steal_per_defender_min | 0.23 | 0.37 | +0.14 |
| coord.max_simultaneous_chasers | 4 | 4.33 | +0.33 |
| def.interception_events_per_10min | 10.50 | 17.33 | +6.83 |
| def.interceptions_per_10min | 12.67 | 21.33 | +8.67 |
| def.tackle_attempts_per_10min | 4.50 | 15.17 | +10.67 |
| def.tackle_success_pct | 35.04 | 60.33 | +25.29 |
| def.tackles_won_per_10min | 1.50 | 8.67 | +7.17 |
| gk.catch_share_pct | 55.85 | 46.91 | -8.94 |
| gk.catches | 11.50 | 5 | -6.50 |
| gk.claims_non_save | 1.17 | 0.83 | -0.33 |
| gk.dive.count | 18 | 9.50 | -8.50 |
| gk.dive.down_max_ticks | 40.67 | 40.83 | +0.17 |
| gk.dive.down_mean_ticks | 22.88 | 17.19 | -5.69 |
| gk.dive.duration_max_ticks | 58.33 | 59 | +0.67 |
| gk.dive.duration_mean_ticks | 31.16 | 30.49 | -0.66 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.17 | +0.17 |
| gk.dive.in_goal_scored_pct | 1.04 | 4.88 | +3.84 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 224.3 | 121.2 | -103.16 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 232.3 | 134.2 | -98.16 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 45.83 | 22.67 | -23.17 |
| gk.dive.live_ball_down_ticks | 278.2 | 156.8 | -121.33 |
| gk.dive.live_ball_down_ticks_per_10min | 278.2 | 156.8 | -121.33 |
| gk.dive.per_10min | 18.00 | 9.50 | -8.50 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 61.21 | 60.12 | -1.09 |
| gk.excursion_mean_s | 0.46 | 0.46 | +0.01 |
| gk.excursions_gt1s_per_10min | 0.33 | 0.33 | +0.00 |
| gk.gathers | 12.67 | 5.83 | -6.83 |
| gk.goals_conceded | 1.33 | 1 | -0.33 |
| gk.goals_conceded_gk_gt3m_off_line | 0.83 | 0.50 | -0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.23 | 2.12 | -0.10 |
| gk.hands.hold_mean_s | 1.25 | 1.31 | +0.06 |
| gk.hands.holds | 12.17 | 5.33 | -6.83 |
| gk.line_dist_at_conceded_shot_mean_m | 1.94 | 2.10 | +0.16 |
| gk.line_dist_max_m | 6.29 | 6.69 | +0.41 |
| gk.line_dist_mean_m | 3.02 | 3.04 | +0.02 |
| gk.parries | 9 | 4.67 | -4.33 |
| gk.parry_central_rest_pct | 3.18 | 0 | -3.18 |
| gk.pct_outside_6yd | 0.10 | 0.10 | +0.01 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.67 | 0.67 | +0.00 |
| gk.rush_per_10min | 0.67 | 0.67 | +0.00 |
| gk.saves | 20.50 | 10.33 | -10.17 |
| gk.tips_over | 0 | 0.67 | +0.67 |
| match.fouls | 0 | 0 | +0.00 |
| match.goals | 1.33 | 1 | -0.33 |
| match.offsides | 0.50 | 1.17 | +0.67 |
| match.passes_completed_pct | 89.04 | 87.38 | -1.66 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 27.17 | 16 | -11.17 |
| match.shots_on_target | 21.50 | 7.50 | -14.00 |
| move.accel_from_pos_mean_mps2 | 10.75 | 11.12 | +0.37 |
| move.accel_gt10_pct | 49.76 | 51.96 | +2.19 |
| move.accel_mean_mps2 | 10.74 | 11.06 | +0.32 |
| move.class_time_pct.0 | 12.27 | 12.36 | +0.09 |
| move.class_time_pct.1 | 7.49 | 7.64 | +0.15 |
| move.class_time_pct.2 | 65.34 | 66.12 | +0.79 |
| move.class_time_pct.3 | 14.90 | 13.88 | -1.02 |
| move.dspeed_max_mps_per_tick | 3.75 | 4.18 | +0.43 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.44 | +0.07 |
| move.heading_change_pct.0_10 | 99.47 | 99.40 | -0.07 |
| move.heading_change_pct.10_45 | 0.51 | 0.58 | +0.07 |
| move.heading_change_pct.45_90 | 0.02 | 0.02 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 15.91 | 18.07 | +2.16 |
| move.lateral_accel_mean_mps2 | 8.07 | 8.43 | +0.36 |
| move.reversals_per_player_min | 0.01 | 0.01 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 99.73 | 114.2 | +14.46 |
| move.side_flips_by_class.0_share_pct | 35.67 | 36.82 | +1.15 |
| move.side_flips_by_class.1_per_player_min | 44.98 | 48.34 | +3.36 |
| move.side_flips_by_class.1_share_pct | 9.84 | 9.69 | -0.15 |
| move.side_flips_by_class.2_per_player_min | 23.64 | 25.92 | +2.28 |
| move.side_flips_by_class.2_share_pct | 45.07 | 44.73 | -0.34 |
| move.side_flips_by_class.3_per_player_min | 21.69 | 24.21 | +2.52 |
| move.side_flips_by_class.3_share_pct | 9.43 | 8.76 | -0.67 |
| move.side_flips_cause.desired_per_player_min | 13.50 | 15.67 | +2.17 |
| move.side_flips_cause.filter_per_player_min | 16.88 | 18.70 | +1.82 |
| move.side_flips_cause.limiter_per_player_min | 2.30 | 2.02 | -0.28 |
| move.side_flips_cause.sampler_per_player_min | 1.60 | 1.93 | +0.34 |
| move.side_flips_per_player_min | 34.28 | 38.32 | +4.05 |
| move.side_flips_schmitt_per_player_min | 39.20 | 40.22 | +1.01 |
| move.side_flips_speed_ge3_per_player_min | 44.68 | 50.07 | +5.39 |
| move.side_flips_speed_lt3_per_player_min | 10.97 | 12.24 | +1.27 |
| move.speed_oscillation_pct | 4.26 | 4.57 | +0.31 |
| move.turn_rate_mean_deg_per_s | 98.35 | 103.6 | +5.30 |
| pass.attempts_per_10min | 140.7 | 167.3 | +26.67 |
| pass.clearances_per_10min | 5.50 | 4.83 | -0.67 |
| pass.completion.ground_pct | 95.90 | 93.09 | -2.81 |
| pass.completion.lofted_pct | 41.07 | 36.43 | -4.64 |
| pass.completion.switch_pct | 65.79 | 64.11 | -1.69 |
| pass.completion.through_pct | 93.68 | 88.24 | -5.44 |
| pass.completion_pct | 87.13 | 84.40 | -2.73 |
| pass.forward_share_pct | 65.17 | 57.52 | -7.65 |
| pass.ground_share_pct | 39.76 | 48.78 | +9.01 |
| pass.intercepted_pct | 8.97 | 12.89 | +3.92 |
| pass.lofted_share_pct | 13.66 | 11.97 | -1.69 |
| pass.mean_length_m | 13.39 | 12.37 | -1.02 |
| pass.restart_passes_per_10min | 13.17 | 14.67 | +1.50 |
| pass.switch_share_pct | 5.81 | 3.96 | -1.85 |
| pass.through_share_pct | 46.57 | 39.25 | -7.32 |
| press.closing_down_mean_s | 0.48 | 0.34 | -0.13 |
| press.closing_down_median_s | 0.24 | 0.13 | -0.11 |
| press.closing_down_unpressed_pct | 55.15 | 54.74 | -0.41 |
| press.pressure_share_pct | 23.53 | 23.02 | -0.51 |
| press.receptions_per_10min | 158.5 | 187.3 | +28.83 |
| punish.goal_pct_of_high_turnovers | 4.46 | 8.33 | +3.87 |
| punish.goals_within_10s_per_10min | 0.33 | 0.50 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 7.67 | +3.17 |
| punish.shot_pct_of_high_turnovers | 63.43 | 42.14 | -21.29 |
| punish.shots_within_10s_per_10min | 3.50 | 3.17 | -0.33 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0 | 0 | +0.00 |
| ref.fouls.challenge_per_10min | 0 | 0 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 7.98 | 7.25 | -0.72 |
| shape.attacking.anchor_dist_m.forward | 15.33 | 14.15 | -1.18 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 | 1.19 | -0.07 |
| shape.attacking.anchor_dist_m.midfielder | 17.26 | 16.57 | -0.69 |
| shape.attacking.anchor_dist_shape_m.defender | 7.18 | 7.16 | -0.02 |
| shape.attacking.anchor_dist_shape_m.forward | 10.46 | 10.22 | -0.24 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.30 | 11.13 | -1.17 |
| shape.attacking.bbox_area_m2 | 353.0 | 356.0 | +3.08 |
| shape.attacking.bbox_depth_m | 19.53 | 21.35 | +1.82 |
| shape.attacking.bbox_width_m | 17.08 | 16.27 | -0.81 |
| shape.attacking.length_m | 19.53 | 21.35 | +1.82 |
| shape.attacking.nearest_mate_mean_m | 10.57 | 10.79 | +0.22 |
| shape.attacking.nearest_mate_p10_m | 3.93 | 3.77 | -0.16 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.59 | 9.99 | +0.40 |
| shape.attacking.width_m | 17.08 | 16.27 | -0.81 |
| shape.defending.anchor_dist_m.defender | 7.76 | 7.36 | -0.40 |
| shape.defending.anchor_dist_m.forward | 15.03 | 16.45 | +1.42 |
| shape.defending.anchor_dist_m.goalkeeper | 1.38 | 1.42 | +0.04 |
| shape.defending.anchor_dist_m.midfielder | 16.04 | 15.61 | -0.43 |
| shape.defending.anchor_dist_shape_m.defender | 8.63 | 8.60 | -0.03 |
| shape.defending.anchor_dist_shape_m.forward | 9.92 | 10.38 | +0.46 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.56 | 10.54 | -1.01 |
| shape.defending.bbox_area_m2 | 338.7 | 291.6 | -47.12 |
| shape.defending.bbox_depth_m | 19.88 | 17.75 | -2.13 |
| shape.defending.bbox_width_m | 16.65 | 16.10 | -0.56 |
| shape.defending.length_m | 19.88 | 17.75 | -2.13 |
| shape.defending.line_x_std_m | 6.19 | 5.67 | -0.52 |
| shape.defending.line_x_variance_m2 | 61.39 | 53.46 | -7.93 |
| shape.defending.nearest_mate_mean_m | 10.63 | 9.82 | -0.81 |
| shape.defending.nearest_mate_p10_m | 4.22 | 3.55 | -0.67 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.86 | 64.91 | -1.94 |
| shape.defending.stretch_m | 9.65 | 8.96 | -0.70 |
| shape.defending.swarm2_pct | 0.28 | 0.49 | +0.21 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.65 | 16.10 | -0.56 |
| shot.count | 27.17 | 16 | -11.17 |
| shot.goals_per_shot | 0.05 | 0.06 | +0.01 |
| shot.mean_distance_m | 12.95 | 11.27 | -1.67 |
| shot.outside_box_pct | 55.93 | 43.36 | -12.57 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 27.17 | 16 | -11.17 |
| shot.sot_pct | 79.01 | 46.43 | -32.57 |
| shot.xg | 3.86 | 2.91 | -0.96 |
| shot.xg_per_10min | 3.86 | 2.91 | -0.96 |
| shot.xg_per_shot | 0.14 | 0.18 | +0.04 |
| support.carrier_pct_of_open_play | 19.74 | 21.08 | +1.34 |
| support.cluster_pct | 5.14 | 6.19 | +1.05 |
| support.depth_m | 20.89 | 21.94 | +1.05 |
| support.forward_options_mean | 0.27 | 0.24 | -0.03 |
| support.nearest_option_dist_m | 12.32 | 12.52 | +0.19 |
| support.open_options_mean | 1.39 | 1.29 | -0.10 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 67.97 | 66.50 | -1.46 |
| support.passes_completed_tracked | 111.3 | 135.2 | +23.83 |
| support.release_pass_completed_pct | 81.00 | 70.59 | -10.41 |
| support.releases_per_10min | 12.67 | 20.17 | +7.50 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 2.83 | 4.33 | +1.50 |
| support.ticks_with_le1_option_pct | 50.49 | 55.85 | +5.36 |
| support.width_m | 16.78 | 15.55 | -1.24 |
| trans.count_per_10min | 25.50 | 28.67 | +3.17 |
| trans.counterpress_pct | 33.64 | 45.12 | +11.48 |
| trans.forward_recovery_speed_mps_0_5s | 6.64 | 6.38 | -0.26 |
| trans.forward_sprint_share_0_5s | 65.53 | 60.82 | -4.71 |
| trans.forward_sprint_share_0_5s_7mps | 51.96 | 45.81 | -6.15 |
| trans.forwards_staying_high_mean | 0.66 | 0.72 | +0.06 |
| trans.in_shape_at_turnover_pct | 82.41 | 55.75 | -26.66 |
| trans.mid_recovery_speed_mps_0_5s | 6.35 | 6.31 | -0.04 |
| trans.mid_sprint_share_0_5s | 61.02 | 60.47 | -0.55 |
| trans.mid_sprint_share_0_5s_7mps | 49.94 | 47.24 | -2.70 |
| trans.outfield_stamina_end_permille | 872.7 | 804.5 | -68.17 |
| trans.pct_outfield_behind_ball_at_3s | 67.17 | 63.44 | -3.73 |
| trans.pct_outfield_behind_ball_at_6s | 72.19 | 65.59 | -6.60 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.80 | 17.38 | +3.59 |
| trans.time_to_shape_s | 0.42 | 0.86 | +0.44 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.34 | 24.86 | +5.52 |
| trans.time_to_shape_static_s | 0.22 | 0.76 | +0.54 |

Final hashes identical to baseline: false

## 11v11 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 16 | 15.17 | -0.83 |
| aerial.headers_clear | 0.33 | 0.67 | +0.33 |
| aerial.headers_pass | 13.67 | 13 | -0.67 |
| aerial.headers_shot | 2 | 1.50 | -0.50 |
| aerial.jumps_gk | 6.33 | 1.83 | -4.50 |
| aerial.jumps_outfield | 31.50 | 33.33 | +1.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.17 | 1.67 | -0.50 |
| collision.any.stuck_mean_ticks | 28.50 | 22.09 | -6.41 |
| collision.any.stuck_pairs | 8.67 | 7 | -1.67 |
| collision.any.ticks_gt1cm_per_min | 7.36 | 4.93 | -2.43 |
| collision.any.ticks_per_min | 28.96 | 19.77 | -9.19 |
| collision.correction_vel_corrected_p50_mps | 0.87 | 0.54 | -0.34 |
| collision.correction_vel_corrected_p99_mps | 8.10 | 13.06 | +4.96 |
| collision.correction_vel_corrected_pct | 0.04 | 0.04 | +0.00 |
| collision.correction_vel_max_mps | 10.72 | 13.75 | +3.03 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | -0.00 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.17 | 1.67 | -0.50 |
| collision.opponent.stuck_mean_ticks | 28.50 | 22.09 | -6.41 |
| collision.opponent.stuck_pairs | 8.67 | 7 | -1.67 |
| collision.opponent.ticks_gt1cm_per_min | 7.36 | 4.93 | -2.43 |
| collision.opponent.ticks_per_min | 28.96 | 19.77 | -9.19 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 9.34 | 12.23 | +2.88 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 913.1 | 759.3 | -153.75 |
| collisions.depth.max_cm | 1.76 | 1.72 | -0.05 |
| collisions.depth.mean_cm | 0.72 | 0.68 | -0.03 |
| collisions.depth.onset_closing_speed_mean_mps | 1.60 | 1.86 | +0.25 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.60 | 1.86 | +0.25 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 12.50 | 12.83 | +0.34 |
| contact.controlled_player_episodes_per_10min | 57.82 | 61.17 | +3.35 |
| contact.episodes_per_10min | 107.6 | 115.7 | +8.03 |
| contact.initiated_per_10min | 53.82 | 57.83 | +4.01 |
| contact.off_ball_episodes_per_10min | 82.65 | 90 | +7.35 |
| coord.cruise_over72_pct | 43.23 | 42.53 | -0.70 |
| coord.dual_chaser_pct_of_loose | 13.27 | 14.80 | +1.53 |
| coord.dual_chaser_ticks_per_min | 313.7 | 349.4 | +35.74 |
| coord.engagers3_pct_of_carrier_ticks | 0.06 | 0.01 | -0.05 |
| coord.engagers3_ticks_per_min | 0.37 | 0.07 | -0.30 |
| coord.mark_steal_per_defender_min | 0.15 | 0.21 | +0.06 |
| coord.max_simultaneous_chasers | 3.67 | 4.17 | +0.50 |
| def.interception_events_per_10min | 15.83 | 20.67 | +4.84 |
| def.interceptions_per_10min | 22.33 | 26 | +3.67 |
| def.tackle_attempts_per_10min | 4.50 | 14.33 | +9.83 |
| def.tackle_success_pct | 54.31 | 64.41 | +10.10 |
| def.tackles_won_per_10min | 2.50 | 9.17 | +6.67 |
| gk.catch_share_pct | 71.19 | 50 | -21.19 |
| gk.catches | 4.67 | 1.17 | -3.50 |
| gk.claims_non_save | 0.50 | 0.67 | +0.17 |
| gk.dive.count | 6.67 | 2.83 | -3.83 |
| gk.dive.down_max_ticks | 50.17 | 45.67 | -4.50 |
| gk.dive.down_mean_ticks | 33.84 | 28.08 | -5.75 |
| gk.dive.duration_max_ticks | 75.50 | 64.50 | -11.00 |
| gk.dive.duration_mean_ticks | 46.66 | 40.08 | -6.58 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.50 | 0.50 | +0.00 |
| gk.dive.in_goal_scored_pct | 10.42 | 22.22 | +11.81 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 76.14 | 35.67 | -40.48 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 77.64 | 41 | -36.64 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 10.83 | 0.83 | -10.00 |
| gk.dive.live_ball_down_ticks | 88.50 | 41.83 | -46.67 |
| gk.dive.live_ball_down_ticks_per_10min | 88.47 | 41.83 | -46.64 |
| gk.dive.per_10min | 6.66 | 2.83 | -3.83 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 92.19 | 79.81 | -12.39 |
| gk.excursion_mean_s | 0.95 | 0.95 | -0.00 |
| gk.excursions_gt1s_per_10min | 2.00 | 1.17 | -0.83 |
| gk.gathers | 5 | 1.83 | -3.17 |
| gk.goals_conceded | 0.50 | 0.67 | +0.17 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.83 | 1.33 | -0.50 |
| gk.hands.hold_mean_s | 1.38 | 1.18 | -0.20 |
| gk.hands.holds | 5 | 1.67 | -3.33 |
| gk.line_dist_at_conceded_shot_mean_m | 1.87 | 1.92 | +0.05 |
| gk.line_dist_max_m | 7.29 | 8.03 | +0.74 |
| gk.line_dist_mean_m | 4.50 | 4.51 | +0.01 |
| gk.parries | 2.17 | 0.83 | -1.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.78 | 0.69 | -0.08 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.17 | 4.50 | +1.33 |
| gk.rush_per_10min | 3.17 | 4.50 | +1.33 |
| gk.saves | 6.83 | 2.33 | -4.50 |
| gk.tips_over | 0 | 0.33 | +0.33 |
| match.fouls | 0.17 | 0 | -0.17 |
| match.goals | 0.50 | 0.67 | +0.17 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 83.55 | 82.22 | -1.33 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 11.33 | 5.50 | -5.83 |
| match.shots_on_target | 7.33 | 2.33 | -5.00 |
| move.accel_from_pos_mean_mps2 | 9.59 | 9.64 | +0.04 |
| move.accel_gt10_pct | 46.14 | 46.36 | +0.23 |
| move.accel_mean_mps2 | 9.59 | 9.61 | +0.02 |
| move.class_time_pct.0 | 5.98 | 6.14 | +0.16 |
| move.class_time_pct.1 | 2.94 | 2.92 | -0.02 |
| move.class_time_pct.2 | 72.05 | 71.28 | -0.77 |
| move.class_time_pct.3 | 19.03 | 19.66 | +0.63 |
| move.dspeed_max_mps_per_tick | 4.02 | 4.12 | +0.10 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.10 | 3.12 | +0.03 |
| move.heading_change_pct.0_10 | 99.74 | 99.72 | -0.02 |
| move.heading_change_pct.10_45 | 0.25 | 0.27 | +0.02 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 9.17 | 10.07 | +0.90 |
| move.lateral_accel_mean_mps2 | 7.09 | 7.11 | +0.03 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 97.17 | 101.9 | +4.75 |
| move.side_flips_by_class.0_share_pct | 26.78 | 27.16 | +0.38 |
| move.side_flips_by_class.1_per_player_min | 44.78 | 49.78 | +5.00 |
| move.side_flips_by_class.1_share_pct | 6.08 | 6.32 | +0.24 |
| move.side_flips_by_class.2_per_player_min | 15.62 | 16.26 | +0.64 |
| move.side_flips_by_class.2_share_pct | 51.89 | 50.36 | -1.53 |
| move.side_flips_by_class.3_per_player_min | 17.38 | 18.93 | +1.55 |
| move.side_flips_by_class.3_share_pct | 15.25 | 16.16 | +0.91 |
| move.side_flips_cause.desired_per_player_min | 6.44 | 7.25 | +0.81 |
| move.side_flips_cause.filter_per_player_min | 13.29 | 13.75 | +0.45 |
| move.side_flips_cause.limiter_per_player_min | 1.10 | 1.07 | -0.03 |
| move.side_flips_cause.sampler_per_player_min | 0.87 | 0.95 | +0.08 |
| move.side_flips_per_player_min | 21.69 | 23.01 | +1.32 |
| move.side_flips_schmitt_per_player_min | 34.38 | 34.62 | +0.24 |
| move.side_flips_speed_ge3_per_player_min | 24.59 | 26.08 | +1.49 |
| move.side_flips_speed_lt3_per_player_min | 10.47 | 11.58 | +1.10 |
| move.speed_oscillation_pct | 3.09 | 3.24 | +0.15 |
| move.turn_rate_mean_deg_per_s | 81.61 | 82.85 | +1.24 |
| pass.attempts_per_10min | 132.5 | 146.8 | +14.36 |
| pass.clearances_per_10min | 7.50 | 5.33 | -2.16 |
| pass.completion.ground_pct | 95.05 | 91.46 | -3.59 |
| pass.completion.lofted_pct | 39.37 | 38.11 | -1.27 |
| pass.completion.switch_pct | 62.50 | 58.33 | -4.17 |
| pass.completion.through_pct | 90.87 | 91.34 | +0.47 |
| pass.completion_pct | 78.82 | 78.49 | -0.33 |
| pass.forward_share_pct | 65.31 | 61.04 | -4.27 |
| pass.ground_share_pct | 35.49 | 39.53 | +4.05 |
| pass.intercepted_pct | 16.89 | 17.85 | +0.96 |
| pass.lofted_share_pct | 26.49 | 24.07 | -2.42 |
| pass.mean_length_m | 16.95 | 16.25 | -0.71 |
| pass.restart_passes_per_10min | 8.66 | 7.50 | -1.16 |
| pass.switch_share_pct | 1.17 | 1.14 | -0.03 |
| pass.through_share_pct | 38.03 | 36.40 | -1.63 |
| press.closing_down_mean_s | 0.38 | 0.33 | -0.05 |
| press.closing_down_median_s | 0.08 | 0.02 | -0.06 |
| press.closing_down_unpressed_pct | 60.79 | 61.42 | +0.63 |
| press.pressure_share_pct | 20.33 | 21.79 | +1.46 |
| press.receptions_per_10min | 145.5 | 160.8 | +15.37 |
| punish.goal_pct_of_high_turnovers | 0 | 3.77 | +3.77 |
| punish.goals_within_10s_per_10min | 0 | 0.33 | +0.33 |
| punish.high_turnovers_won_per_10min | 5.33 | 7.33 | +2.00 |
| punish.shot_pct_of_high_turnovers | 41.06 | 34.15 | -6.91 |
| punish.shots_within_10s_per_10min | 2.67 | 2.33 | -0.33 |
| ref.advantages_played | 0.17 | 0 | -0.17 |
| ref.fouls | 0.17 | 0 | -0.17 |
| ref.fouls.challenge_per_10min | 0.17 | 0 | -0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0 | -0.17 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 20.34 | 20.57 | +0.23 |
| shape.attacking.anchor_dist_m.forward | 25.38 | 24.66 | -0.72 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 18.60 | 16.82 | -1.78 |
| shape.attacking.anchor_dist_shape_m.defender | 16.43 | 15.72 | -0.71 |
| shape.attacking.anchor_dist_shape_m.forward | 20.31 | 19.20 | -1.11 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.31 | 9.98 | -2.33 |
| shape.attacking.bbox_area_m2 | 1927.7 | 1898.3 | -29.39 |
| shape.attacking.bbox_depth_m | 41.79 | 41.17 | -0.63 |
| shape.attacking.bbox_width_m | 45.08 | 44.94 | -0.14 |
| shape.attacking.length_m | 41.79 | 41.17 | -0.63 |
| shape.attacking.nearest_mate_mean_m | 11.88 | 11.77 | -0.11 |
| shape.attacking.nearest_mate_p10_m | 5.61 | 5.37 | -0.24 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.30 | 19.27 | -0.02 |
| shape.attacking.width_m | 45.08 | 44.94 | -0.14 |
| shape.defending.anchor_dist_m.defender | 20.09 | 18.86 | -1.23 |
| shape.defending.anchor_dist_m.forward | 27.09 | 28.04 | +0.95 |
| shape.defending.anchor_dist_m.goalkeeper | 2.53 | 2.50 | -0.03 |
| shape.defending.anchor_dist_m.midfielder | 18.46 | 17.97 | -0.49 |
| shape.defending.anchor_dist_shape_m.defender | 17.36 | 16.80 | -0.56 |
| shape.defending.anchor_dist_shape_m.forward | 21.18 | 20.33 | -0.85 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.96 | 10.26 | -1.70 |
| shape.defending.bbox_area_m2 | 1480.7 | 1443.2 | -37.48 |
| shape.defending.bbox_depth_m | 37.59 | 36.61 | -0.98 |
| shape.defending.bbox_width_m | 37.80 | 37.62 | -0.18 |
| shape.defending.length_m | 37.59 | 36.61 | -0.98 |
| shape.defending.line_x_std_m | 5.78 | 5.55 | -0.23 |
| shape.defending.line_x_variance_m2 | 59.63 | 57.20 | -2.43 |
| shape.defending.nearest_mate_mean_m | 10.27 | 10.12 | -0.15 |
| shape.defending.nearest_mate_p10_m | 5.15 | 4.97 | -0.18 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 72.91 | 70.10 | -2.81 |
| shape.defending.stretch_m | 16.66 | 16.42 | -0.24 |
| shape.defending.swarm2_pct | 0.17 | 0.26 | +0.08 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.80 | 37.62 | -0.18 |
| shot.count | 11.33 | 5.50 | -5.83 |
| shot.goals_per_shot | 0.06 | 0.11 | +0.05 |
| shot.mean_distance_m | 18.25 | 12.26 | -5.99 |
| shot.outside_box_pct | 58.24 | 5.56 | -52.69 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 11.33 | 5.50 | -5.83 |
| shot.sot_pct | 64.89 | 46.25 | -18.64 |
| shot.xg | 0.92 | 0.91 | -0.01 |
| shot.xg_per_10min | 0.92 | 0.91 | -0.01 |
| shot.xg_per_shot | 0.08 | 0.16 | +0.08 |
| support.carrier_pct_of_open_play | 15.99 | 16.89 | +0.90 |
| support.cluster_pct | 7.43 | 6.03 | -1.39 |
| support.depth_m | 40.47 | 40.01 | -0.47 |
| support.forward_options_mean | 0.67 | 0.55 | -0.13 |
| support.nearest_option_dist_m | 12.66 | 13.21 | +0.55 |
| support.open_options_mean | 3.47 | 3.37 | -0.09 |
| support.open_options_p10 | 0.17 | 0 | -0.17 |
| support.pass_target_open_pct | 71.48 | 71.01 | -0.47 |
| support.passes_completed_tracked | 102.8 | 115.3 | +12.50 |
| support.release_pass_completed_pct | 59.72 | 54.64 | -5.08 |
| support.releases_per_10min | 3.83 | 4.33 | +0.50 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.17 | 1.67 | -0.50 |
| support.ticks_with_le1_option_pct | 19.92 | 21.49 | +1.56 |
| support.width_m | 44.26 | 44.53 | +0.27 |
| trans.count_per_10min | 20.66 | 20.83 | +0.17 |
| trans.counterpress_pct | 40.41 | 47.70 | +7.29 |
| trans.forward_recovery_speed_mps_0_5s | 7.24 | 7.05 | -0.19 |
| trans.forward_sprint_share_0_5s | 72.03 | 68.70 | -3.33 |
| trans.forward_sprint_share_0_5s_7mps | 61.56 | 57.33 | -4.23 |
| trans.forwards_staying_high_mean | 1.29 | 1.49 | +0.19 |
| trans.in_shape_at_turnover_pct | 63.65 | 62.13 | -1.52 |
| trans.mid_recovery_speed_mps_0_5s | 6.58 | 6.60 | +0.02 |
| trans.mid_sprint_share_0_5s | 61.83 | 62.62 | +0.80 |
| trans.mid_sprint_share_0_5s_7mps | 50.11 | 50.48 | +0.37 |
| trans.outfield_stamina_end_permille | 894.2 | 902.4 | +8.23 |
| trans.pct_outfield_behind_ball_at_3s | 75.93 | 67.54 | -8.39 |
| trans.pct_outfield_behind_ball_at_6s | 82.11 | 72.99 | -9.12 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 10.32 | 4.44 | -5.88 |
| trans.time_to_shape_s | 0.97 | 1.23 | +0.26 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 21.51 | 20.04 | -1.47 |
| trans.time_to_shape_static_s | 0.65 | 1.08 | +0.43 |

Final hashes identical to baseline: false

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.33 | 9.17 | -0.17 |
| aerial.headers_clear | 2.33 | 1.67 | -0.67 |
| aerial.headers_pass | 6 | 6.17 | +0.17 |
| aerial.headers_shot | 1 | 1.33 | +0.33 |
| aerial.jumps_gk | 18.83 | 9.67 | -9.17 |
| aerial.jumps_outfield | 25.50 | 24.33 | -1.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.11 | 0.12 | +0.01 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 1.07 | 1.10 | +0.03 |
| collision.any.stuck_mean_ticks | 39.67 | 28.33 | -11.33 |
| collision.any.stuck_pairs | 1.33 | 3.33 | +2.00 |
| collision.any.ticks_gt1cm_per_min | 1.20 | 3.06 | +1.86 |
| collision.any.ticks_per_min | 7.07 | 11.38 | +4.32 |
| collision.correction_vel_corrected_p50_mps | 0.72 | 0.58 | -0.14 |
| collision.correction_vel_corrected_p99_mps | 12.30 | 12.38 | +0.08 |
| collision.correction_vel_corrected_pct | 0.21 | 0.22 | +0.01 |
| collision.correction_vel_max_mps | 13.64 | 13.43 | -0.21 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.17 | 0.17 | +0.01 |
| collision.opponent.depth_max_m | 0.11 | 0.12 | +0.01 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 0.97 | 1.00 | +0.03 |
| collision.opponent.stuck_mean_ticks | 39.67 | 28.33 | -11.33 |
| collision.opponent.stuck_pairs | 1.33 | 3.33 | +2.00 |
| collision.opponent.ticks_gt1cm_per_min | 1.20 | 3.06 | +1.86 |
| collision.opponent.ticks_per_min | 6.93 | 11.32 | +4.38 |
| collision.teammate.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0.05 | 0.05 | -0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.02 | +0.02 |
| collision.teammate.ticks_per_min | 0.07 | 0.07 | -0.00 |
| collisions.depth.carrier_episode_mean_ticks | 5 | 3 | -2.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.jostle_pair_ticks_per_10min | 278.0 | 316.6 | +38.60 |
| collisions.depth.max_cm | 11.41 | 12.22 | +0.81 |
| collisions.depth.mean_cm | 1.02 | 0.82 | -0.21 |
| collisions.depth.onset_closing_speed_deep_mean_mps | 0.30 | 1.02 | +0.72 |
| collisions.depth.onset_closing_speed_mean_mps | 4.40 | 2.99 | -1.41 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 4.94 | 3.12 | -1.82 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 1 | 0.67 | -0.33 |
| collisions.depth.running_ticks_gt5cm_per_10min | 2.00 | 1 | -1.00 |
| collisions.depth.ticks_gt10cm_per_10min | 1 | 0.67 | -0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 2.00 | 1 | -1.00 |
| contact.carrier_episodes_per_10min | 86.50 | 96.91 | +10.42 |
| contact.controlled_player_episodes_per_10min | 202.8 | 238.4 | +35.63 |
| contact.episodes_per_10min | 267.7 | 299.4 | +31.71 |
| contact.initiated_per_10min | 133.8 | 149.7 | +15.86 |
| contact.off_ball_episodes_per_10min | 94.66 | 105.5 | +10.88 |
| coord.cruise_over72_pct | 40.36 | 39.43 | -0.93 |
| coord.dual_chaser_pct_of_loose | 16.48 | 17.99 | +1.51 |
| coord.dual_chaser_ticks_per_min | 352.3 | 377.6 | +25.29 |
| coord.engagers3_pct_of_carrier_ticks | 0.17 | 0 | -0.17 |
| coord.engagers3_ticks_per_min | 1.25 | 0 | -1.25 |
| coord.mark_steal_per_defender_min | 0.09 | 0.09 | -0.00 |
| coord.max_simultaneous_chasers | 4.50 | 4.33 | -0.17 |
| def.interception_events_per_10min | 21.00 | 23.97 | +2.97 |
| def.interceptions_per_10min | 22.17 | 28.13 | +5.96 |
| def.tackle_attempts_per_10min | 30.33 | 38.29 | +7.96 |
| def.tackle_success_pct | 58.37 | 72.32 | +13.94 |
| def.tackles_won_per_10min | 16.00 | 25.80 | +9.80 |
| gk.catch_share_pct | 65.38 | 56.77 | -8.61 |
| gk.catches | 12.67 | 7.50 | -5.17 |
| gk.claims_non_save | 8.33 | 9.33 | +1.00 |
| gk.dive.count | 19.33 | 11.33 | -8.00 |
| gk.dive.down_max_ticks | 43.50 | 41.17 | -2.33 |
| gk.dive.down_mean_ticks | 25.47 | 23.90 | -1.58 |
| gk.dive.duration_max_ticks | 63 | 61.50 | -1.50 |
| gk.dive.duration_mean_ticks | 35.39 | 33.33 | -2.06 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 3.65 | 19.29 | +15.65 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 218.5 | 113.8 | -104.70 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 228.2 | 121.6 | -106.55 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 1.00 | +1.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 1.67 | 1.17 | -0.50 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 35.50 | 16.78 | -18.72 |
| gk.dive.live_ball_down_ticks | 265.3 | 140.8 | -124.50 |
| gk.dive.live_ball_down_ticks_per_10min | 265.3 | 140.5 | -124.78 |
| gk.dive.per_10min | 19.33 | 11.32 | -8.02 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 68.70 | 67.27 | -1.43 |
| gk.excursion_mean_s | 0.83 | 0.88 | +0.04 |
| gk.excursions_gt1s_per_10min | 2.17 | 1.00 | -1.17 |
| gk.gathers | 21 | 16.83 | -4.17 |
| gk.goals_conceded | 3.17 | 4.33 | +1.17 |
| gk.goals_conceded_gk_gt3m_off_line | 1.83 | 1.83 | -0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0.17 | +0.17 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.95 | 1.78 | -0.17 |
| gk.hands.hold_mean_s | 1.19 | 0.94 | -0.25 |
| gk.hands.holds | 14.67 | 9.67 | -5.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.83 | 2.31 | -0.53 |
| gk.line_dist_max_m | 8.59 | 8.80 | +0.20 |
| gk.line_dist_mean_m | 3.02 | 3.04 | +0.02 |
| gk.parries | 7.50 | 4.33 | -3.17 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.66 | 0.65 | -0.01 |
| gk.pct_outside_box | 0.01 | 0 | -0.01 |
| gk.rebound_goals_conceded | 0.50 | 0 | -0.50 |
| gk.rush_count | 3.50 | 4.33 | +0.83 |
| gk.rush_per_10min | 3.50 | 4.33 | +0.83 |
| gk.saves | 20.17 | 11.83 | -8.33 |
| gk.tips_over | 0 | 0 | +0.00 |
| human.contact.forward_kept_mean | 0.98 | 0.97 | -0.00 |
| human.contact.heading_dev_mean_deg | 2.97 | 2.87 | -0.09 |
| human.contact.heading_dev_p95_deg | 18.43 | 18.43 | +0.00 |
| human.contact.reversal_ticks | 0 | 0 | +0.00 |
| human.contact.ticks_per_10min | 1311.9 | 1476.0 | +164.04 |
| human.contact_stumbles_per_10min | 0 | 0 | +0.00 |
| human.stumble_mean_ticks | 0 | 0 | +0.00 |
| human.stumbles_per_10min | 0 | 0 | +0.00 |
| match.fouls | 0.67 | 1.17 | +0.50 |
| match.goals | 3.17 | 4.33 | +1.17 |
| match.offsides | 0.83 | 0.83 | -0.00 |
| match.passes_completed_pct | 78.48 | 78.24 | -0.24 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 25.17 | 15 | -10.17 |
| match.shots_on_target | 19.33 | 10.17 | -9.17 |
| move.accel_from_pos_mean_mps2 | 11.91 | 12.22 | +0.31 |
| move.accel_gt10_pct | 52.46 | 54.00 | +1.53 |
| move.accel_mean_mps2 | 11.80 | 12.06 | +0.26 |
| move.class_time_pct.0 | 14.12 | 13.94 | -0.18 |
| move.class_time_pct.1 | 8.34 | 8.33 | -0.01 |
| move.class_time_pct.2 | 64.78 | 64.72 | -0.06 |
| move.class_time_pct.3 | 12.77 | 13.02 | +0.25 |
| move.dspeed_max_mps_per_tick | 4.90 | 5.55 | +0.66 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.59 | 3.63 | +0.04 |
| move.heading_change_pct.0_10 | 99.17 | 99.12 | -0.05 |
| move.heading_change_pct.10_45 | 0.81 | 0.86 | +0.05 |
| move.heading_change_pct.45_90 | 0.02 | 0.02 | -0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 23.77 | 24.89 | +1.12 |
| move.lateral_accel_mean_mps2 | 8.49 | 8.79 | +0.30 |
| move.reversals_per_player_min | 0.02 | 0.03 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 205.0 | 202.8 | -2.23 |
| move.side_flips_by_class.0_share_pct | 50.18 | 49.22 | -0.96 |
| move.side_flips_by_class.1_per_player_min | 89.22 | 90.18 | +0.97 |
| move.side_flips_by_class.1_share_pct | 12.49 | 12.19 | -0.31 |
| move.side_flips_by_class.2_per_player_min | 22.02 | 23.75 | +1.73 |
| move.side_flips_by_class.2_share_pct | 29.84 | 30.94 | +1.09 |
| move.side_flips_by_class.3_per_player_min | 29.24 | 30.28 | +1.04 |
| move.side_flips_by_class.3_share_pct | 7.49 | 7.66 | +0.17 |
| move.side_flips_cause.desired_per_player_min | 37.27 | 36.35 | -0.92 |
| move.side_flips_cause.filter_per_player_min | 14.55 | 15.72 | +1.16 |
| move.side_flips_cause.limiter_per_player_min | 2.75 | 2.72 | -0.03 |
| move.side_flips_cause.sampler_per_player_min | 1.87 | 2.10 | +0.23 |
| move.side_flips_per_player_min | 56.45 | 56.88 | +0.44 |
| move.side_flips_schmitt_per_player_min | 39.36 | 40.31 | +0.95 |
| move.side_flips_speed_ge3_per_player_min | 74.55 | 74.56 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 14.33 | 16.07 | +1.74 |
| move.speed_oscillation_pct | 4.51 | 4.71 | +0.19 |
| move.turn_rate_mean_deg_per_s | 102.4 | 106.0 | +3.59 |
| pass.attempts_per_10min | 149.8 | 174.1 | +24.27 |
| pass.clearances_per_10min | 11.67 | 8.82 | -2.85 |
| pass.completion.ground_pct | 83.15 | 82.86 | -0.29 |
| pass.completion.lofted_pct | 38.50 | 36.61 | -1.89 |
| pass.completion.switch_pct | 52.19 | 55.56 | +3.37 |
| pass.completion.through_pct | 87.43 | 84.63 | -2.80 |
| pass.completion_pct | 76.55 | 75.93 | -0.62 |
| pass.forward_share_pct | 58.84 | 56.01 | -2.83 |
| pass.ground_share_pct | 54.58 | 55.99 | +1.41 |
| pass.intercepted_pct | 15.30 | 16.65 | +1.35 |
| pass.lofted_share_pct | 17.70 | 15.87 | -1.83 |
| pass.mean_length_m | 13.28 | 12.24 | -1.04 |
| pass.restart_passes_per_10min | 22.83 | 22.80 | -0.03 |
| pass.switch_share_pct | 3.17 | 1.93 | -1.25 |
| pass.through_share_pct | 27.72 | 28.14 | +0.41 |
| press.closing_down_mean_s | 0.20 | 0.15 | -0.05 |
| press.closing_down_median_s | 0.04 | 0.04 | -0.01 |
| press.closing_down_unpressed_pct | 43.22 | 41.94 | -1.29 |
| press.pressure_share_pct | 36.71 | 40.94 | +4.23 |
| press.receptions_per_10min | 178.2 | 202.9 | +24.73 |
| punish.goal_pct_of_high_turnovers | 13.70 | 11.66 | -2.04 |
| punish.goals_within_10s_per_10min | 2.50 | 3.00 | +0.50 |
| punish.high_turnovers_won_per_10min | 19.33 | 23.80 | +4.47 |
| punish.shot_pct_of_high_turnovers | 57.78 | 32.75 | -25.03 |
| punish.shots_within_10s_per_10min | 12.67 | 8.99 | -3.68 |
| ref.advantages_played | 0.50 | 0.33 | -0.17 |
| ref.fouls | 0.67 | 1.17 | +0.50 |
| ref.fouls.challenge_per_10min | 0.67 | 1.16 | +0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.67 | 1.16 | +0.50 |
| ref.fouls_per_yellow | 1 | 3 | +2.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 9.51 | 8.42 | -1.09 |
| shape.attacking.anchor_dist_m.forward | 14.38 | 14.39 | +0.02 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.37 | 1.34 | -0.04 |
| shape.attacking.anchor_dist_m.midfielder | 15.48 | 14.22 | -1.26 |
| shape.attacking.anchor_dist_shape_m.defender | 7.80 | 7.70 | -0.10 |
| shape.attacking.anchor_dist_shape_m.forward | 10.20 | 10.07 | -0.13 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.13 | 9.62 | -1.51 |
| shape.attacking.bbox_area_m2 | 379.2 | 365.9 | -13.22 |
| shape.attacking.bbox_depth_m | 19.71 | 20.24 | +0.54 |
| shape.attacking.bbox_width_m | 18.30 | 17.44 | -0.85 |
| shape.attacking.length_m | 19.71 | 20.24 | +0.54 |
| shape.attacking.nearest_mate_mean_m | 10.97 | 10.87 | -0.10 |
| shape.attacking.nearest_mate_p10_m | 3.83 | 3.68 | -0.14 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.01 | 9.95 | -0.06 |
| shape.attacking.width_m | 18.30 | 17.44 | -0.85 |
| shape.defending.anchor_dist_m.defender | 8.99 | 8.33 | -0.66 |
| shape.defending.anchor_dist_m.forward | 13.95 | 14.50 | +0.55 |
| shape.defending.anchor_dist_m.goalkeeper | 1.40 | 1.44 | +0.04 |
| shape.defending.anchor_dist_m.midfielder | 14.81 | 13.59 | -1.22 |
| shape.defending.anchor_dist_shape_m.defender | 8.71 | 8.70 | -0.01 |
| shape.defending.anchor_dist_shape_m.forward | 10.28 | 10.27 | -0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.80 | 9.26 | -1.53 |
| shape.defending.bbox_area_m2 | 353.8 | 325.0 | -28.83 |
| shape.defending.bbox_depth_m | 20.19 | 19.27 | -0.92 |
| shape.defending.bbox_width_m | 17.28 | 16.78 | -0.51 |
| shape.defending.length_m | 20.19 | 19.27 | -0.92 |
| shape.defending.line_x_std_m | 6.25 | 5.88 | -0.36 |
| shape.defending.line_x_variance_m2 | 61.41 | 56.83 | -4.58 |
| shape.defending.nearest_mate_mean_m | 10.81 | 10.42 | -0.39 |
| shape.defending.nearest_mate_p10_m | 4.07 | 4.01 | -0.06 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.02 | 67.11 | +0.09 |
| shape.defending.stretch_m | 9.89 | 9.51 | -0.39 |
| shape.defending.swarm2_pct | 0.87 | 1.16 | +0.30 |
| shape.defending.swarm3_pct | 0.01 | 0 | -0.01 |
| shape.defending.width_m | 17.28 | 16.78 | -0.51 |
| shot.count | 25.17 | 15 | -10.17 |
| shot.goals_per_shot | 0.15 | 0.31 | +0.16 |
| shot.mean_distance_m | 12.66 | 9.88 | -2.78 |
| shot.outside_box_pct | 63.49 | 31.79 | -31.70 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 25.17 | 14.98 | -10.18 |
| shot.sot_pct | 75.72 | 72.23 | -3.49 |
| shot.xg | 3.68 | 3.84 | +0.16 |
| shot.xg_per_10min | 3.68 | 3.84 | +0.15 |
| shot.xg_per_shot | 0.16 | 0.27 | +0.12 |
| support.carrier_pct_of_open_play | 16.62 | 18.49 | +1.87 |
| support.cluster_pct | 7.11 | 7.13 | +0.02 |
| support.depth_m | 20.33 | 20.92 | +0.58 |
| support.forward_options_mean | 0.31 | 0.30 | -0.01 |
| support.nearest_option_dist_m | 13.17 | 12.65 | -0.52 |
| support.open_options_mean | 1.14 | 1.08 | -0.06 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 63.93 | 64.24 | +0.31 |
| support.passes_completed_tracked | 102.5 | 123.2 | +20.67 |
| support.release_pass_completed_pct | 61.35 | 58.15 | -3.20 |
| support.releases_per_10min | 4.00 | 7.15 | +3.15 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 8.00 | 5.99 | -2.01 |
| support.ticks_with_le1_option_pct | 61.25 | 62.26 | +1.01 |
| support.width_m | 16.94 | 16.23 | -0.71 |
| trans.count_per_10min | 47.33 | 53.26 | +5.93 |
| trans.counterpress_pct | 55.86 | 62.60 | +6.74 |
| trans.forward_recovery_speed_mps_0_5s | 6.70 | 6.48 | -0.22 |
| trans.forward_sprint_share_0_5s | 65.31 | 61.83 | -3.48 |
| trans.forward_sprint_share_0_5s_7mps | 52.46 | 48.49 | -3.97 |
| trans.forwards_staying_high_mean | 0.73 | 0.70 | -0.03 |
| trans.in_shape_at_turnover_pct | 66.59 | 65.90 | -0.68 |
| trans.mid_recovery_speed_mps_0_5s | 6.44 | 6.34 | -0.10 |
| trans.mid_sprint_share_0_5s | 62.85 | 60.54 | -2.31 |
| trans.mid_sprint_share_0_5s_7mps | 50.21 | 47.67 | -2.54 |
| trans.outfield_stamina_end_permille | 833.3 | 811.0 | -22.38 |
| trans.pct_outfield_behind_ball_at_3s | 62.85 | 58.33 | -4.52 |
| trans.pct_outfield_behind_ball_at_6s | 57.48 | 58.87 | +1.38 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 26.34 | 28.46 | +2.12 |
| trans.time_to_shape_s | 0.45 | 0.55 | +0.10 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 35.03 | 34.22 | -0.81 |
| trans.time_to_shape_static_s | 0.22 | 0.41 | +0.19 |

Final hashes identical to baseline: false

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 15.33 | 12.50 | -2.83 |
| aerial.headers_clear | 0.50 | 0.33 | -0.17 |
| aerial.headers_pass | 13.67 | 10.33 | -3.33 |
| aerial.headers_shot | 1.17 | 1.83 | +0.67 |
| aerial.jumps_gk | 7.67 | 2.67 | -5.00 |
| aerial.jumps_outfield | 34.67 | 36 | +1.33 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.08 | 0.22 | +0.15 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.50 | 1.13 | -0.37 |
| collision.any.stuck_mean_ticks | 30.02 | 20.19 | -9.82 |
| collision.any.stuck_pairs | 6.33 | 3.33 | -3.00 |
| collision.any.ticks_gt1cm_per_min | 5.43 | 0.23 | -5.20 |
| collision.any.ticks_per_min | 22.86 | 9.82 | -13.04 |
| collision.correction_vel_corrected_p50_mps | 1.03 | 0.83 | -0.20 |
| collision.correction_vel_corrected_p99_mps | 9.95 | 12.00 | +2.05 |
| collision.correction_vel_corrected_pct | 0.08 | 0.06 | -0.02 |
| collision.correction_vel_max_mps | 12.99 | 13.22 | +0.23 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.05 | -0.02 |
| collision.opponent.depth_max_m | 0.08 | 0.22 | +0.15 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.47 | 1.07 | -0.40 |
| collision.opponent.stuck_mean_ticks | 30.02 | 20.19 | -9.82 |
| collision.opponent.stuck_pairs | 6.33 | 3.33 | -3.00 |
| collision.opponent.ticks_gt1cm_per_min | 5.43 | 0.23 | -5.20 |
| collision.opponent.ticks_per_min | 22.83 | 9.75 | -13.08 |
| collision.teammate.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0.02 | 0.03 | +0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0.02 | 0.03 | +0.02 |
| collisions.depth.carrier_episode_mean_ticks | 3.67 | n/a | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0.33 | 0 | -0.33 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0.33 | 0 | -0.33 |
| collisions.depth.jostle_pair_ticks_per_10min | 599.3 | 381.2 | -218.19 |
| collisions.depth.max_cm | 7.80 | 22.31 | +14.51 |
| collisions.depth.mean_cm | 0.76 | 0.92 | +0.16 |
| collisions.depth.onset_closing_speed_deep_mean_mps | 2.23 | 0.42 | -1.81 |
| collisions.depth.onset_closing_speed_mean_mps | 2.76 | 2.90 | +0.14 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.73 | 3.32 | +0.59 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0.33 | 1.67 | +1.33 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0.33 | 2.33 | +2.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 1.67 | +1.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0.33 | 2.33 | +2.00 |
| contact.carrier_episodes_per_10min | 45.31 | 39.61 | -5.70 |
| contact.controlled_player_episodes_per_10min | 125.4 | 124.1 | -1.28 |
| contact.episodes_per_10min | 202.9 | 198.0 | -4.85 |
| contact.initiated_per_10min | 101.4 | 99.02 | -2.42 |
| contact.off_ball_episodes_per_10min | 112.3 | 118.8 | +6.56 |
| coord.cruise_over72_pct | 42.20 | 43.22 | +1.02 |
| coord.dual_chaser_pct_of_loose | 13.75 | 15.49 | +1.74 |
| coord.dual_chaser_ticks_per_min | 333.3 | 363.3 | +29.99 |
| coord.engagers3_pct_of_carrier_ticks | 0.05 | 0.08 | +0.03 |
| coord.engagers3_ticks_per_min | 0.32 | 0.43 | +0.12 |
| coord.mark_steal_per_defender_min | 0.16 | 0.18 | +0.03 |
| coord.max_simultaneous_chasers | 3.67 | 4.17 | +0.50 |
| def.interception_events_per_10min | 24.48 | 29.13 | +4.64 |
| def.interceptions_per_10min | 27.32 | 31.45 | +4.14 |
| def.tackle_attempts_per_10min | 10.49 | 19.13 | +8.64 |
| def.tackle_success_pct | 71.71 | 59.28 | -12.42 |
| def.tackles_won_per_10min | 7.49 | 11.98 | +4.49 |
| gk.catch_share_pct | 67.83 | 38.51 | -29.32 |
| gk.catches | 7.33 | 1.83 | -5.50 |
| gk.claims_non_save | 3.17 | 3.67 | +0.50 |
| gk.dive.count | 8.50 | 5.17 | -3.33 |
| gk.dive.down_max_ticks | 37.50 | 35.67 | -1.83 |
| gk.dive.down_mean_ticks | 30.38 | 27.16 | -3.22 |
| gk.dive.duration_max_ticks | 55.67 | 47.83 | -7.83 |
| gk.dive.duration_mean_ticks | 40.73 | 32.05 | -8.67 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 4.38 | 59.48 | +55.10 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 62.29 | 52.90 | -9.39 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 63.96 | 53.89 | -10.06 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 3.00 | 0 | -3.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 15.49 | 2.50 | -12.99 |
| gk.dive.live_ball_down_ticks | 82.50 | 56.50 | -26.00 |
| gk.dive.live_ball_down_ticks_per_10min | 82.44 | 56.39 | -26.05 |
| gk.dive.per_10min | 8.49 | 5.16 | -3.34 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 78.45 | 68.58 | -9.87 |
| gk.excursion_mean_s | 1.26 | 0.97 | -0.29 |
| gk.excursions_gt1s_per_10min | 3.50 | 3.16 | -0.34 |
| gk.gathers | 10.50 | 5.50 | -5.00 |
| gk.goals_conceded | 1.33 | 4 | +2.67 |
| gk.goals_conceded_gk_gt3m_off_line | 1.17 | 3.33 | +2.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.72 | 0.91 | -0.82 |
| gk.hands.hold_mean_s | 1.53 | 1.21 | -0.32 |
| gk.hands.holds | 7.50 | 2.33 | -5.17 |
| gk.line_dist_at_conceded_shot_mean_m | 2.31 | 4.46 | +2.15 |
| gk.line_dist_max_m | 8.30 | 8.20 | -0.10 |
| gk.line_dist_mean_m | 4.43 | 4.44 | +0.02 |
| gk.parries | 2.17 | 1.33 | -0.83 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 1.20 | 1.49 | +0.29 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 5.67 | 9.33 | +3.67 |
| gk.rush_per_10min | 5.66 | 9.32 | +3.66 |
| gk.saves | 9.50 | 3.17 | -6.33 |
| gk.tips_over | 0 | 0 | +0.00 |
| human.contact.forward_kept_mean | 0.97 | 0.97 | -0.00 |
| human.contact.heading_dev_mean_deg | 3.79 | 3.44 | -0.35 |
| human.contact.heading_dev_p95_deg | 18.43 | 18.43 | +0.00 |
| human.contact.reversal_ticks | 0 | 0 | +0.00 |
| human.contact.ticks_per_10min | 787.0 | 814.6 | +27.53 |
| human.contact_stumbles_per_10min | 0 | 0 | +0.00 |
| human.stumble_mean_ticks | 0 | 0 | +0.00 |
| human.stumbles_per_10min | 0 | 0 | +0.00 |
| match.fouls | 0.33 | 0 | -0.33 |
| match.goals | 1.33 | 4 | +2.67 |
| match.offsides | 0.67 | 0.33 | -0.33 |
| match.passes_completed_pct | 77.99 | 76.03 | -1.96 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 14.17 | 9.33 | -4.83 |
| match.shots_on_target | 10 | 7 | -3.00 |
| move.accel_from_pos_mean_mps2 | 10.46 | 10.48 | +0.02 |
| move.accel_gt10_pct | 50.64 | 50.43 | -0.21 |
| move.accel_mean_mps2 | 10.43 | 10.43 | +0.00 |
| move.class_time_pct.0 | 6.50 | 6.55 | +0.05 |
| move.class_time_pct.1 | 3.44 | 3.51 | +0.07 |
| move.class_time_pct.2 | 71.46 | 71.67 | +0.21 |
| move.class_time_pct.3 | 18.61 | 18.28 | -0.33 |
| move.dspeed_max_mps_per_tick | 5.28 | 5.73 | +0.45 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.24 | 3.22 | -0.02 |
| move.heading_change_pct.0_10 | 99.64 | 99.64 | -0.00 |
| move.heading_change_pct.10_45 | 0.35 | 0.35 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 13.14 | 14.21 | +1.07 |
| move.lateral_accel_mean_mps2 | 7.71 | 7.77 | +0.05 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 200.3 | 206.7 | +6.40 |
| move.side_flips_by_class.0_share_pct | 40.23 | 40.10 | -0.13 |
| move.side_flips_by_class.1_per_player_min | 78.52 | 81.63 | +3.11 |
| move.side_flips_by_class.1_share_pct | 7.96 | 7.95 | -0.01 |
| move.side_flips_by_class.2_per_player_min | 15.77 | 16.88 | +1.11 |
| move.side_flips_by_class.2_share_pct | 39.29 | 40.67 | +1.38 |
| move.side_flips_by_class.3_per_player_min | 20.63 | 19.84 | -0.79 |
| move.side_flips_by_class.3_share_pct | 12.52 | 11.27 | -1.24 |
| move.side_flips_cause.desired_per_player_min | 17.06 | 17.89 | +0.83 |
| move.side_flips_cause.filter_per_player_min | 12.67 | 13.14 | +0.47 |
| move.side_flips_cause.limiter_per_player_min | 1.34 | 1.20 | -0.14 |
| move.side_flips_cause.sampler_per_player_min | 0.81 | 0.97 | +0.16 |
| move.side_flips_per_player_min | 31.88 | 33.20 | +1.32 |
| move.side_flips_schmitt_per_player_min | 33.91 | 33.59 | -0.32 |
| move.side_flips_speed_ge3_per_player_min | 37.33 | 38.93 | +1.60 |
| move.side_flips_speed_lt3_per_player_min | 12.38 | 13.02 | +0.64 |
| move.speed_oscillation_pct | 3.26 | 3.30 | +0.04 |
| move.turn_rate_mean_deg_per_s | 90.14 | 89.53 | -0.61 |
| pass.attempts_per_10min | 143.4 | 153.4 | +10.03 |
| pass.clearances_per_10min | 11.82 | 8.16 | -3.67 |
| pass.completion.ground_pct | 87.14 | 80.85 | -6.29 |
| pass.completion.lofted_pct | 37.70 | 32.94 | -4.76 |
| pass.completion.switch_pct | 100 | 50 | -50.00 |
| pass.completion.through_pct | 89.31 | 90.22 | +0.91 |
| pass.completion_pct | 74.47 | 73.11 | -1.36 |
| pass.forward_share_pct | 55.93 | 56.24 | +0.31 |
| pass.ground_share_pct | 43.61 | 45.16 | +1.55 |
| pass.intercepted_pct | 19.97 | 21.37 | +1.40 |
| pass.lofted_share_pct | 28.18 | 24.30 | -3.88 |
| pass.mean_length_m | 16.25 | 15.47 | -0.78 |
| pass.restart_passes_per_10min | 11.32 | 15.64 | +4.32 |
| pass.switch_share_pct | 0.09 | 0.23 | +0.14 |
| pass.through_share_pct | 28.20 | 30.54 | +2.34 |
| press.closing_down_mean_s | 0.26 | 0.23 | -0.03 |
| press.closing_down_median_s | 0.06 | 0.05 | -0.02 |
| press.closing_down_unpressed_pct | 50.66 | 47.55 | -3.11 |
| press.pressure_share_pct | 33.20 | 37.93 | +4.73 |
| press.receptions_per_10min | 160.6 | 173.4 | +12.84 |
| punish.goal_pct_of_high_turnovers | 3.71 | 16.47 | +12.76 |
| punish.goals_within_10s_per_10min | 0.83 | 2.50 | +1.66 |
| punish.high_turnovers_won_per_10min | 14.16 | 16.81 | +2.65 |
| punish.shot_pct_of_high_turnovers | 38.63 | 27.06 | -11.57 |
| punish.shots_within_10s_per_10min | 8.82 | 5.49 | -3.33 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0.33 | 0 | -0.33 |
| ref.fouls.challenge_per_10min | 0.33 | 0 | -0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.33 | 0 | -0.33 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.18 | 19.32 | +0.14 |
| shape.attacking.anchor_dist_m.forward | 23.16 | 22.65 | -0.52 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.32 | 2.27 | -0.05 |
| shape.attacking.anchor_dist_m.midfielder | 19.11 | 17.58 | -1.52 |
| shape.attacking.anchor_dist_shape_m.defender | 16.36 | 15.29 | -1.07 |
| shape.attacking.anchor_dist_shape_m.forward | 18.55 | 18.29 | -0.26 |
| shape.attacking.anchor_dist_shape_m.midfielder | 13.51 | 11.00 | -2.51 |
| shape.attacking.bbox_area_m2 | 2122.0 | 1995.0 | -126.98 |
| shape.attacking.bbox_depth_m | 45.57 | 43.60 | -1.96 |
| shape.attacking.bbox_width_m | 45.41 | 44.64 | -0.77 |
| shape.attacking.length_m | 45.57 | 43.60 | -1.96 |
| shape.attacking.nearest_mate_mean_m | 12.55 | 11.94 | -0.61 |
| shape.attacking.nearest_mate_p10_m | 5.86 | 5.42 | -0.44 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 20.39 | 19.79 | -0.60 |
| shape.attacking.width_m | 45.41 | 44.64 | -0.77 |
| shape.defending.anchor_dist_m.defender | 20.46 | 18.29 | -2.17 |
| shape.defending.anchor_dist_m.forward | 23.54 | 24.49 | +0.95 |
| shape.defending.anchor_dist_m.goalkeeper | 2.52 | 2.53 | +0.01 |
| shape.defending.anchor_dist_m.midfielder | 18.08 | 17.29 | -0.80 |
| shape.defending.anchor_dist_shape_m.defender | 17.11 | 16.17 | -0.94 |
| shape.defending.anchor_dist_shape_m.forward | 19.82 | 18.97 | -0.85 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.92 | 10.58 | -2.33 |
| shape.defending.bbox_area_m2 | 1663.9 | 1540.8 | -123.12 |
| shape.defending.bbox_depth_m | 41.68 | 38.90 | -2.77 |
| shape.defending.bbox_width_m | 38.69 | 38.15 | -0.54 |
| shape.defending.length_m | 41.68 | 38.90 | -2.77 |
| shape.defending.line_x_std_m | 5.54 | 5.47 | -0.06 |
| shape.defending.line_x_variance_m2 | 54.96 | 53.51 | -1.45 |
| shape.defending.nearest_mate_mean_m | 10.95 | 10.41 | -0.54 |
| shape.defending.nearest_mate_p10_m | 5.58 | 5.05 | -0.52 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 75.77 | 71.38 | -4.39 |
| shape.defending.stretch_m | 17.59 | 16.94 | -0.65 |
| shape.defending.swarm2_pct | 0.80 | 0.76 | -0.04 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.69 | 38.15 | -0.54 |
| shot.count | 14.17 | 9.33 | -4.83 |
| shot.goals_per_shot | 0.06 | 0.49 | +0.43 |
| shot.mean_distance_m | 18.16 | 10.00 | -8.16 |
| shot.outside_box_pct | 63.23 | 0.79 | -62.43 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 14.15 | 9.32 | -4.84 |
| shot.sot_pct | 73.07 | 75.76 | +2.70 |
| shot.xg | 1.22 | 1.81 | +0.59 |
| shot.xg_per_10min | 1.22 | 1.80 | +0.59 |
| shot.xg_per_shot | 0.08 | 0.22 | +0.14 |
| support.carrier_pct_of_open_play | 14.69 | 16.53 | +1.84 |
| support.cluster_pct | 7.63 | 7.95 | +0.32 |
| support.depth_m | 43.69 | 41.93 | -1.76 |
| support.forward_options_mean | 0.68 | 0.56 | -0.12 |
| support.nearest_option_dist_m | 12.75 | 13.02 | +0.27 |
| support.open_options_mean | 2.75 | 2.76 | +0.02 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 63.17 | 63.79 | +0.62 |
| support.passes_completed_tracked | 103.3 | 111.2 | +7.83 |
| support.release_pass_completed_pct | 83.33 | 25 | -58.33 |
| support.releases_per_10min | 0.83 | 0.50 | -0.33 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.33 | 3.83 | +1.50 |
| support.ticks_with_le1_option_pct | 34.35 | 38.44 | +4.09 |
| support.width_m | 44.22 | 43.75 | -0.47 |
| trans.count_per_10min | 34.14 | 35.78 | +1.64 |
| trans.counterpress_pct | 61.22 | 61.35 | +0.13 |
| trans.forward_recovery_speed_mps_0_5s | 7.11 | 7.07 | -0.05 |
| trans.forward_sprint_share_0_5s | 69.44 | 68.83 | -0.61 |
| trans.forward_sprint_share_0_5s_7mps | 58.35 | 57.76 | -0.58 |
| trans.forwards_staying_high_mean | 1.30 | 1.18 | -0.12 |
| trans.in_shape_at_turnover_pct | 66.53 | 63.41 | -3.12 |
| trans.mid_recovery_speed_mps_0_5s | 6.44 | 6.47 | +0.03 |
| trans.mid_sprint_share_0_5s | 59.69 | 60.73 | +1.03 |
| trans.mid_sprint_share_0_5s_7mps | 48.06 | 48.37 | +0.31 |
| trans.outfield_stamina_end_permille | 888.5 | 895.1 | +6.57 |
| trans.pct_outfield_behind_ball_at_3s | 74.72 | 68.67 | -6.04 |
| trans.pct_outfield_behind_ball_at_6s | 79.81 | 79.72 | -0.08 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 25.80 | 22.31 | -3.49 |
| trans.time_to_shape_s | 0.75 | 0.80 | +0.05 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 31.75 | 27.43 | -4.32 |
| trans.time_to_shape_static_s | 0.42 | 0.46 | +0.04 |

Final hashes identical to baseline: false


