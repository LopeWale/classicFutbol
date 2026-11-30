# Match analytics

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 5.67 | 8.33 | **0.68** | 0.68 | n/a |
| match.shots_on_target | 4.67 | 2.67 | **1.75** | 1.75 | n/a |
| match.goals | 1.33 | 1.33 | **1** | 1 | n/a |
| shot.xg | 0.93 | 1.54 | **0.61** | 0.61 | n/a |
| match.possession_pct | 46.62 | 53.38 | **0.87** | 0.87 | n/a |
| def.tackles_won_per_10min | 11 | 12 | **0.92** | 0.92 | n/a |
| ref.fouls_per_10min | 2.33 | 1.33 | **1.75** | 1.75 | n/a |
| def.interceptions_per_10min | 33.33 | 33.33 | **1** | 1 | n/a |
| contact.initiated_per_10min | 63.33 | 71.67 | **0.88** | 0.88 | n/a |
| contact.carrier_episodes_per_10min | 14.33 | 14 | **1.02** | 1.02 | n/a |
| contact.controlled_player_episodes_per_10min | 97.33 | 96 | **1.01** | 1.01 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 12 | 18 | **0.67** | 0.67 | n/a |
| match.shots_on_target | 9 | 9 | **1** | 1 | n/a |
| match.goals | 3.67 | 5 | **0.73** | 0.73 | n/a |
| shot.xg | 2.43 | 4.24 | **0.57** | 0.57 | n/a |
| match.possession_pct | 50.42 | 49.58 | **1.02** | 1.02 | n/a |
| def.tackles_won_per_10min | 19.97 | 27.62 | **0.72** | 0.72 | n/a |
| ref.fouls_per_10min | 2.66 | 0.67 | **4.00** | 4.00 | n/a |
| def.interceptions_per_10min | 19.63 | 20.97 | **0.94** | 0.94 | n/a |
| contact.initiated_per_10min | 56.56 | 78.22 | **0.72** | 0.72 | n/a |
| contact.carrier_episodes_per_10min | 23.97 | 22.63 | **1.06** | 1.06 | n/a |
| contact.controlled_player_episodes_per_10min | 93.18 | 90.51 | **1.03** | 1.03 | n/a |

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
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 12 / 18 **high** | 75.10 **high** / 50 | 2.67 **high** / 0.67 | 0 **low** / 0.33 | 0 / 0 | 89.06 / 85.73 |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 5.67 / 8.33 **high** | 74.07 **high** / 32.59 **low** | 2.33 **high** / 1.33 | 0.33 / 0 **low** | 0 / 0 | 76.22 **low** / 76.17 **low** |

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
| 1 | `6814def3ebf68b22` | |
| 2 | `bcae4c4e648699e1` | |
| 3 | `a0a6691c772e1136` | |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.05, shots_total = 30, ticks_simulated = 39635.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 0.67 | **1.67** |
| goals | 3.67 | 5 | **4.33** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 90.74 | 86.81 | **88.77** |
| possession_pct | 50.42 | 49.58 | **50** |
| shots | 12 | 18 | **15** |
| shots_on_target | 9 | 9 | **9** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12 | 18 | **15** |
| goals_per_shot | 0.30 | 0.26 | **0.28** |
| mean_distance_m | 10.26 | 9.97 | **10.11** |
| outside_box_pct | 22.09 | 18.10 | **20.09** |
| penalties | 0 | 0.67 | **0.33** |
| per_10min | 11.98 | 17.97 | **14.97** |
| sot_pct | 75.10 | 50 | **62.55** |
| xg | 2.43 | 4.24 | **3.33** |
| xg_per_10min | 2.42 | 4.24 | **3.33** |
| xg_per_shot | 0.20 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 221.6 | 193.0 | **207.3** |
| clearances_per_10min | 3.66 | 3.66 | **3.66** |
| completion.ground_pct | 96.07 | 94.68 | **95.38** |
| completion.lofted_pct | 47.88 | 34.87 | **41.38** |
| completion.switch_pct | 52.78 | 66.67 | **59.72** |
| completion.through_pct | 86.41 | 87.12 | **86.76** |
| completion_pct | 89.06 | 85.73 | **87.40** |
| forward_share_pct | 51.04 | 53.13 | **52.08** |
| ground_share_pct | 57.82 | 54.80 | **56.31** |
| intercepted_pct | 9.44 | 10.41 | **9.92** |
| lofted_share_pct | 7.62 | 11.05 | **9.34** |
| mean_length_m | 11.25 | 11.09 | **11.17** |
| restart_passes_per_10min | 15.30 | 11.97 | **13.64** |
| switch_share_pct | 1.66 | 1.54 | **1.60** |
| through_share_pct | 34.56 | 34.14 | **34.35** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.29 | 16.64 | **18.47** |
| interceptions_per_10min | 19.63 | 20.97 | **20.30** |
| tackle_attempts_per_10min | 35.28 | 39.93 | **37.60** |
| tackle_success_pct | 55.86 | 69.66 | **62.76** |
| tackles_won_per_10min | 19.97 | 27.62 | **23.80** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.32 | **0.31** |
| closing_down_median_s | 0.03 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 43.92 | 46.88 | **45.40** |
| pressure_share_pct | 32.43 | 30.14 | **31.28** |
| receptions_per_10min | 226.0 | 255.6 | **240.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.80 | 7.54 | **9.17** |
| goals_within_10s_per_10min | 1.33 | 1.00 | **1.17** |
| high_turnovers_won_per_10min | 13.31 | 12.31 | **12.81** |
| shot_pct_of_high_turnovers | 25.27 | 43.83 | **34.55** |
| shots_within_10s_per_10min | 3.66 | 5.32 | **4.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 0.67 | **1.67** |
| fouls.challenge_per_10min | 2.00 | 0.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.66 | 0.67 | **1.66** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.67 | **0.33** |
| penalties_conceded | 0.67 | 0 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23.97 | 22.63 | **23.30** |
| controlled_player_episodes_per_10min | 93.18 | 90.51 | **91.84** |
| episodes_per_10min | 134.8 | 134.8 | **134.8** |
| initiated_per_10min | 56.56 | 78.22 | **67.39** |
| off_ball_episodes_per_10min | 88.18 | 88.18 | **88.18** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.89 | 49.05 | **34.47** |
| catches | 1.33 | 2.67 | **2** |
| claims_non_save | 1.67 | 1 | **1.33** |
| dive.count | 7.67 | 8.67 | **8.17** |
| dive.down_max_ticks | 31 | 37.33 | **34.17** |
| dive.down_mean_ticks | 11.97 | 21.69 | **16.83** |
| dive.duration_max_ticks | 36.67 | 53.33 | **45** |
| dive.duration_mean_ticks | 23.50 | 27.91 | **25.70** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.23 | 26.67 | **19.95** |
| dive.live_ball_down.airborne_ticks_per_10min | 84.55 | 87.18 | **85.86** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 105.2 | 90.50 | **97.84** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.63 | 16.64 | **20.13** |
| dive.live_ball_down_ticks | 129 | 107.3 | **118.2** |
| dive.live_ball_down_ticks_per_10min | 128.8 | 107.1 | **118.0** |
| dive.per_10min | 7.65 | 8.65 | **8.15** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.30 | 60.34 | **55.82** |
| excursion_mean_s | 0 | 0.24 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 3.67 | **3.33** |
| goals_conceded | 5 | 3.67 | **4.33** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 1.33 | **2** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.78 | 1.93 | **1.86** |
| hands.hold_mean_s | 1.07 | 1.46 | **1.27** |
| hands.holds | 2 | 3 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.94 | 2.85 | **2.90** |
| line_dist_max_m | 5.38 | 5.62 | **5.50** |
| line_dist_mean_m | 3.09 | 3.10 | **3.10** |
| parries | 5.33 | 2.67 | **4** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.06 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 7 | 5.33 | **6.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.86 | 6.16 | **6.01** |
| attacking.anchor_dist_m.forward | 13.03 | 13.43 | **13.23** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.74 | 14.73 | **15.24** |
| attacking.anchor_dist_shape_m.defender | 6.40 | 6.58 | **6.49** |
| attacking.anchor_dist_shape_m.forward | 9.46 | 9.62 | **9.54** |
| attacking.anchor_dist_shape_m.midfielder | 10.89 | 9.54 | **10.22** |
| attacking.bbox_area_m2 | 327.9 | 338.4 | **333.2** |
| attacking.bbox_depth_m | 21.21 | 21.36 | **21.29** |
| attacking.bbox_width_m | 15.23 | 15.44 | **15.34** |
| attacking.length_m | 21.21 | 21.36 | **21.29** |
| attacking.nearest_mate_mean_m | 10.49 | 10.66 | **10.58** |
| attacking.nearest_mate_p10_m | 3.56 | 3.65 | **3.60** |
| attacking.pct_of_open_play | 52.08 | 47.92 | **50** |
| attacking.stretch_m | 9.67 | 9.74 | **9.71** |
| attacking.width_m | 15.23 | 15.44 | **15.34** |
| defending.anchor_dist_m.defender | 6.68 | 6.37 | **6.52** |
| defending.anchor_dist_m.forward | 15.75 | 15.58 | **15.66** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.31 | **1.32** |
| defending.anchor_dist_m.midfielder | 14.81 | 12.73 | **13.77** |
| defending.anchor_dist_shape_m.defender | 8.30 | 8.04 | **8.17** |
| defending.anchor_dist_shape_m.forward | 10.20 | 9.56 | **9.88** |
| defending.anchor_dist_shape_m.midfielder | 9.77 | 7.85 | **8.81** |
| defending.bbox_area_m2 | 262.4 | 277.9 | **270.2** |
| defending.bbox_depth_m | 16.20 | 16.76 | **16.48** |
| defending.bbox_width_m | 15.99 | 15.91 | **15.95** |
| defending.length_m | 16.20 | 16.76 | **16.48** |
| defending.line_x_std_m | 5.55 | 4.93 | **5.24** |
| defending.line_x_variance_m2 | 50.81 | 40.08 | **45.44** |
| defending.nearest_mate_mean_m | 9.47 | 9.79 | **9.63** |
| defending.nearest_mate_p10_m | 3.54 | 3.81 | **3.68** |
| defending.pct_of_open_play | 47.92 | 52.08 | **50** |
| defending.pct_outfield_behind_ball | 65.67 | 70.82 | **68.24** |
| defending.stretch_m | 8.45 | 8.53 | **8.49** |
| defending.swarm2_pct | 1.02 | 1.88 | **1.45** |
| defending.swarm3_pct | 0 | 0.04 | **0.02** |
| defending.width_m | 15.99 | 15.91 | **15.95** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.92 | 37.61 | **40.77** |
| counterpress_pct | 58.32 | 60.23 | **59.28** |
| forward_recovery_speed_mps_0_5s | 6.38 | 6.46 | **6.42** |
| forward_sprint_share_0_5s | 58.48 | 59.47 | **58.97** |
| forward_sprint_share_0_5s_7mps | 46.65 | 48.69 | **47.67** |
| forwards_staying_high_mean | 0.56 | 0.75 | **0.65** |
| in_shape_at_turnover_pct | 48.15 | 60.77 | **54.46** |
| mid_recovery_speed_mps_0_5s | 6.34 | 6.16 | **6.25** |
| mid_sprint_share_0_5s | 59.10 | 54.40 | **56.75** |
| mid_sprint_share_0_5s_7mps | 49.70 | 45.61 | **47.65** |
| outfield_stamina_end_permille | 902.8 | 954.4 | **928.6** |
| pct_outfield_behind_ball_at_3s | 61.50 | 73.62 | **67.56** |
| pct_outfield_behind_ball_at_6s | 74.31 | 70.73 | **72.52** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 21.25 | 12.72 | **16.99** |
| time_to_shape_s | 0.87 | 0.49 | **0.68** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.25 | 22.67 | **26.46** |
| time_to_shape_static_s | 1.09 | 0.57 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.62 | 21.84 | **22.23** |
| cluster_pct | 5.89 | 4.76 | **5.32** |
| depth_m | 22.46 | 22.59 | **22.52** |
| forward_options_mean | 0.25 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.51 | 12.02 | **12.27** |
| open_options_mean | 1.19 | 1.09 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.59 | 65.66 | **65.12** |
| passes_completed_tracked | 193.7 | 162.7 | **178.2** |
| release_pass_completed_pct | 66.19 | 67.45 | **66.82** |
| releases_per_10min | 21.63 | 22.30 | **21.96** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 5.33 | **3.66** |
| ticks_with_le1_option_pct | 60.84 | 65.47 | **63.16** |
| width_m | 14.94 | 14.98 | **14.96** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.57 | 14.85 | **14.71** |
| accel_gt10_pct | 49.61 | 50.60 | **50.11** |
| accel_mean_mps2 | 14.43 | 14.74 | **14.59** |
| class_time_pct.0 | 12.86 | 12.38 | **12.62** |
| class_time_pct.1 | 7.92 | 8.15 | **8.03** |
| class_time_pct.2 | 63.61 | 62.36 | **62.98** |
| class_time_pct.3 | 15.61 | 17.12 | **16.36** |
| dspeed_max_mps_per_tick | 6.76 | 6.16 | **6.46** |
| heading_change_p95_deg_per_tick_gt3mps | 5.24 | 5.15 | **5.19** |
| heading_change_pct.0_10 | 97.22 | 97.20 | **97.21** |
| heading_change_pct.10_45 | 2.77 | 2.78 | **2.78** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.62 | 16.20 | **16.91** |
| lateral_accel_mean_mps2 | 9.78 | 9.79 | **9.79** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 129.5 | 113.6 | **121.6** |
| side_flips_by_class.0_share_pct | 43.28 | 38.78 | **41.03** |
| side_flips_by_class.1_per_player_min | 35.84 | 38.49 | **37.16** |
| side_flips_by_class.1_share_pct | 7.33 | 8.67 | **8.00** |
| side_flips_by_class.2_per_player_min | 25.71 | 25.27 | **25.49** |
| side_flips_by_class.2_share_pct | 42.47 | 43.52 | **43.00** |
| side_flips_by_class.3_per_player_min | 17.00 | 19.19 | **18.10** |
| side_flips_by_class.3_share_pct | 6.91 | 9.03 | **7.97** |
| side_flips_cause.desired_per_player_min | 18.43 | 15.41 | **16.92** |
| side_flips_cause.filter_per_player_min | 16.01 | 16.47 | **16.24** |
| side_flips_cause.limiter_per_player_min | 1.58 | 1.79 | **1.69** |
| side_flips_cause.sampler_per_player_min | 2.47 | 2.61 | **2.54** |
| side_flips_per_player_min | 38.50 | 36.28 | **37.39** |
| side_flips_schmitt_per_player_min | 47.14 | 46.31 | **46.73** |
| side_flips_speed_ge3_per_player_min | 49.78 | 46.13 | **47.95** |
| side_flips_speed_lt3_per_player_min | 14.43 | 15.46 | **14.94** |
| speed_oscillation_pct | 5.77 | 6.02 | **5.90** |
| turn_rate_mean_deg_per_s | 124.5 | 123.5 | **124.0** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 13.05 | 13.10 | **13.07** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.69 | 14.65 | **14.17** |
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
| depth.restart_onset_episodes_per_10min | 0.66 | 0.66 | **0.66** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.66 | 0.66 | **0.66** |
| depth.ticks_gt5cm_per_10min | 0.66 | 0.66 | **0.66** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.34 | 36.00 | **36.67** |
| dual_chaser_pct_of_loose | 24.25 | 21.05 | **22.65** |
| dual_chaser_ticks_per_min | 474.7 | 411.9 | **443.3** |
| engagers3_pct_of_carrier_ticks | 0.16 | 0.79 | **0.48** |
| engagers3_ticks_per_min | 1.36 | 6.46 | **3.91** |
| mark_steal_per_defender_min | 0.11 | 0.26 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 11.33 | 10.33 | **10.83** |
| headers_clear | 1.67 | 1.67 | **1.67** |
| headers_pass | 7.67 | 6.67 | **7.17** |
| headers_shot | 2 | 2 | **2** |
| jumps_gk | 6.33 | 5 | **5.67** |
| jumps_outfield | 22.67 | 22.67 | **22.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.29 | 16.48 | 31-46 |
| width_m | 15.34 | 15.95 | 35-48 |
| stretch_m | 9.71 | 8.49 | 7-16 |
| nearest_mate_mean_m | 10.58 | 9.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.60 | 3.68 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ca1ccc603b788129` | |
| 2 | `8e85e1cfa317aa62` | |
| 3 | `c068a291a82063df` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.39, shots_total = 14, ticks_simulated = 37359.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 1.33 | **1.83** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 79.97 | 79.05 | **79.51** |
| possession_pct | 46.62 | 53.38 | **50** |
| shots | 5.67 | 8.33 | **7** |
| shots_on_target | 4.67 | 2.67 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 8.33 | **7** |
| goals_per_shot | 0.17 | 0.18 | **0.17** |
| mean_distance_m | 16.71 | 11.71 | **14.21** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.67 | 8.33 | **7** |
| sot_pct | 74.07 | 32.59 | **53.33** |
| xg | 0.93 | 1.54 | **1.24** |
| xg_per_10min | 0.93 | 1.54 | **1.24** |
| xg_per_shot | 0.14 | 0.18 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163 | 155.3 | **159.2** |
| clearances_per_10min | 7 | 4.67 | **5.83** |
| completion.ground_pct | 94.87 | 92.48 | **93.67** |
| completion.lofted_pct | 22.64 | 33.21 | **27.92** |
| completion.switch_pct | 50 | 33.33 | **41.67** |
| completion.through_pct | 89.08 | 91.67 | **90.38** |
| completion_pct | 76.22 | 76.17 | **76.19** |
| forward_share_pct | 63.53 | 62.16 | **62.84** |
| ground_share_pct | 39.14 | 36.05 | **37.59** |
| intercepted_pct | 20.41 | 21.50 | **20.96** |
| lofted_share_pct | 23.12 | 27.05 | **25.08** |
| mean_length_m | 15.93 | 15.61 | **15.77** |
| restart_passes_per_10min | 6.67 | 7 | **6.83** |
| switch_share_pct | 0.41 | 0.81 | **0.61** |
| through_share_pct | 37.74 | 36.90 | **37.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28 | 28.67 | **28.33** |
| interceptions_per_10min | 33.33 | 33.33 | **33.33** |
| tackle_attempts_per_10min | 19.33 | 18 | **18.67** |
| tackle_success_pct | 54.69 | 66.86 | **60.77** |
| tackles_won_per_10min | 11 | 12 | **11.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.32 | **0.33** |
| closing_down_median_s | 0.04 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 49.47 | 53.03 | **51.25** |
| pressure_share_pct | 30.72 | 25.89 | **28.31** |
| receptions_per_10min | 173 | 182 | **177.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 1.96 | **3.76** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 8 | 15.33 | **11.67** |
| shot_pct_of_high_turnovers | 33.89 | 21.73 | **27.81** |
| shots_within_10s_per_10min | 2.33 | 3 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 1.33 | **1.83** |
| fouls.challenge_per_10min | 1.67 | 0.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 1.33 | **1.83** |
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
| carrier_episodes_per_10min | 14.33 | 14 | **14.17** |
| controlled_player_episodes_per_10min | 97.33 | 96 | **96.67** |
| episodes_per_10min | 135 | 135 | **135** |
| initiated_per_10min | 63.33 | 71.67 | **67.50** |
| off_ball_episodes_per_10min | 106.7 | 106.7 | **106.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 75.56 | **51.67** |
| catches | 1.33 | 2.67 | **2** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 5.33 | 4 | **4.67** |
| dive.down_max_ticks | 31.67 | 30.67 | **31.17** |
| dive.down_mean_ticks | 15.40 | 29.17 | **22.29** |
| dive.duration_max_ticks | 37 | 45 | **41** |
| dive.duration_mean_ticks | 27.03 | 40.17 | **33.60** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 16.67 | 5.56 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 47 | 47 | **47** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 55.67 | 48 | **51.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.67 | 2.33 | **2** |
| dive.live_ball_down_ticks | 57.33 | 50.33 | **53.83** |
| dive.live_ball_down_ticks_per_10min | 57.33 | 50.33 | **53.83** |
| dive.per_10min | 5.33 | 4 | **4.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.61 | 81.17 | **67.89** |
| excursion_mean_s | 1.14 | 1.03 | **1.09** |
| excursions_gt1s_per_10min | 3 | 1 | **2** |
| gathers | 1.33 | 2.67 | **2** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.14 | 1.66 | **1.40** |
| hands.hold_mean_s | 1.48 | 1.41 | **1.45** |
| hands.holds | 1.33 | 2.67 | **2** |
| line_dist_at_conceded_shot_mean_m | 1.58 | 3.35 | **2.46** |
| line_dist_max_m | 8.16 | 7.51 | **7.83** |
| line_dist_mean_m | 4.55 | 4.61 | **4.58** |
| parries | 2 | 1.33 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.08 | 0.41 | **0.75** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6 | 2.33 | **4.17** |
| rush_per_10min | 6 | 2.33 | **4.17** |
| saves | 3.67 | 4 | **3.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.12 | 19.46 | **18.79** |
| attacking.anchor_dist_m.forward | 24.70 | 23.07 | **23.88** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.28 | 16.46 | **15.87** |
| attacking.anchor_dist_shape_m.defender | 15.38 | 13.24 | **14.31** |
| attacking.anchor_dist_shape_m.forward | 17.93 | 18.77 | **18.35** |
| attacking.anchor_dist_shape_m.midfielder | 8.09 | 9.31 | **8.70** |
| attacking.bbox_area_m2 | 1758.3 | 1868.7 | **1813.5** |
| attacking.bbox_depth_m | 39.49 | 39.89 | **39.69** |
| attacking.bbox_width_m | 43.35 | 45.36 | **44.36** |
| attacking.length_m | 39.49 | 39.89 | **39.69** |
| attacking.nearest_mate_mean_m | 11.75 | 11.97 | **11.86** |
| attacking.nearest_mate_p10_m | 5.91 | 6.10 | **6.01** |
| attacking.pct_of_open_play | 50.35 | 49.65 | **50** |
| attacking.stretch_m | 18.52 | 19.08 | **18.80** |
| attacking.width_m | 43.35 | 45.36 | **44.36** |
| defending.anchor_dist_m.defender | 16.93 | 17.76 | **17.34** |
| defending.anchor_dist_m.forward | 28.08 | 25.85 | **26.97** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.46 | **2.47** |
| defending.anchor_dist_m.midfielder | 16.81 | 16.29 | **16.55** |
| defending.anchor_dist_shape_m.defender | 16.30 | 14.29 | **15.30** |
| defending.anchor_dist_shape_m.forward | 18.87 | 19.83 | **19.35** |
| defending.anchor_dist_shape_m.midfielder | 8.37 | 8.86 | **8.61** |
| defending.bbox_area_m2 | 1408.1 | 1442.1 | **1425.1** |
| defending.bbox_depth_m | 36.19 | 36.02 | **36.11** |
| defending.bbox_width_m | 37.51 | 38.13 | **37.82** |
| defending.length_m | 36.19 | 36.02 | **36.11** |
| defending.line_x_std_m | 4.92 | 5.26 | **5.09** |
| defending.line_x_variance_m2 | 43.99 | 49.71 | **46.85** |
| defending.nearest_mate_mean_m | 10.48 | 10.57 | **10.52** |
| defending.nearest_mate_p10_m | 5.83 | 5.95 | **5.89** |
| defending.pct_of_open_play | 49.65 | 50.35 | **50** |
| defending.pct_outfield_behind_ball | 70.12 | 73.49 | **71.81** |
| defending.stretch_m | 16.30 | 16.49 | **16.40** |
| defending.swarm2_pct | 0.40 | 0.29 | **0.34** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.51 | 38.13 | **37.82** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 30 | **30.33** |
| counterpress_pct | 54.76 | 64.03 | **59.40** |
| forward_recovery_speed_mps_0_5s | 7.10 | 7.11 | **7.10** |
| forward_sprint_share_0_5s | 66.38 | 66.65 | **66.52** |
| forward_sprint_share_0_5s_7mps | 59.11 | 59.21 | **59.16** |
| forwards_staying_high_mean | 1.54 | 1.50 | **1.52** |
| in_shape_at_turnover_pct | 53.10 | 64.89 | **59.00** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.56 | **6.49** |
| mid_sprint_share_0_5s | 59.22 | 60.08 | **59.65** |
| mid_sprint_share_0_5s_7mps | 49.59 | 50.95 | **50.27** |
| outfield_stamina_end_permille | 907.9 | 901.5 | **904.7** |
| pct_outfield_behind_ball_at_3s | 71.18 | 72.50 | **71.84** |
| pct_outfield_behind_ball_at_6s | 75.86 | 78.32 | **77.09** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.99 | 12.72 | **10.35** |
| time_to_shape_s | 1.14 | 0.88 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.63 | 20.05 | **23.34** |
| time_to_shape_static_s | 0.95 | 0.68 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.44 | 19.54 | **18.49** |
| cluster_pct | 3.43 | 3.42 | **3.43** |
| depth_m | 38.22 | 38.49 | **38.36** |
| forward_options_mean | 0.62 | 0.48 | **0.55** |
| nearest_option_dist_m | 12.57 | 13.71 | **13.14** |
| open_options_mean | 3.63 | 3.19 | **3.41** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.10 | 62.29 | **64.70** |
| passes_completed_tracked | 127.3 | 117.7 | **122.5** |
| release_pass_completed_pct | 41.67 | 58.33 | **50** |
| releases_per_10min | 2.67 | 3 | **2.83** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1 | 1 | **1** |
| ticks_with_le1_option_pct | 22.66 | 26.81 | **24.74** |
| width_m | 43.49 | 44.92 | **44.20** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.19 | 11.00 | **11.10** |
| accel_gt10_pct | 41.80 | 40.99 | **41.40** |
| accel_mean_mps2 | 11.16 | 10.97 | **11.06** |
| class_time_pct.0 | 6.12 | 6.24 | **6.18** |
| class_time_pct.1 | 3.00 | 2.83 | **2.92** |
| class_time_pct.2 | 69.95 | 69.91 | **69.93** |
| class_time_pct.3 | 20.93 | 21.02 | **20.97** |
| dspeed_max_mps_per_tick | 6.80 | 6.69 | **6.75** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.03 | **4.05** |
| heading_change_pct.0_10 | 98.59 | 98.67 | **98.63** |
| heading_change_pct.10_45 | 1.40 | 1.32 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.66 | 6.30 | **6.48** |
| lateral_accel_mean_mps2 | 7.00 | 6.98 | **6.99** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 107.1 | 93.93 | **100.5** |
| side_flips_by_class.0_share_pct | 37.70 | 35.92 | **36.81** |
| side_flips_by_class.1_per_player_min | 28.24 | 33.85 | **31.04** |
| side_flips_by_class.1_share_pct | 4.90 | 5.89 | **5.40** |
| side_flips_by_class.2_per_player_min | 11.43 | 10.50 | **10.97** |
| side_flips_by_class.2_share_pct | 46.00 | 45.01 | **45.51** |
| side_flips_by_class.3_per_player_min | 9.48 | 10.23 | **9.86** |
| side_flips_by_class.3_share_pct | 11.40 | 13.17 | **12.29** |
| side_flips_cause.desired_per_player_min | 6.91 | 6.02 | **6.46** |
| side_flips_cause.filter_per_player_min | 9.02 | 8.68 | **8.85** |
| side_flips_cause.limiter_per_player_min | 0.73 | 0.89 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.72 | **0.72** |
| side_flips_per_player_min | 17.38 | 16.31 | **16.85** |
| side_flips_schmitt_per_player_min | 36.24 | 35.03 | **35.64** |
| side_flips_speed_ge3_per_player_min | 19.28 | 17.76 | **18.52** |
| side_flips_speed_lt3_per_player_min | 10.47 | 10.84 | **10.66** |
| speed_oscillation_pct | 3.58 | 3.59 | **3.59** |
| turn_rate_mean_deg_per_s | 87.28 | 85.16 | **86.22** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.20 | 11.58 | **11.89** |
| correction_vel_corrected_pct | 0.06 | 0.05 | **0.06** |
| correction_vel_max_mps | 14.40 | 13.41 | **13.91** |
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
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.07 | 0 | **0.03** |
| teammate.events_per_min | 0.13 | 0 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.17 | 0 | **0.08** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.11 | 10.11 | **10.11** |
| depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.13 | 43.85 | **43.49** |
| dual_chaser_pct_of_loose | 16.61 | 14.40 | **15.51** |
| dual_chaser_ticks_per_min | 370.4 | 321.3 | **345.8** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.08 | **0.08** |
| engagers3_ticks_per_min | 0.67 | 0.47 | **0.57** |
| mark_steal_per_defender_min | 0.08 | 0.09 | **0.09** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.67 | 24 | **22.83** |
| headers_clear | 1.67 | 1 | **1.33** |
| headers_pass | 18 | 21.67 | **19.83** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 4 | 3.33 | **3.67** |
| jumps_outfield | 57 | 54.33 | **55.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.69 | 36.11 | 31-46 |
| width_m | 44.36 | 37.82 | 35-48 |
| stretch_m | 18.80 (outside) | 16.40 (outside) | 7-16 |
| nearest_mate_mean_m | 11.86 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.01 | 5.89 | none published (in-possession mean near 9-10 m, estimate) |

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


# Before (r6-final) vs after

## 5v5 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 10.50 | 11.17 | +0.67 |
| aerial.headers_clear | 1.50 | 1 | -0.50 |
| aerial.headers_pass | 6.50 | 7 | +0.50 |
| aerial.headers_shot | 2.50 | 3.17 | +0.67 |
| aerial.jumps_gk | 8.83 | 8.50 | -0.33 |
| aerial.jumps_outfield | 24.33 | 25.33 | +1.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0.07 | +0.07 |
| collision.any.depth_mean_m | 0 | 0.07 | +0.07 |
| collision.any.events_per_min | 0 | 0.10 | +0.10 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0.03 | +0.03 |
| collision.any.ticks_per_min | 0 | 0.20 | +0.20 |
| collision.correction_vel_corrected_p50_mps | 0.39 | 0.34 | -0.05 |
| collision.correction_vel_corrected_p99_mps | 12.55 | 12.49 | -0.06 |
| collision.correction_vel_corrected_pct | 0.13 | 0.14 | +0.01 |
| collision.correction_vel_max_mps | 14.45 | 13.13 | -1.32 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.08 | -0.00 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.10 | +0.10 |
| collision.teammate.depth_max_m | 0 | 0.04 | +0.04 |
| collision.teammate.depth_mean_m | 0 | 0.04 | +0.04 |
| collision.teammate.events_per_min | 0 | 0.03 | +0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.02 | +0.02 |
| collision.teammate.ticks_per_min | 0 | 0.10 | +0.10 |
| collisions.depth.carrier_episode_mean_ticks | n/a | 5 | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 7.41 | +7.41 |
| collisions.depth.mean_cm | n/a | 11.05 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 1.66 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 1.66 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| contact.carrier_episodes_per_10min | 18.97 | 23.83 | +4.85 |
| contact.controlled_player_episodes_per_10min | 87.05 | 98.64 | +11.59 |
| contact.episodes_per_10min | 130.2 | 144.3 | +14.13 |
| contact.initiated_per_10min | 65.08 | 72.15 | +7.06 |
| contact.off_ball_episodes_per_10min | 92.22 | 96.64 | +4.42 |
| coord.cruise_over72_pct | 36.47 | 37.56 | +1.09 |
| coord.dual_chaser_pct_of_loose | 22.34 | 22.30 | -0.04 |
| coord.dual_chaser_ticks_per_min | 439.4 | 435.5 | -3.88 |
| coord.engagers3_pct_of_carrier_ticks | 0.10 | 0.69 | +0.60 |
| coord.engagers3_ticks_per_min | 0.85 | 5.75 | +4.90 |
| coord.mark_steal_per_defender_min | 0.13 | 0.20 | +0.07 |
| coord.max_simultaneous_chasers | 4.50 | 4.33 | -0.17 |
| def.interception_events_per_10min | 14.65 | 15.00 | +0.35 |
| def.interceptions_per_10min | 19.48 | 17.99 | -1.48 |
| def.tackle_attempts_per_10min | 35.45 | 40.99 | +5.54 |
| def.tackle_success_pct | 61.54 | 67.38 | +5.84 |
| def.tackles_won_per_10min | 22.13 | 27.83 | +5.69 |
| gk.catch_share_pct | 48.52 | 56.18 | +7.66 |
| gk.catches | 3.33 | 4.50 | +1.17 |
| gk.claims_non_save | 0.50 | 0.33 | -0.17 |
| gk.dive.count | 11.83 | 9.67 | -2.17 |
| gk.dive.down_max_ticks | 40.33 | 43.17 | +2.83 |
| gk.dive.down_mean_ticks | 13.77 | 20.41 | +6.64 |
| gk.dive.duration_max_ticks | 58.83 | 62.83 | +4.00 |
| gk.dive.duration_mean_ticks | 27.37 | 31.58 | +4.21 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 13.33 | 11.09 | -2.25 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 122.0 | 104.8 | -17.21 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 146.3 | 114.6 | -31.70 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 22.49 | 17.33 | -5.16 |
| gk.dive.live_ball_down_ticks | 169 | 132 | -37.00 |
| gk.dive.live_ball_down_ticks_per_10min | 168.8 | 132.0 | -36.85 |
| gk.dive.per_10min | 11.82 | 9.66 | -2.16 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 55.06 | 62.70 | +7.65 |
| gk.excursion_mean_s | 0.02 | 0.03 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 3.67 | 4.83 | +1.17 |
| gk.goals_conceded | 3.83 | 2.67 | -1.17 |
| gk.goals_conceded_gk_gt3m_off_line | 2.50 | 1.83 | -0.67 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.25 | 1.91 | -0.34 |
| gk.hands.hold_mean_s | 1.62 | 1.66 | +0.03 |
| gk.hands.holds | 3.50 | 4.50 | +1.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.76 | 2.64 | -0.11 |
| gk.line_dist_max_m | 5.33 | 5.32 | -0.01 |
| gk.line_dist_mean_m | 3.06 | 3.06 | +0.00 |
| gk.parries | 3.67 | 3 | -0.67 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.00 | 0.00 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 7.67 | 8 | +0.33 |
| gk.tips_over | 0.67 | 0.50 | -0.17 |
| match.fouls | 1.50 | 1.67 | +0.17 |
| match.goals | 3.83 | 2.67 | -1.17 |
| match.offsides | 0.17 | 0.67 | +0.50 |
| match.passes_completed_pct | 89.47 | 89.51 | +0.04 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 17.50 | 13.17 | -4.33 |
| match.shots_on_target | 8.50 | 8.33 | -0.17 |
| move.accel_from_pos_mean_mps2 | 14.56 | 14.47 | -0.09 |
| move.accel_gt10_pct | 49.58 | 49.10 | -0.48 |
| move.accel_mean_mps2 | 14.45 | 14.33 | -0.12 |
| move.class_time_pct.0 | 12.76 | 12.74 | -0.02 |
| move.class_time_pct.1 | 7.26 | 7.98 | +0.73 |
| move.class_time_pct.2 | 62.76 | 62.77 | +0.01 |
| move.class_time_pct.3 | 17.22 | 16.51 | -0.71 |
| move.dspeed_max_mps_per_tick | 6.37 | 6.24 | -0.13 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.11 | 5.13 | +0.02 |
| move.heading_change_pct.0_10 | 97.27 | 97.30 | +0.04 |
| move.heading_change_pct.10_45 | 2.73 | 2.69 | -0.04 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 15.69 | 15.80 | +0.11 |
| move.lateral_accel_mean_mps2 | 9.56 | 9.61 | +0.06 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 115.5 | 112.2 | -3.26 |
| move.side_flips_by_class.0_share_pct | 41.02 | 39.80 | -1.22 |
| move.side_flips_by_class.1_per_player_min | 33.00 | 37.09 | +4.09 |
| move.side_flips_by_class.1_share_pct | 6.70 | 8.25 | +1.55 |
| move.side_flips_by_class.2_per_player_min | 24.75 | 24.67 | -0.09 |
| move.side_flips_by_class.2_share_pct | 43.23 | 43.08 | -0.15 |
| move.side_flips_by_class.3_per_player_min | 18.88 | 19.21 | +0.34 |
| move.side_flips_by_class.3_share_pct | 9.06 | 8.87 | -0.19 |
| move.side_flips_cause.desired_per_player_min | 15.86 | 15.64 | -0.23 |
| move.side_flips_cause.filter_per_player_min | 15.97 | 16.10 | +0.13 |
| move.side_flips_cause.limiter_per_player_min | 1.82 | 1.78 | -0.04 |
| move.side_flips_cause.sampler_per_player_min | 2.27 | 2.41 | +0.14 |
| move.side_flips_per_player_min | 35.92 | 35.92 | +0.00 |
| move.side_flips_schmitt_per_player_min | 45.21 | 46.83 | +1.62 |
| move.side_flips_speed_ge3_per_player_min | 45.87 | 45.37 | -0.50 |
| move.side_flips_speed_lt3_per_player_min | 14.95 | 15.70 | +0.75 |
| move.speed_oscillation_pct | 5.92 | 5.88 | -0.04 |
| move.turn_rate_mean_deg_per_s | 121.5 | 121.2 | -0.36 |
| pass.attempts_per_10min | 194.8 | 197.6 | +2.85 |
| pass.clearances_per_10min | 3.83 | 4.17 | +0.34 |
| pass.completion.ground_pct | 93.67 | 94.21 | +0.54 |
| pass.completion.lofted_pct | 32.26 | 45.08 | +12.83 |
| pass.completion.switch_pct | 46.30 | 68.06 | +21.76 |
| pass.completion.through_pct | 90.98 | 88.90 | -2.08 |
| pass.completion_pct | 86.91 | 88.25 | +1.34 |
| pass.forward_share_pct | 52.25 | 54.69 | +2.44 |
| pass.ground_share_pct | 55.74 | 55.10 | -0.64 |
| pass.intercepted_pct | 10.10 | 9.10 | -1.00 |
| pass.lofted_share_pct | 9.57 | 8.28 | -1.30 |
| pass.mean_length_m | 11.41 | 11.55 | +0.14 |
| pass.restart_passes_per_10min | 14.81 | 13.83 | -0.99 |
| pass.switch_share_pct | 1.98 | 1.04 | -0.94 |
| pass.through_share_pct | 34.69 | 36.63 | +1.94 |
| press.closing_down_mean_s | 0.32 | 0.33 | +0.01 |
| press.closing_down_median_s | 0.08 | 0.07 | -0.01 |
| press.closing_down_unpressed_pct | 44.35 | 44.12 | -0.23 |
| press.pressure_share_pct | 31.14 | 32.36 | +1.21 |
| press.receptions_per_10min | 226.9 | 230.6 | +3.72 |
| punish.goal_pct_of_high_turnovers | 4.33 | 11.22 | +6.88 |
| punish.goals_within_10s_per_10min | 0.67 | 1.17 | +0.50 |
| punish.high_turnovers_won_per_10min | 12.48 | 13.16 | +0.68 |
| punish.shot_pct_of_high_turnovers | 44.41 | 42.73 | -1.68 |
| punish.shots_within_10s_per_10min | 5.83 | 4.83 | -0.99 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.67 | +0.17 |
| ref.fouls.challenge_per_10min | 1.50 | 1.17 | -0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.33 | +0.33 |
| ref.fouls.impeding_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.67 | +0.17 |
| ref.fouls_per_yellow | 2 | 3.50 | +1.50 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0 | -0.17 |
| ref.penalties_conceded | 0.17 | 0 | -0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | -0.00 |
| shape.attacking.anchor_dist_m.defender | 6.39 | 6.52 | +0.13 |
| shape.attacking.anchor_dist_m.forward | 13.10 | 13.45 | +0.35 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | +0.01 |
| shape.attacking.anchor_dist_m.midfielder | 15.58 | 15.18 | -0.40 |
| shape.attacking.anchor_dist_shape_m.defender | 6.76 | 6.62 | -0.14 |
| shape.attacking.anchor_dist_shape_m.forward | 9.57 | 9.63 | +0.07 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.41 | 10.17 | -0.24 |
| shape.attacking.bbox_area_m2 | 352.4 | 333.0 | -19.41 |
| shape.attacking.bbox_depth_m | 21.66 | 21.01 | -0.66 |
| shape.attacking.bbox_width_m | 15.93 | 15.46 | -0.47 |
| shape.attacking.length_m | 21.66 | 21.01 | -0.66 |
| shape.attacking.nearest_mate_mean_m | 10.88 | 10.52 | -0.36 |
| shape.attacking.nearest_mate_p10_m | 3.68 | 3.44 | -0.23 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.98 | 9.67 | -0.31 |
| shape.attacking.width_m | 15.93 | 15.46 | -0.47 |
| shape.defending.anchor_dist_m.defender | 6.85 | 6.97 | +0.12 |
| shape.defending.anchor_dist_m.forward | 16.21 | 15.42 | -0.79 |
| shape.defending.anchor_dist_m.goalkeeper | 1.38 | 1.34 | -0.03 |
| shape.defending.anchor_dist_m.midfielder | 14.10 | 14.00 | -0.10 |
| shape.defending.anchor_dist_shape_m.defender | 8.41 | 8.15 | -0.26 |
| shape.defending.anchor_dist_shape_m.forward | 9.81 | 9.89 | +0.08 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.88 | 9.19 | +0.31 |
| shape.defending.bbox_area_m2 | 272.6 | 271.3 | -1.27 |
| shape.defending.bbox_depth_m | 16.56 | 17.02 | +0.46 |
| shape.defending.bbox_width_m | 16.08 | 15.67 | -0.41 |
| shape.defending.length_m | 16.56 | 17.02 | +0.46 |
| shape.defending.line_x_std_m | 5.15 | 5.54 | +0.38 |
| shape.defending.line_x_variance_m2 | 45.33 | 51.06 | +5.73 |
| shape.defending.nearest_mate_mean_m | 9.69 | 9.63 | -0.07 |
| shape.defending.nearest_mate_p10_m | 3.99 | 3.66 | -0.33 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.63 | 68.30 | +1.68 |
| shape.defending.stretch_m | 8.57 | 8.59 | +0.02 |
| shape.defending.swarm2_pct | 0.54 | 2.01 | +1.48 |
| shape.defending.swarm3_pct | 0 | 0.06 | +0.06 |
| shape.defending.width_m | 16.08 | 15.67 | -0.41 |
| shot.count | 17.50 | 13.17 | -4.33 |
| shot.goals_per_shot | 0.20 | 0.21 | +0.01 |
| shot.mean_distance_m | 10.00 | 9.71 | -0.28 |
| shot.outside_box_pct | 12.74 | 20.30 | +7.56 |
| shot.penalties | 0.17 | 0 | -0.17 |
| shot.per_10min | 17.48 | 13.16 | -4.31 |
| shot.sot_pct | 46.32 | 60.86 | +14.54 |
| shot.xg | 3.78 | 2.90 | -0.88 |
| shot.xg_per_10min | 3.78 | 2.90 | -0.88 |
| shot.xg_per_shot | 0.21 | 0.22 | +0.01 |
| support.carrier_pct_of_open_play | 21.75 | 21.63 | -0.12 |
| support.cluster_pct | 5.58 | 5.86 | +0.28 |
| support.depth_m | 22.58 | 22.29 | -0.29 |
| support.forward_options_mean | 0.20 | 0.23 | +0.03 |
| support.nearest_option_dist_m | 12.50 | 12.30 | -0.20 |
| support.open_options_mean | 1.16 | 1.14 | -0.01 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.63 | 65.08 | -1.55 |
| support.passes_completed_tracked | 166.2 | 170 | +3.83 |
| support.release_pass_completed_pct | 73.53 | 68.27 | -5.25 |
| support.releases_per_10min | 20.80 | 22.49 | +1.69 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.66 | 5.17 | +2.50 |
| support.ticks_with_le1_option_pct | 61.72 | 63.11 | +1.39 |
| support.width_m | 15.22 | 14.89 | -0.32 |
| trans.count_per_10min | 38.45 | 41.82 | +3.37 |
| trans.counterpress_pct | 55.76 | 56.11 | +0.35 |
| trans.forward_recovery_speed_mps_0_5s | 6.36 | 6.34 | -0.02 |
| trans.forward_sprint_share_0_5s | 57.74 | 57.62 | -0.13 |
| trans.forward_sprint_share_0_5s_7mps | 46.40 | 46.74 | +0.34 |
| trans.forwards_staying_high_mean | 0.87 | 0.80 | -0.07 |
| trans.in_shape_at_turnover_pct | 57.06 | 60.75 | +3.70 |
| trans.mid_recovery_speed_mps_0_5s | 6.18 | 6.23 | +0.05 |
| trans.mid_sprint_share_0_5s | 55.70 | 56.89 | +1.19 |
| trans.mid_sprint_share_0_5s_7mps | 46.01 | 47.80 | +1.80 |
| trans.outfield_stamina_end_permille | 958.0 | 934.8 | -23.29 |
| trans.pct_outfield_behind_ball_at_3s | 65.70 | 65.37 | -0.33 |
| trans.pct_outfield_behind_ball_at_6s | 66.30 | 71.87 | +5.56 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.45 | 16.75 | +1.30 |
| trans.time_to_shape_s | 0.47 | 0.54 | +0.07 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.91 | 26.72 | -0.18 |
| trans.time_to_shape_static_s | 0.65 | 0.53 | -0.12 |

Final hashes identical to baseline: false

## 5v5 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 13.83 | 13.83 | +0.00 |
| aerial.headers_clear | 1.67 | 1.67 | +0.00 |
| aerial.headers_pass | 9.83 | 9.83 | +0.00 |
| aerial.headers_shot | 2.33 | 2.33 | +0.00 |
| aerial.jumps_gk | 9.17 | 9.17 | +0.00 |
| aerial.jumps_outfield | 29 | 29 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.any.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.any.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.13 | 0.13 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.34 | 0.34 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.39 | 12.39 | +0.00 |
| collision.correction_vel_corrected_pct | 0.13 | 0.13 | +0.00 |
| collision.correction_vel_max_mps | 13.30 | 13.30 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.07 | +0.00 |
| collision.opponent.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0.13 | 0.13 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 4 | 4 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.33 | 0.33 | +0.00 |
| collisions.depth.mean_cm | 0.78 | 0.78 | +0.00 |
| collisions.depth.onset_closing_speed_mean_mps | 6.28 | 6.28 | +0.00 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 6.28 | 6.28 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 18.83 | 18.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 89.33 | 89.33 | +0.00 |
| contact.episodes_per_10min | 132.3 | 132.3 | +0.00 |
| contact.initiated_per_10min | 66.16 | 66.16 | +0.00 |
| contact.off_ball_episodes_per_10min | 94.66 | 94.66 | +0.00 |
| coord.cruise_over72_pct | 36.46 | 36.46 | +0.00 |
| coord.dual_chaser_pct_of_loose | 22.35 | 22.35 | +0.00 |
| coord.dual_chaser_ticks_per_min | 426.2 | 426.2 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.01 | +0.00 |
| coord.engagers3_ticks_per_min | 0.12 | 0.12 | +0.00 |
| coord.mark_steal_per_defender_min | 0.30 | 0.30 | +0.00 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 21.83 | 21.83 | +0.00 |
| def.interceptions_per_10min | 22.17 | 22.17 | +0.00 |
| def.tackle_attempts_per_10min | 31.50 | 31.50 | +0.00 |
| def.tackle_success_pct | 51.56 | 51.56 | +0.00 |
| def.tackles_won_per_10min | 16.33 | 16.33 | +0.00 |
| gk.catch_share_pct | 43.92 | 43.92 | +0.00 |
| gk.catches | 4.83 | 4.83 | +0.00 |
| gk.claims_non_save | 0.83 | 0.83 | +0.00 |
| gk.dive.count | 11.83 | 11.83 | +0.00 |
| gk.dive.down_max_ticks | 40.67 | 40.67 | +0.00 |
| gk.dive.down_mean_ticks | 18.54 | 18.54 | +0.00 |
| gk.dive.duration_max_ticks | 58.17 | 58.17 | +0.00 |
| gk.dive.duration_mean_ticks | 28.31 | 28.31 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 11.01 | 11.01 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 125.8 | 125.8 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 148.3 | 148.3 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0.17 | 0.17 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 15.67 | 15.67 | +0.00 |
| gk.dive.live_ball_down_ticks | 164.2 | 164.2 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 164.2 | 164.2 | +0.00 |
| gk.dive.per_10min | 11.83 | 11.83 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 57.44 | 57.44 | +0.00 |
| gk.excursion_mean_s | 0.31 | 0.31 | +0.00 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | +0.00 |
| gk.gathers | 5.67 | 5.67 | +0.00 |
| gk.goals_conceded | 2.67 | 2.67 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.77 | 1.77 | +0.00 |
| gk.hands.hold_mean_s | 1.50 | 1.50 | +0.00 |
| gk.hands.holds | 5.17 | 5.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.47 | 2.47 | +0.00 |
| gk.line_dist_max_m | 6.34 | 6.34 | +0.00 |
| gk.line_dist_mean_m | 3.07 | 3.07 | +0.00 |
| gk.parries | 4.67 | 4.67 | +0.00 |
| gk.parry_central_rest_pct | 5.71 | 5.71 | +0.00 |
| gk.pct_outside_6yd | 0.05 | 0.05 | +0.00 |
| gk.pct_outside_box | 0.01 | 0.01 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 10.17 | 10.17 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 2.67 | 2.67 | +0.00 |
| match.offsides | 0.33 | 0.33 | +0.00 |
| match.passes_completed_pct | 86.34 | 86.34 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18.33 | 18.33 | +0.00 |
| match.shots_on_target | 9.50 | 9.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.81 | 13.81 | +0.00 |
| move.accel_gt10_pct | 46.60 | 46.60 | +0.00 |
| move.accel_mean_mps2 | 13.72 | 13.72 | +0.00 |
| move.class_time_pct.0 | 12.68 | 12.68 | +0.00 |
| move.class_time_pct.1 | 7.37 | 7.37 | +0.00 |
| move.class_time_pct.2 | 62.66 | 62.66 | +0.00 |
| move.class_time_pct.3 | 17.30 | 17.30 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.51 | 6.51 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.03 | 5.03 | +0.00 |
| move.heading_change_pct.0_10 | 97.37 | 97.37 | +0.00 |
| move.heading_change_pct.10_45 | 2.61 | 2.61 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 14.78 | 14.78 | +0.00 |
| move.lateral_accel_mean_mps2 | 9.15 | 9.15 | +0.00 |
| move.reversals_per_player_min | 0.02 | 0.02 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 109.7 | 109.7 | +0.00 |
| move.side_flips_by_class.0_share_pct | 41.54 | 41.54 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 34.31 | 34.31 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.51 | 7.51 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 22.66 | 22.66 | +0.00 |
| move.side_flips_by_class.2_share_pct | 42.37 | 42.37 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 16.62 | 16.62 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.58 | 8.58 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 15.17 | 15.17 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 14.61 | 14.61 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.67 | 1.67 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 2.06 | 2.06 | +0.00 |
| move.side_flips_per_player_min | 33.51 | 33.51 | +0.00 |
| move.side_flips_schmitt_per_player_min | 43.81 | 43.81 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 42.92 | 42.92 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 14.07 | 14.07 | +0.00 |
| move.speed_oscillation_pct | 5.67 | 5.67 | +0.00 |
| move.turn_rate_mean_deg_per_s | 116.8 | 116.8 | +0.00 |
| pass.attempts_per_10min | 181.0 | 181.0 | +0.00 |
| pass.clearances_per_10min | 5.17 | 5.17 | +0.00 |
| pass.completion.ground_pct | 93.57 | 93.57 | +0.00 |
| pass.completion.lofted_pct | 36.38 | 36.38 | +0.00 |
| pass.completion.switch_pct | 44.01 | 44.01 | +0.00 |
| pass.completion.through_pct | 88.67 | 88.67 | +0.00 |
| pass.completion_pct | 84.55 | 84.55 | +0.00 |
| pass.forward_share_pct | 54.82 | 54.82 | +0.00 |
| pass.ground_share_pct | 48.30 | 48.30 | +0.00 |
| pass.intercepted_pct | 12.29 | 12.29 | +0.00 |
| pass.lofted_share_pct | 12.61 | 12.61 | +0.00 |
| pass.mean_length_m | 12.05 | 12.05 | +0.00 |
| pass.restart_passes_per_10min | 11.17 | 11.17 | +0.00 |
| pass.switch_share_pct | 2.97 | 2.97 | +0.00 |
| pass.through_share_pct | 39.09 | 39.09 | +0.00 |
| press.closing_down_mean_s | 0.32 | 0.32 | +0.00 |
| press.closing_down_median_s | 0.08 | 0.08 | +0.00 |
| press.closing_down_unpressed_pct | 39.85 | 39.85 | +0.00 |
| press.pressure_share_pct | 35.60 | 35.60 | +0.00 |
| press.receptions_per_10min | 206.0 | 206.0 | +0.00 |
| punish.goal_pct_of_high_turnovers | 9.90 | 9.90 | +0.00 |
| punish.goals_within_10s_per_10min | 1.17 | 1.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 11.50 | 11.50 | +0.00 |
| punish.shot_pct_of_high_turnovers | 38.05 | 38.05 | +0.00 |
| punish.shots_within_10s_per_10min | 4.83 | 4.83 | +0.00 |
| ref.advantages_played | 0.67 | 0.67 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.07 | 6.07 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.73 | 12.73 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.04 | 16.04 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.28 | 6.28 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 8.84 | 8.84 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.85 | 10.85 | +0.00 |
| shape.attacking.bbox_area_m2 | 372.5 | 372.5 | +0.00 |
| shape.attacking.bbox_depth_m | 22.22 | 22.22 | +0.00 |
| shape.attacking.bbox_width_m | 16.50 | 16.50 | +0.00 |
| shape.attacking.length_m | 22.22 | 22.22 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.22 | 11.22 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 3.89 | 3.89 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.26 | 10.26 | +0.00 |
| shape.attacking.width_m | 16.50 | 16.50 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.83 | 6.83 | +0.00 |
| shape.defending.anchor_dist_m.forward | 16.01 | 16.01 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 15.17 | 15.17 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.15 | 8.15 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.72 | 9.72 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.84 | 9.84 | +0.00 |
| shape.defending.bbox_area_m2 | 279.8 | 279.8 | +0.00 |
| shape.defending.bbox_depth_m | 16.90 | 16.90 | +0.00 |
| shape.defending.bbox_width_m | 16.11 | 16.11 | +0.00 |
| shape.defending.length_m | 16.90 | 16.90 | +0.00 |
| shape.defending.line_x_std_m | 5.39 | 5.39 | +0.00 |
| shape.defending.line_x_variance_m2 | 47.88 | 47.88 | +0.00 |
| shape.defending.nearest_mate_mean_m | 9.79 | 9.79 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.04 | 4.04 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.62 | 66.62 | +0.00 |
| shape.defending.stretch_m | 8.68 | 8.68 | +0.00 |
| shape.defending.swarm2_pct | 0.52 | 0.52 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.11 | 16.11 | +0.00 |
| shot.count | 18.33 | 18.33 | +0.00 |
| shot.goals_per_shot | 0.14 | 0.14 | +0.00 |
| shot.mean_distance_m | 10.07 | 10.07 | +0.00 |
| shot.outside_box_pct | 23.88 | 23.88 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 18.33 | 18.33 | +0.00 |
| shot.sot_pct | 51.32 | 51.32 | +0.00 |
| shot.xg | 3.99 | 3.99 | +0.00 |
| shot.xg_per_10min | 3.99 | 3.99 | +0.00 |
| shot.xg_per_shot | 0.22 | 0.22 | +0.00 |
| support.carrier_pct_of_open_play | 22.15 | 22.15 | +0.00 |
| support.cluster_pct | 3.78 | 3.78 | +0.00 |
| support.depth_m | 23.32 | 23.32 | +0.00 |
| support.forward_options_mean | 0.22 | 0.22 | +0.00 |
| support.nearest_option_dist_m | 12.63 | 12.63 | +0.00 |
| support.open_options_mean | 1.12 | 1.12 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 59.43 | 59.43 | +0.00 |
| support.passes_completed_tracked | 148.5 | 148.5 | +0.00 |
| support.release_pass_completed_pct | 71.82 | 71.82 | +0.00 |
| support.releases_per_10min | 20.17 | 20.17 | +0.00 |
| support.run_abandon_per_10min | 0.17 | 0.17 | +0.00 |
| support.runs_in_behind_per_10min | 4.67 | 4.67 | +0.00 |
| support.ticks_with_le1_option_pct | 63.00 | 63.00 | +0.00 |
| support.width_m | 15.93 | 15.93 | +0.00 |
| trans.count_per_10min | 38.83 | 38.83 | +0.00 |
| trans.counterpress_pct | 52.79 | 52.79 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.49 | 6.49 | +0.00 |
| trans.forward_sprint_share_0_5s | 59.85 | 59.85 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 48.30 | 48.30 | +0.00 |
| trans.forwards_staying_high_mean | 0.69 | 0.69 | +0.00 |
| trans.in_shape_at_turnover_pct | 52.82 | 52.82 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.42 | 6.42 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.47 | 60.47 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.76 | 50.76 | +0.00 |
| trans.outfield_stamina_end_permille | 965.5 | 965.5 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 65.32 | 65.32 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 70.20 | 70.20 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.25 | 15.25 | +0.00 |
| trans.time_to_shape_s | 0.74 | 0.74 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.61 | 26.61 | +0.00 |
| trans.time_to_shape_static_s | 0.80 | 0.80 | +0.00 |

Final hashes identical to baseline: true

## 11v11 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 22.50 | 22.50 | +0.00 |
| aerial.headers_clear | 1.50 | 1.50 | +0.00 |
| aerial.headers_pass | 19.67 | 19.67 | +0.00 |
| aerial.headers_shot | 1.33 | 1.33 | +0.00 |
| aerial.jumps_gk | 2.67 | 2.67 | +0.00 |
| aerial.jumps_outfield | 53.67 | 53.67 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.28 | 12.28 | +0.00 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 13.05 | 13.05 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 0 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 12.83 | 12.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 96.50 | 96.50 | +0.00 |
| contact.episodes_per_10min | 133.3 | 133.3 | +0.00 |
| contact.initiated_per_10min | 66.67 | 66.67 | +0.00 |
| contact.off_ball_episodes_per_10min | 107.7 | 107.7 | +0.00 |
| coord.cruise_over72_pct | 45.54 | 45.54 | +0.00 |
| coord.dual_chaser_pct_of_loose | 17.36 | 17.36 | +0.00 |
| coord.dual_chaser_ticks_per_min | 389.7 | 389.7 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.08 | 0.08 | +0.00 |
| coord.engagers3_ticks_per_min | 0.53 | 0.53 | +0.00 |
| coord.mark_steal_per_defender_min | 0.23 | 0.23 | +0.00 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 31.17 | 31.17 | +0.00 |
| def.interceptions_per_10min | 37.17 | 37.17 | +0.00 |
| def.tackle_attempts_per_10min | 19.67 | 19.67 | +0.00 |
| def.tackle_success_pct | 55.22 | 55.22 | +0.00 |
| def.tackles_won_per_10min | 10.83 | 10.83 | +0.00 |
| gk.catch_share_pct | 26.94 | 26.94 | +0.00 |
| gk.catches | 0.83 | 0.83 | +0.00 |
| gk.claims_non_save | 0.33 | 0.33 | +0.00 |
| gk.dive.count | 4.17 | 4.17 | +0.00 |
| gk.dive.down_max_ticks | 29 | 29 | +0.00 |
| gk.dive.down_mean_ticks | 14.59 | 14.59 | +0.00 |
| gk.dive.duration_max_ticks | 42.33 | 42.33 | +0.00 |
| gk.dive.duration_mean_ticks | 25.27 | 25.27 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 8.75 | 8.75 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 46.67 | 46.67 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 62.33 | 62.33 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 11.17 | 11.17 | +0.00 |
| gk.dive.live_ball_down_ticks | 73.50 | 73.50 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 73.50 | 73.50 | +0.00 |
| gk.dive.per_10min | 4.17 | 4.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 47.12 | 47.12 | +0.00 |
| gk.excursion_mean_s | 0.97 | 0.97 | +0.00 |
| gk.excursions_gt1s_per_10min | 2.17 | 2.17 | +0.00 |
| gk.gathers | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.06 | 1.06 | +0.00 |
| gk.hands.hold_mean_s | 1.08 | 1.08 | +0.00 |
| gk.hands.holds | 1.17 | 1.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.20 | 3.20 | +0.00 |
| gk.line_dist_max_m | 8.04 | 8.04 | +0.00 |
| gk.line_dist_mean_m | 4.59 | 4.59 | +0.00 |
| gk.parries | 2.17 | 2.17 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.84 | 0.84 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 5.17 | 5.17 | +0.00 |
| gk.rush_per_10min | 5.17 | 5.17 | +0.00 |
| gk.saves | 3.67 | 3.67 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 1.17 | 1.17 | +0.00 |
| match.offsides | 0 | 0 | +0.00 |
| match.passes_completed_pct | 77.55 | 77.55 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 7.83 | 7.83 | +0.00 |
| match.shots_on_target | 3.50 | 3.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 11.19 | 11.19 | +0.00 |
| move.accel_gt10_pct | 41.80 | 41.80 | +0.00 |
| move.accel_mean_mps2 | 11.16 | 11.16 | +0.00 |
| move.class_time_pct.0 | 6.22 | 6.22 | +0.00 |
| move.class_time_pct.1 | 2.95 | 2.95 | +0.00 |
| move.class_time_pct.2 | 70.71 | 70.71 | +0.00 |
| move.class_time_pct.3 | 20.11 | 20.11 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.43 | 6.43 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.07 | +0.00 |
| move.heading_change_pct.0_10 | 98.59 | 98.59 | +0.00 |
| move.heading_change_pct.10_45 | 1.40 | 1.40 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.71 | 6.71 | +0.00 |
| move.lateral_accel_mean_mps2 | 7.07 | 7.07 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 101.3 | 101.3 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.62 | 35.62 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 34.23 | 34.23 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.75 | 5.75 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 11.50 | 11.50 | +0.00 |
| move.side_flips_by_class.2_share_pct | 46.15 | 46.15 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 10.95 | 10.95 | +0.00 |
| move.side_flips_by_class.3_share_pct | 12.48 | 12.48 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 6.60 | 6.60 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 9.45 | 9.45 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.82 | 0.82 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.77 | 0.77 | +0.00 |
| move.side_flips_per_player_min | 17.65 | 17.65 | +0.00 |
| move.side_flips_schmitt_per_player_min | 36.25 | 36.25 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 19.33 | 19.33 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 11.00 | 11.00 | +0.00 |
| move.speed_oscillation_pct | 3.64 | 3.64 | +0.00 |
| move.turn_rate_mean_deg_per_s | 86.24 | 86.24 | +0.00 |
| pass.attempts_per_10min | 163.3 | 163.3 | +0.00 |
| pass.clearances_per_10min | 7.50 | 7.50 | +0.00 |
| pass.completion.ground_pct | 92.22 | 92.22 | +0.00 |
| pass.completion.lofted_pct | 27.81 | 27.81 | +0.00 |
| pass.completion.switch_pct | 75 | 75 | +0.00 |
| pass.completion.through_pct | 86.94 | 86.94 | +0.00 |
| pass.completion_pct | 74.21 | 74.21 | +0.00 |
| pass.forward_share_pct | 62.54 | 62.54 | +0.00 |
| pass.ground_share_pct | 39.47 | 39.47 | +0.00 |
| pass.intercepted_pct | 22.92 | 22.92 | +0.00 |
| pass.lofted_share_pct | 24.97 | 24.97 | +0.00 |
| pass.mean_length_m | 15.44 | 15.44 | +0.00 |
| pass.restart_passes_per_10min | 6.17 | 6.17 | +0.00 |
| pass.switch_share_pct | 0.29 | 0.29 | +0.00 |
| pass.through_share_pct | 35.55 | 35.55 | +0.00 |
| press.closing_down_mean_s | 0.28 | 0.28 | +0.00 |
| press.closing_down_median_s | 0.01 | 0.01 | +0.00 |
| press.closing_down_unpressed_pct | 49.79 | 49.79 | +0.00 |
| press.pressure_share_pct | 32.62 | 32.62 | +0.00 |
| press.receptions_per_10min | 184.5 | 184.5 | +0.00 |
| punish.goal_pct_of_high_turnovers | 2.30 | 2.30 | +0.00 |
| punish.goals_within_10s_per_10min | 0.33 | 0.33 | +0.00 |
| punish.high_turnovers_won_per_10min | 14.33 | 14.33 | +0.00 |
| punish.shot_pct_of_high_turnovers | 24.66 | 24.66 | +0.00 |
| punish.shots_within_10s_per_10min | 3.67 | 3.67 | +0.00 |
| ref.advantages_played | 0.17 | 0.17 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.36 | 19.36 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 24.31 | 24.31 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.22 | 2.22 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.38 | 16.38 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 15.46 | 15.46 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 19.00 | 19.00 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.65 | 9.65 | +0.00 |
| shape.attacking.bbox_area_m2 | 1799.9 | 1799.9 | +0.00 |
| shape.attacking.bbox_depth_m | 39.73 | 39.73 | +0.00 |
| shape.attacking.bbox_width_m | 44.10 | 44.10 | +0.00 |
| shape.attacking.length_m | 39.73 | 39.73 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.74 | 11.74 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.80 | 5.80 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.64 | 18.64 | +0.00 |
| shape.attacking.width_m | 44.10 | 44.10 | +0.00 |
| shape.defending.anchor_dist_m.defender | 18.13 | 18.13 | +0.00 |
| shape.defending.anchor_dist_m.forward | 26.55 | 26.55 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.45 | 2.45 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 16.91 | 16.91 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 16.14 | 16.14 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 19.45 | 19.45 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.78 | 9.78 | +0.00 |
| shape.defending.bbox_area_m2 | 1462.6 | 1462.6 | +0.00 |
| shape.defending.bbox_depth_m | 36.61 | 36.61 | +0.00 |
| shape.defending.bbox_width_m | 38.29 | 38.29 | +0.00 |
| shape.defending.length_m | 36.61 | 36.61 | +0.00 |
| shape.defending.line_x_std_m | 5.39 | 5.39 | +0.00 |
| shape.defending.line_x_variance_m2 | 50.91 | 50.91 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.63 | 10.63 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.75 | 5.75 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.43 | 70.43 | +0.00 |
| shape.defending.stretch_m | 16.63 | 16.63 | +0.00 |
| shape.defending.swarm2_pct | 0.37 | 0.37 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.29 | 38.29 | +0.00 |
| shot.count | 7.83 | 7.83 | +0.00 |
| shot.goals_per_shot | 0.15 | 0.15 | +0.00 |
| shot.mean_distance_m | 11.10 | 11.10 | +0.00 |
| shot.outside_box_pct | 1.67 | 1.67 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 7.83 | 7.83 | +0.00 |
| shot.sot_pct | 45 | 45 | +0.00 |
| shot.xg | 1.64 | 1.64 | +0.00 |
| shot.xg_per_10min | 1.64 | 1.64 | +0.00 |
| shot.xg_per_shot | 0.21 | 0.21 | +0.00 |
| support.carrier_pct_of_open_play | 18.61 | 18.61 | +0.00 |
| support.cluster_pct | 4.66 | 4.66 | +0.00 |
| support.depth_m | 38.55 | 38.55 | +0.00 |
| support.forward_options_mean | 0.55 | 0.55 | +0.00 |
| support.nearest_option_dist_m | 13.20 | 13.20 | +0.00 |
| support.open_options_mean | 3.19 | 3.19 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 61.66 | 61.66 | +0.00 |
| support.passes_completed_tracked | 123.7 | 123.7 | +0.00 |
| support.release_pass_completed_pct | 42.50 | 42.50 | +0.00 |
| support.releases_per_10min | 4.50 | 4.50 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.17 | 1.17 | +0.00 |
| support.ticks_with_le1_option_pct | 29.36 | 29.36 | +0.00 |
| support.width_m | 43.29 | 43.29 | +0.00 |
| trans.count_per_10min | 36.17 | 36.17 | +0.00 |
| trans.counterpress_pct | 62.53 | 62.53 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.10 | 7.10 | +0.00 |
| trans.forward_sprint_share_0_5s | 66.77 | 66.77 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 59.66 | 59.66 | +0.00 |
| trans.forwards_staying_high_mean | 1.56 | 1.56 | +0.00 |
| trans.in_shape_at_turnover_pct | 55.89 | 55.89 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.52 | 6.52 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.03 | 60.03 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.20 | 50.20 | +0.00 |
| trans.outfield_stamina_end_permille | 897.0 | 897.0 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 72.12 | 72.12 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 74.85 | 74.85 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 9.57 | 9.57 | +0.00 |
| trans.time_to_shape_s | 0.99 | 0.99 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 24.85 | 24.85 | +0.00 |
| trans.time_to_shape_static_s | 0.66 | 0.66 | +0.00 |

Final hashes identical to baseline: true

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 12 | 10.83 | -1.17 |
| aerial.headers_clear | 2 | 1.67 | -0.33 |
| aerial.headers_pass | 8 | 7.17 | -0.83 |
| aerial.headers_shot | 2 | 2 | +0.00 |
| aerial.jumps_gk | 6.17 | 5.67 | -0.50 |
| aerial.jumps_outfield | 25.50 | 22.67 | -2.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.15 | 0.15 | -0.00 |
| collision.any.depth_mean_m | 0.15 | 0.15 | -0.00 |
| collision.any.events_per_min | 0.07 | 0.07 | -0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.07 | -0.00 |
| collision.any.ticks_per_min | 0.07 | 0.07 | -0.00 |
| collision.correction_vel_corrected_p50_mps | 0.49 | 0.33 | -0.16 |
| collision.correction_vel_corrected_p99_mps | 12.57 | 13.07 | +0.50 |
| collision.correction_vel_corrected_pct | 0.11 | 0.13 | +0.02 |
| collision.correction_vel_max_mps | 13.37 | 14.17 | +0.80 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.07 | -0.01 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.07 | 0.07 | -0.00 |
| collision.teammate.depth_mean_m | 0.07 | 0.07 | -0.00 |
| collision.teammate.events_per_min | 0.03 | 0.03 | -0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | -0.00 |
| collision.teammate.ticks_per_min | 0.03 | 0.03 | -0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 14.67 | 14.67 | -0.00 |
| collisions.depth.mean_cm | 22.00 | 22.00 | -0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0.66 | -0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.67 | 0.66 | -0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0.66 | -0.00 |
| contact.carrier_episodes_per_10min | 19.30 | 23.30 | +4.00 |
| contact.controlled_player_episodes_per_10min | 84.04 | 91.84 | +7.80 |
| contact.episodes_per_10min | 123.1 | 134.8 | +11.63 |
| contact.initiated_per_10min | 61.57 | 67.39 | +5.82 |
| contact.off_ball_episodes_per_10min | 84.54 | 88.18 | +3.64 |
| coord.cruise_over72_pct | 37.65 | 36.67 | -0.98 |
| coord.dual_chaser_pct_of_loose | 21.25 | 22.65 | +1.40 |
| coord.dual_chaser_ticks_per_min | 420.9 | 443.3 | +22.42 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.48 | +0.48 |
| coord.engagers3_ticks_per_min | 0 | 3.91 | +3.91 |
| coord.mark_steal_per_defender_min | 0.24 | 0.18 | -0.05 |
| coord.max_simultaneous_chasers | 4.33 | 4.50 | +0.17 |
| def.interception_events_per_10min | 16.14 | 18.47 | +2.33 |
| def.interceptions_per_10min | 19.47 | 20.30 | +0.83 |
| def.tackle_attempts_per_10min | 33.29 | 37.60 | +4.32 |
| def.tackle_success_pct | 60.37 | 62.76 | +2.39 |
| def.tackles_won_per_10min | 20.31 | 23.80 | +3.49 |
| gk.catch_share_pct | 47.11 | 34.47 | -12.64 |
| gk.catches | 4.33 | 2 | -2.33 |
| gk.claims_non_save | 1.33 | 1.33 | +0.00 |
| gk.dive.count | 10.17 | 8.17 | -2.00 |
| gk.dive.down_max_ticks | 38.17 | 34.17 | -4.00 |
| gk.dive.down_mean_ticks | 19.83 | 16.83 | -3.00 |
| gk.dive.duration_max_ticks | 51.83 | 45 | -6.83 |
| gk.dive.duration_mean_ticks | 27.38 | 25.70 | -1.68 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 14.94 | 19.95 | +5.01 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 107.0 | 85.86 | -21.15 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 116.2 | 97.84 | -18.34 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 1.99 | 0 | -1.99 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 18.97 | 20.13 | +1.16 |
| gk.dive.live_ball_down_ticks | 137.3 | 118.2 | -19.17 |
| gk.dive.live_ball_down_ticks_per_10min | 137.1 | 118.0 | -19.17 |
| gk.dive.per_10min | 10.15 | 8.15 | -2.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 57.58 | 55.82 | -1.76 |
| gk.excursion_mean_s | 0.16 | 0.12 | -0.03 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 5.67 | 3.33 | -2.33 |
| gk.goals_conceded | 2.33 | 4.33 | +2.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.17 | 2 | +0.83 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.82 | 1.86 | +0.04 |
| gk.hands.hold_mean_s | 1.46 | 1.27 | -0.19 |
| gk.hands.holds | 4.83 | 2.50 | -2.33 |
| gk.line_dist_at_conceded_shot_mean_m | 3.02 | 2.90 | -0.12 |
| gk.line_dist_max_m | 5.57 | 5.50 | -0.07 |
| gk.line_dist_mean_m | 3.07 | 3.10 | +0.02 |
| gk.parries | 5 | 4 | -1.00 |
| gk.parry_central_rest_pct | 1.85 | 0 | -1.85 |
| gk.pct_outside_6yd | 0.03 | 0.03 | +0.01 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.33 | +0.33 |
| gk.rush_count | 0.33 | 0.50 | +0.17 |
| gk.rush_per_10min | 0.33 | 0.50 | +0.17 |
| gk.saves | 9.67 | 6.17 | -3.50 |
| gk.tips_over | 0.33 | 0.17 | -0.17 |
| human.contact.forward_kept_mean | 0.94 | 0.94 | -0.01 |
| human.contact.heading_dev_mean_deg | 5.03 | 5.06 | +0.02 |
| human.contact.heading_dev_p95_deg | 26.50 | 27.12 | +0.62 |
| human.contact.reversal_ticks | 0 | 0 | +0.00 |
| human.contact.ticks_per_10min | 648.4 | 710.7 | +62.35 |
| human.contact_stumbles_per_10min | 0 | 0 | +0.00 |
| human.stumble_mean_ticks | 0 | 0 | +0.00 |
| human.stumbles_per_10min | 0 | 0 | +0.00 |
| match.fouls | 0.83 | 1.67 | +0.83 |
| match.goals | 2.33 | 4.33 | +2.00 |
| match.offsides | 0.50 | 0.83 | +0.33 |
| match.passes_completed_pct | 87.87 | 88.77 | +0.91 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 16.33 | 15 | -1.33 |
| match.shots_on_target | 10.67 | 9 | -1.67 |
| move.accel_from_pos_mean_mps2 | 14.44 | 14.71 | +0.27 |
| move.accel_gt10_pct | 48.97 | 50.11 | +1.13 |
| move.accel_mean_mps2 | 14.33 | 14.59 | +0.26 |
| move.class_time_pct.0 | 12.76 | 12.62 | -0.14 |
| move.class_time_pct.1 | 7.34 | 8.03 | +0.69 |
| move.class_time_pct.2 | 63.49 | 62.98 | -0.50 |
| move.class_time_pct.3 | 16.42 | 16.36 | -0.05 |
| move.dspeed_max_mps_per_tick | 6.70 | 6.46 | -0.23 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.10 | 5.19 | +0.09 |
| move.heading_change_pct.0_10 | 97.26 | 97.21 | -0.05 |
| move.heading_change_pct.10_45 | 2.73 | 2.78 | +0.05 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 15.84 | 16.91 | +1.07 |
| move.lateral_accel_mean_mps2 | 9.48 | 9.79 | +0.31 |
| move.reversals_per_player_min | 0.01 | 0.01 | -0.01 |
| move.side_flips_by_class.0_per_player_min | 117.3 | 121.6 | +4.26 |
| move.side_flips_by_class.0_share_pct | 41.84 | 41.03 | -0.80 |
| move.side_flips_by_class.1_per_player_min | 33.75 | 37.16 | +3.41 |
| move.side_flips_by_class.1_share_pct | 6.93 | 8.00 | +1.07 |
| move.side_flips_by_class.2_per_player_min | 24.47 | 25.49 | +1.02 |
| move.side_flips_by_class.2_share_pct | 43.44 | 43.00 | -0.44 |
| move.side_flips_by_class.3_per_player_min | 16.85 | 18.10 | +1.25 |
| move.side_flips_by_class.3_share_pct | 7.79 | 7.97 | +0.18 |
| move.side_flips_cause.desired_per_player_min | 16.46 | 16.92 | +0.46 |
| move.side_flips_cause.filter_per_player_min | 15.56 | 16.24 | +0.68 |
| move.side_flips_cause.limiter_per_player_min | 1.54 | 1.69 | +0.15 |
| move.side_flips_cause.sampler_per_player_min | 2.21 | 2.54 | +0.34 |
| move.side_flips_per_player_min | 35.75 | 37.39 | +1.63 |
| move.side_flips_schmitt_per_player_min | 44.97 | 46.73 | +1.75 |
| move.side_flips_speed_ge3_per_player_min | 45.85 | 47.95 | +2.10 |
| move.side_flips_speed_lt3_per_player_min | 14.39 | 14.94 | +0.55 |
| move.speed_oscillation_pct | 5.88 | 5.90 | +0.02 |
| move.turn_rate_mean_deg_per_s | 120.8 | 124.0 | +3.23 |
| pass.attempts_per_10min | 197.1 | 207.3 | +10.26 |
| pass.clearances_per_10min | 4.49 | 3.66 | -0.84 |
| pass.completion.ground_pct | 93.55 | 95.38 | +1.82 |
| pass.completion.lofted_pct | 39.31 | 41.38 | +2.06 |
| pass.completion.switch_pct | 51.59 | 59.72 | +8.13 |
| pass.completion.through_pct | 89.35 | 86.76 | -2.58 |
| pass.completion_pct | 86.69 | 87.40 | +0.71 |
| pass.forward_share_pct | 53.39 | 52.08 | -1.30 |
| pass.ground_share_pct | 55.82 | 56.31 | +0.50 |
| pass.intercepted_pct | 9.88 | 9.92 | +0.04 |
| pass.lofted_share_pct | 9.85 | 9.34 | -0.51 |
| pass.mean_length_m | 11.67 | 11.17 | -0.50 |
| pass.restart_passes_per_10min | 11.98 | 13.64 | +1.65 |
| pass.switch_share_pct | 1.77 | 1.60 | -0.18 |
| pass.through_share_pct | 34.33 | 34.35 | +0.02 |
| press.closing_down_mean_s | 0.32 | 0.31 | -0.01 |
| press.closing_down_median_s | 0.09 | 0.06 | -0.04 |
| press.closing_down_unpressed_pct | 43.34 | 45.40 | +2.06 |
| press.pressure_share_pct | 33.10 | 31.28 | -1.82 |
| press.receptions_per_10min | 225.7 | 240.8 | +15.07 |
| punish.goal_pct_of_high_turnovers | 10.88 | 9.17 | -1.71 |
| punish.goals_within_10s_per_10min | 1.50 | 1.17 | -0.33 |
| punish.high_turnovers_won_per_10min | 13.81 | 12.81 | -1.00 |
| punish.shot_pct_of_high_turnovers | 49.98 | 34.55 | -15.43 |
| punish.shots_within_10s_per_10min | 7.99 | 4.49 | -3.50 |
| ref.advantages_played | 0.17 | 1 | +0.83 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.83 | 1.67 | +0.83 |
| ref.fouls.challenge_per_10min | 0.50 | 1.33 | +0.83 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.33 | 0 | -0.33 |
| ref.fouls.impeding_per_10min | 0 | 0.33 | +0.33 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.83 | 1.66 | +0.83 |
| ref.fouls_per_yellow | n/a | 2 | n/a |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.33 | +0.33 |
| ref.penalties_conceded | 0 | 0.33 | +0.33 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0.17 | +0.17 |
| ref.yellow_cards_per_10min | 0 | 0.17 | +0.17 |
| shape.attacking.anchor_dist_m.defender | 6.36 | 6.01 | -0.35 |
| shape.attacking.anchor_dist_m.forward | 13.40 | 13.23 | -0.17 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.13 | -0.02 |
| shape.attacking.anchor_dist_m.midfielder | 15.70 | 15.24 | -0.46 |
| shape.attacking.anchor_dist_shape_m.defender | 6.69 | 6.49 | -0.21 |
| shape.attacking.anchor_dist_shape_m.forward | 9.47 | 9.54 | +0.07 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.55 | 10.22 | -0.33 |
| shape.attacking.bbox_area_m2 | 352.8 | 333.2 | -19.58 |
| shape.attacking.bbox_depth_m | 21.44 | 21.29 | -0.15 |
| shape.attacking.bbox_width_m | 16.01 | 15.34 | -0.68 |
| shape.attacking.length_m | 21.44 | 21.29 | -0.15 |
| shape.attacking.nearest_mate_mean_m | 10.84 | 10.58 | -0.26 |
| shape.attacking.nearest_mate_p10_m | 3.71 | 3.60 | -0.11 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.93 | 9.71 | -0.23 |
| shape.attacking.width_m | 16.01 | 15.34 | -0.68 |
| shape.defending.anchor_dist_m.defender | 6.89 | 6.52 | -0.37 |
| shape.defending.anchor_dist_m.forward | 15.64 | 15.66 | +0.02 |
| shape.defending.anchor_dist_m.goalkeeper | 1.36 | 1.32 | -0.03 |
| shape.defending.anchor_dist_m.midfielder | 14.48 | 13.77 | -0.70 |
| shape.defending.anchor_dist_shape_m.defender | 8.16 | 8.17 | +0.01 |
| shape.defending.anchor_dist_shape_m.forward | 9.80 | 9.88 | +0.08 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.37 | 8.81 | -0.56 |
| shape.defending.bbox_area_m2 | 274.4 | 270.2 | -4.24 |
| shape.defending.bbox_depth_m | 17.09 | 16.48 | -0.61 |
| shape.defending.bbox_width_m | 15.79 | 15.95 | +0.16 |
| shape.defending.length_m | 17.09 | 16.48 | -0.61 |
| shape.defending.line_x_std_m | 5.52 | 5.24 | -0.28 |
| shape.defending.line_x_variance_m2 | 50.50 | 45.44 | -5.06 |
| shape.defending.nearest_mate_mean_m | 9.72 | 9.63 | -0.09 |
| shape.defending.nearest_mate_p10_m | 4.09 | 3.68 | -0.41 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.51 | 68.24 | +0.73 |
| shape.defending.stretch_m | 8.63 | 8.49 | -0.14 |
| shape.defending.swarm2_pct | 0.84 | 1.45 | +0.61 |
| shape.defending.swarm3_pct | 0 | 0.02 | +0.02 |
| shape.defending.width_m | 15.79 | 15.95 | +0.16 |
| shot.count | 16.33 | 15 | -1.33 |
| shot.goals_per_shot | 0.14 | 0.28 | +0.14 |
| shot.mean_distance_m | 9.61 | 10.11 | +0.50 |
| shot.outside_box_pct | 18.93 | 20.09 | +1.16 |
| shot.penalties | 0 | 0.33 | +0.33 |
| shot.per_10min | 16.31 | 14.97 | -1.34 |
| shot.sot_pct | 63.14 | 62.55 | -0.59 |
| shot.xg | 3.66 | 3.33 | -0.33 |
| shot.xg_per_10min | 3.66 | 3.33 | -0.33 |
| shot.xg_per_shot | 0.22 | 0.22 | -0.01 |
| support.carrier_pct_of_open_play | 21.31 | 22.23 | +0.92 |
| support.cluster_pct | 4.21 | 5.32 | +1.12 |
| support.depth_m | 22.72 | 22.52 | -0.20 |
| support.forward_options_mean | 0.23 | 0.22 | -0.01 |
| support.nearest_option_dist_m | 12.29 | 12.27 | -0.02 |
| support.open_options_mean | 1.09 | 1.14 | +0.05 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 62.32 | 65.12 | +2.80 |
| support.passes_completed_tracked | 166.2 | 178.2 | +12.00 |
| support.release_pass_completed_pct | 73.32 | 66.82 | -6.50 |
| support.releases_per_10min | 18.14 | 21.96 | +3.82 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 3.99 | 3.66 | -0.33 |
| support.ticks_with_le1_option_pct | 64.98 | 63.16 | -1.82 |
| support.width_m | 15.17 | 14.96 | -0.22 |
| trans.count_per_10min | 40.28 | 40.77 | +0.49 |
| trans.counterpress_pct | 57.06 | 59.28 | +2.21 |
| trans.forward_recovery_speed_mps_0_5s | 6.38 | 6.42 | +0.05 |
| trans.forward_sprint_share_0_5s | 58.11 | 58.97 | +0.86 |
| trans.forward_sprint_share_0_5s_7mps | 46.82 | 47.67 | +0.85 |
| trans.forwards_staying_high_mean | 0.79 | 0.65 | -0.14 |
| trans.in_shape_at_turnover_pct | 54.39 | 54.46 | +0.07 |
| trans.mid_recovery_speed_mps_0_5s | 6.32 | 6.25 | -0.08 |
| trans.mid_sprint_share_0_5s | 58.69 | 56.75 | -1.95 |
| trans.mid_sprint_share_0_5s_7mps | 49.47 | 47.65 | -1.82 |
| trans.outfield_stamina_end_permille | 945.5 | 928.6 | -16.92 |
| trans.pct_outfield_behind_ball_at_3s | 65.89 | 67.56 | +1.67 |
| trans.pct_outfield_behind_ball_at_6s | 64.22 | 72.52 | +8.30 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.60 | 16.99 | +3.39 |
| trans.time_to_shape_s | 0.68 | 0.68 | -0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.66 | 26.46 | -0.20 |
| trans.time_to_shape_static_s | 0.69 | 0.83 | +0.14 |

Final hashes identical to baseline: false

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 24.50 | 22.83 | -1.67 |
| aerial.headers_clear | 0.67 | 1.33 | +0.67 |
| aerial.headers_pass | 22 | 19.83 | -2.17 |
| aerial.headers_shot | 1.83 | 1.67 | -0.17 |
| aerial.jumps_gk | 1.50 | 3.67 | +2.17 |
| aerial.jumps_outfield | 59.50 | 55.67 | -3.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.15 | 0.15 | -0.00 |
| collision.any.depth_mean_m | 0.07 | 0.07 | -0.00 |
| collision.any.events_per_min | 0.17 | 0.13 | -0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.13 | 0.17 | +0.03 |
| collision.any.ticks_per_min | 0.33 | 0.20 | -0.13 |
| collision.correction_vel_corrected_p50_mps | 0.34 | 0.32 | -0.02 |
| collision.correction_vel_corrected_p99_mps | 12.35 | 11.89 | -0.46 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | -0.00 |
| collision.correction_vel_max_mps | 13.05 | 13.91 | +0.85 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | -0.00 |
| collision.opponent.depth_max_m | 0.00 | 0 | -0.00 |
| collision.opponent.depth_mean_m | 0.00 | 0 | -0.00 |
| collision.opponent.events_per_min | 0.03 | 0 | -0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0.13 | 0 | -0.13 |
| collision.teammate.depth_max_m | 0.07 | 0.07 | -0.00 |
| collision.teammate.depth_mean_m | 0.03 | 0.03 | -0.00 |
| collision.teammate.events_per_min | 0.07 | 0.07 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.07 | 0.08 | +0.02 |
| collision.teammate.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 4 | n/a | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 15.00 | 14.67 | -0.33 |
| collisions.depth.mean_cm | 7.10 | 10.11 | +3.01 |
| collisions.depth.onset_closing_speed_mean_mps | 6.46 | n/a | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 6.46 | n/a | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 1 | 1 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | +0.00 |
| contact.carrier_episodes_per_10min | 14.50 | 14.17 | -0.33 |
| contact.controlled_player_episodes_per_10min | 98.17 | 96.67 | -1.50 |
| contact.episodes_per_10min | 141 | 135 | -6.00 |
| contact.initiated_per_10min | 70.50 | 67.50 | -3.00 |
| contact.off_ball_episodes_per_10min | 112 | 106.7 | -5.33 |
| coord.cruise_over72_pct | 44.51 | 43.49 | -1.02 |
| coord.dual_chaser_pct_of_loose | 16.77 | 15.51 | -1.27 |
| coord.dual_chaser_ticks_per_min | 385.7 | 345.8 | -39.87 |
| coord.engagers3_pct_of_carrier_ticks | 0.04 | 0.08 | +0.04 |
| coord.engagers3_ticks_per_min | 0.23 | 0.57 | +0.33 |
| coord.mark_steal_per_defender_min | 0.16 | 0.09 | -0.07 |
| coord.max_simultaneous_chasers | 4 | 3.67 | -0.33 |
| def.interception_events_per_10min | 30.83 | 28.33 | -2.50 |
| def.interceptions_per_10min | 35.50 | 33.33 | -2.17 |
| def.tackle_attempts_per_10min | 19.83 | 18.67 | -1.17 |
| def.tackle_success_pct | 59.67 | 60.77 | +1.11 |
| def.tackles_won_per_10min | 11.83 | 11.50 | -0.33 |
| gk.catch_share_pct | 62.26 | 51.67 | -10.60 |
| gk.catches | 1.50 | 2 | +0.50 |
| gk.claims_non_save | 0.33 | 0 | -0.33 |
| gk.dive.count | 2.67 | 4.67 | +2.00 |
| gk.dive.down_max_ticks | 24.67 | 31.17 | +6.50 |
| gk.dive.down_mean_ticks | 24.00 | 22.29 | -1.72 |
| gk.dive.duration_max_ticks | 33 | 41 | +8.00 |
| gk.dive.duration_mean_ticks | 33.22 | 33.60 | +0.38 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.17 | +0.17 |
| gk.dive.in_goal_scored_pct | 16.67 | 11.11 | -5.56 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 29.33 | 47 | +17.67 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 31 | 51.83 | +20.83 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 2.50 | 2 | -0.50 |
| gk.dive.live_ball_down_ticks | 33.50 | 53.83 | +20.33 |
| gk.dive.live_ball_down_ticks_per_10min | 33.50 | 53.83 | +20.33 |
| gk.dive.per_10min | 2.67 | 4.67 | +2.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 67.41 | 67.89 | +0.48 |
| gk.excursion_mean_s | 1.10 | 1.09 | -0.01 |
| gk.excursions_gt1s_per_10min | 2.67 | 2 | -0.67 |
| gk.gathers | 1.83 | 2 | +0.17 |
| gk.goals_conceded | 0.50 | 1.33 | +0.83 |
| gk.goals_conceded_gk_gt3m_off_line | 0.33 | 0.83 | +0.50 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.25 | 1.40 | +0.15 |
| gk.hands.hold_mean_s | 1.17 | 1.45 | +0.28 |
| gk.hands.holds | 1.50 | 2 | +0.50 |
| gk.line_dist_at_conceded_shot_mean_m | 0.68 | 2.46 | +1.78 |
| gk.line_dist_max_m | 7.81 | 7.83 | +0.03 |
| gk.line_dist_mean_m | 4.60 | 4.58 | -0.02 |
| gk.parries | 2 | 1.67 | -0.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.89 | 0.75 | -0.15 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 4.33 | 4.17 | -0.17 |
| gk.rush_per_10min | 4.33 | 4.17 | -0.17 |
| gk.saves | 3.50 | 3.83 | +0.33 |
| gk.tips_over | 0 | 0.17 | +0.17 |
| human.contact.forward_kept_mean | 0.93 | 0.93 | +0.00 |
| human.contact.heading_dev_mean_deg | 5.79 | 5.71 | -0.07 |
| human.contact.heading_dev_p95_deg | 30.23 | 27.94 | -2.28 |
| human.contact.reversal_ticks | 0 | 0 | +0.00 |
| human.contact.ticks_per_10min | 770.3 | 894.7 | +124.33 |
| human.contact_stumbles_per_10min | 0 | 0 | +0.00 |
| human.stumble_mean_ticks | 0 | 0 | +0.00 |
| human.stumbles_per_10min | 0 | 0 | +0.00 |
| match.fouls | 0.83 | 1.83 | +1.00 |
| match.goals | 0.50 | 1.33 | +0.83 |
| match.offsides | 0.50 | 0.33 | -0.17 |
| match.passes_completed_pct | 78.70 | 79.51 | +0.82 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 6 | 7 | +1.00 |
| match.shots_on_target | 3.67 | 3.67 | +0.00 |
| move.accel_from_pos_mean_mps2 | 11.20 | 11.10 | -0.10 |
| move.accel_gt10_pct | 41.67 | 41.40 | -0.27 |
| move.accel_mean_mps2 | 11.16 | 11.06 | -0.10 |
| move.class_time_pct.0 | 6.31 | 6.18 | -0.13 |
| move.class_time_pct.1 | 2.84 | 2.92 | +0.08 |
| move.class_time_pct.2 | 70.23 | 69.93 | -0.30 |
| move.class_time_pct.3 | 20.62 | 20.97 | +0.35 |
| move.dspeed_max_mps_per_tick | 6.90 | 6.75 | -0.16 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.05 | 4.05 | -0.00 |
| move.heading_change_pct.0_10 | 98.60 | 98.63 | +0.03 |
| move.heading_change_pct.10_45 | 1.40 | 1.36 | -0.03 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.88 | 6.48 | -0.40 |
| move.lateral_accel_mean_mps2 | 7.03 | 6.99 | -0.04 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 102.9 | 100.5 | -2.42 |
| move.side_flips_by_class.0_share_pct | 36.87 | 36.81 | -0.06 |
| move.side_flips_by_class.1_per_player_min | 34.20 | 31.04 | -3.16 |
| move.side_flips_by_class.1_share_pct | 5.54 | 5.40 | -0.14 |
| move.side_flips_by_class.2_per_player_min | 11.40 | 10.97 | -0.43 |
| move.side_flips_by_class.2_share_pct | 45.39 | 45.51 | +0.12 |
| move.side_flips_by_class.3_per_player_min | 10.43 | 9.86 | -0.57 |
| move.side_flips_by_class.3_share_pct | 12.21 | 12.29 | +0.08 |
| move.side_flips_cause.desired_per_player_min | 6.84 | 6.46 | -0.37 |
| move.side_flips_cause.filter_per_player_min | 9.19 | 8.85 | -0.34 |
| move.side_flips_cause.limiter_per_player_min | 0.83 | 0.81 | -0.02 |
| move.side_flips_cause.sampler_per_player_min | 0.77 | 0.72 | -0.05 |
| move.side_flips_per_player_min | 17.62 | 16.85 | -0.78 |
| move.side_flips_schmitt_per_player_min | 36.71 | 35.64 | -1.07 |
| move.side_flips_speed_ge3_per_player_min | 19.28 | 18.52 | -0.76 |
| move.side_flips_speed_lt3_per_player_min | 11.28 | 10.66 | -0.63 |
| move.speed_oscillation_pct | 3.67 | 3.59 | -0.08 |
| move.turn_rate_mean_deg_per_s | 86.61 | 86.22 | -0.38 |
| pass.attempts_per_10min | 161.3 | 159.2 | -2.17 |
| pass.clearances_per_10min | 6.83 | 5.83 | -1.00 |
| pass.completion.ground_pct | 91.48 | 93.67 | +2.20 |
| pass.completion.lofted_pct | 33.78 | 27.92 | -5.86 |
| pass.completion.switch_pct | 75 | 41.67 | -33.33 |
| pass.completion.through_pct | 90.02 | 90.38 | +0.36 |
| pass.completion_pct | 75.13 | 76.19 | +1.06 |
| pass.forward_share_pct | 62.58 | 62.84 | +0.27 |
| pass.ground_share_pct | 37.71 | 37.59 | -0.11 |
| pass.intercepted_pct | 22.06 | 20.96 | -1.10 |
| pass.lofted_share_pct | 27.26 | 25.08 | -2.18 |
| pass.mean_length_m | 15.88 | 15.77 | -0.11 |
| pass.restart_passes_per_10min | 4.83 | 6.83 | +2.00 |
| pass.switch_share_pct | 0.30 | 0.61 | +0.31 |
| pass.through_share_pct | 35.03 | 37.32 | +2.29 |
| press.closing_down_mean_s | 0.31 | 0.33 | +0.02 |
| press.closing_down_median_s | 0.01 | 0.03 | +0.01 |
| press.closing_down_unpressed_pct | 50.36 | 51.25 | +0.89 |
| press.pressure_share_pct | 29.43 | 28.31 | -1.12 |
| press.receptions_per_10min | 178.8 | 177.5 | -1.33 |
| punish.goal_pct_of_high_turnovers | 1.11 | 3.76 | +2.65 |
| punish.goals_within_10s_per_10min | 0.17 | 0.33 | +0.17 |
| punish.high_turnovers_won_per_10min | 13.67 | 11.67 | -2.00 |
| punish.shot_pct_of_high_turnovers | 21.63 | 27.81 | +6.19 |
| punish.shots_within_10s_per_10min | 3 | 2.67 | -0.33 |
| ref.advantages_played | 0.50 | 0.67 | +0.17 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.83 | 1.83 | +1.00 |
| ref.fouls.challenge_per_10min | 0.50 | 1.17 | +0.67 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.impeding_per_10min | 0.33 | 0.50 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.83 | 1.83 | +1.00 |
| ref.fouls_per_yellow | 2 | 2 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.17 | -0.17 |
| ref.yellow_cards_per_10min | 0.33 | 0.17 | -0.17 |
| shape.attacking.anchor_dist_m.defender | 18.60 | 18.79 | +0.19 |
| shape.attacking.anchor_dist_m.forward | 22.37 | 23.88 | +1.51 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.02 | 15.87 | -0.15 |
| shape.attacking.anchor_dist_shape_m.defender | 14.60 | 14.31 | -0.28 |
| shape.attacking.anchor_dist_shape_m.forward | 17.08 | 18.35 | +1.27 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.63 | 8.70 | -0.93 |
| shape.attacking.bbox_area_m2 | 1808.7 | 1813.5 | +4.82 |
| shape.attacking.bbox_depth_m | 39.62 | 39.69 | +0.07 |
| shape.attacking.bbox_width_m | 44.40 | 44.36 | -0.05 |
| shape.attacking.length_m | 39.62 | 39.69 | +0.07 |
| shape.attacking.nearest_mate_mean_m | 11.80 | 11.86 | +0.06 |
| shape.attacking.nearest_mate_p10_m | 5.83 | 6.01 | +0.18 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.76 | 18.80 | +0.04 |
| shape.attacking.width_m | 44.40 | 44.36 | -0.05 |
| shape.defending.anchor_dist_m.defender | 17.21 | 17.34 | +0.13 |
| shape.defending.anchor_dist_m.forward | 24.87 | 26.97 | +2.10 |
| shape.defending.anchor_dist_m.goalkeeper | 2.49 | 2.47 | -0.02 |
| shape.defending.anchor_dist_m.midfielder | 16.35 | 16.55 | +0.20 |
| shape.defending.anchor_dist_shape_m.defender | 15.30 | 15.30 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 17.73 | 19.35 | +1.62 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.39 | 8.61 | -0.78 |
| shape.defending.bbox_area_m2 | 1434.6 | 1425.1 | -9.54 |
| shape.defending.bbox_depth_m | 36.13 | 36.11 | -0.02 |
| shape.defending.bbox_width_m | 38.12 | 37.82 | -0.30 |
| shape.defending.length_m | 36.13 | 36.11 | -0.02 |
| shape.defending.line_x_std_m | 5.18 | 5.09 | -0.09 |
| shape.defending.line_x_variance_m2 | 47.04 | 46.85 | -0.19 |
| shape.defending.nearest_mate_mean_m | 10.56 | 10.52 | -0.04 |
| shape.defending.nearest_mate_p10_m | 5.85 | 5.89 | +0.04 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.57 | 71.81 | +0.24 |
| shape.defending.stretch_m | 16.45 | 16.40 | -0.06 |
| shape.defending.swarm2_pct | 0.36 | 0.34 | -0.02 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.12 | 37.82 | -0.30 |
| shot.count | 6 | 7 | +1.00 |
| shot.goals_per_shot | 0.06 | 0.17 | +0.11 |
| shot.mean_distance_m | 16.00 | 14.21 | -1.79 |
| shot.outside_box_pct | 0 | 0 | +0.00 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 6 | 7 | +1.00 |
| shot.sot_pct | 51.35 | 53.33 | +1.99 |
| shot.xg | 0.88 | 1.24 | +0.36 |
| shot.xg_per_10min | 0.88 | 1.24 | +0.36 |
| shot.xg_per_shot | 0.12 | 0.16 | +0.04 |
| support.carrier_pct_of_open_play | 17.76 | 18.49 | +0.73 |
| support.cluster_pct | 5.45 | 3.43 | -2.03 |
| support.depth_m | 38.15 | 38.36 | +0.20 |
| support.forward_options_mean | 0.56 | 0.55 | -0.01 |
| support.nearest_option_dist_m | 13.05 | 13.14 | +0.09 |
| support.open_options_mean | 3.36 | 3.41 | +0.05 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 61.75 | 64.70 | +2.95 |
| support.passes_completed_tracked | 121.7 | 122.5 | +0.83 |
| support.release_pass_completed_pct | 41.67 | 50 | +8.33 |
| support.releases_per_10min | 2 | 2.83 | +0.83 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 1 | 1 | +0.00 |
| support.ticks_with_le1_option_pct | 25.48 | 24.74 | -0.74 |
| support.width_m | 43.68 | 44.20 | +0.53 |
| trans.count_per_10min | 32.67 | 30.33 | -2.33 |
| trans.counterpress_pct | 58.04 | 59.40 | +1.35 |
| trans.forward_recovery_speed_mps_0_5s | 7.12 | 7.10 | -0.01 |
| trans.forward_sprint_share_0_5s | 66.71 | 66.52 | -0.19 |
| trans.forward_sprint_share_0_5s_7mps | 59.12 | 59.16 | +0.04 |
| trans.forwards_staying_high_mean | 1.58 | 1.52 | -0.06 |
| trans.in_shape_at_turnover_pct | 56.30 | 59.00 | +2.70 |
| trans.mid_recovery_speed_mps_0_5s | 6.51 | 6.49 | -0.01 |
| trans.mid_sprint_share_0_5s | 60.08 | 59.65 | -0.42 |
| trans.mid_sprint_share_0_5s_7mps | 50.36 | 50.27 | -0.09 |
| trans.outfield_stamina_end_permille | 899.2 | 904.7 | +5.47 |
| trans.pct_outfield_behind_ball_at_3s | 73.65 | 71.84 | -1.81 |
| trans.pct_outfield_behind_ball_at_6s | 74.38 | 77.09 | +2.71 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 9.77 | 10.35 | +0.58 |
| trans.time_to_shape_s | 0.96 | 1.01 | +0.05 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 20.13 | 23.34 | +3.21 |
| trans.time_to_shape_static_s | 0.68 | 0.82 | +0.14 |

Final hashes identical to baseline: false


