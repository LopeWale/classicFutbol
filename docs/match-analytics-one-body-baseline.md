# Match analytics

Preset: `baseline`

## Human-path parity: 11v11 professional, auto-piloted side vs CPU side (10 min; configs 11v11_autopilot-professional_vs_professional_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 8 | 9 | **0.89** | 0.89 | n/a |
| match.shots_on_target | 6 | 5.67 | **1.06** | 1.06 | n/a |
| match.goals | 3 | 2.33 | **1.29** | 1.29 | n/a |
| shot.xg | 1.50 | 1.64 | **0.91** | 0.91 | n/a |
| match.possession_pct | 59.71 | 40.29 | **1.48** | 1.48 | n/a |
| def.tackles_won_per_10min | 14.00 | 8.00 | **1.75** | 1.75 | n/a |
| def.interceptions_per_10min | 32.00 | 28.66 | **1.12** | 1.12 | n/a |
| contact.initiated_per_10min | 138.6 | 66.66 | **2.08** | 2.08 | n/a |
| contact.carrier_episodes_per_10min | 14.00 | 81.32 | **0.17** | 0.17 | n/a |
| contact.controlled_player_episodes_per_10min | 167.3 | 161.0 | **1.04** | 1.04 | n/a |

## Human-path parity: 5v5 world_class, auto-piloted side vs CPU side (10 min; configs 5v5_autopilot-world_class_vs_world_class_10min_3x1)

Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.

| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |
|---|---:|---:|---:|---:|---:|
| match.shots | 9 | 22.33 | **0.40** | 0.40 | n/a |
| match.shots_on_target | 6.67 | 12.67 | **0.53** | 0.53 | n/a |
| match.goals | 3.33 | 9.67 | **0.34** | 0.34 | n/a |
| shot.xg | 2.17 | 8.01 | **0.27** | 0.27 | n/a |
| match.possession_pct | 58.24 | 41.76 | **1.39** | 1.39 | n/a |
| def.tackles_won_per_10min | 39.67 | 28 | **1.42** | 1.42 | n/a |
| def.interceptions_per_10min | 24.33 | 31 | **0.78** | 0.78 | n/a |
| contact.initiated_per_10min | 238 | 58.67 | **4.06** | 4.06 | n/a |
| contact.carrier_episodes_per_10min | 23.67 | 181.3 | **0.13** | 0.13 | n/a |
| contact.controlled_player_episodes_per_10min | 265 | 265.7 | **1.00** | 1.00 | n/a |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 12.33 **high** / 20.67 **high** | 44.96 / 55.52 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 84.40 / 86.59 |
| 5v5_professional_vs_professional_10min_3x1 | 18.67 **high** / 16 **high** | 41.09 / 53.62 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 85.43 / 80.75 |
| 11v11_professional_vs_professional_10min_3x1 | 6.67 / 7 | 39.26 **low** / 49.44 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 76.97 **low** / 76.32 **low** |
| 5v5_autopilot-world_class_vs_world_class_10min_3x1 | 9 / 22.33 **high** | 79.17 **high** / 57.45 **high** | 1 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 76.88 **low** / 81.07 |
| 11v11_autopilot-professional_vs_professional_10min_3x1 | 8 **high** / 9 **high** | 79.55 **high** / 62.38 **high** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 75.09 **low** / 69.46 **low** |

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a7a7bdbc74be821e` | 2-3 |
| 2 | `64e1a7612196ae83` | 0-1 |
| 3 | `4b3341e0d6219c2d` | 2-0 |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.55, shots_total = 33, ticks_simulated = 37686

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 86.07 | 88.71 | **87.39** |
| possession_pct | 48.48 | 51.52 | **50** |
| shots | 12.33 | 20.67 | **16.50** |
| shots_on_target | 5.67 | 11.33 | **8.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 20.67 | **16.50** |
| goals_per_shot | 0.13 | 0.07 | **0.10** |
| mean_distance_m | 10.67 | 10.12 | **10.40** |
| outside_box_pct | 23.25 | 16.55 | **19.90** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.33 | 20.67 | **16.50** |
| sot_pct | 44.96 | 55.52 | **50.24** |
| xg | 2.36 | 4.19 | **3.28** |
| xg_per_10min | 2.36 | 4.19 | **3.28** |
| xg_per_shot | 0.19 | 0.20 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 192 | 199.7 | **195.8** |
| clearances_per_10min | 4.33 | 3.67 | **4** |
| completion.ground_pct | 91.95 | 94.09 | **93.02** |
| completion.lofted_pct | 34.54 | 34.30 | **34.42** |
| completion.switch_pct | 44.44 | 17.78 | **31.11** |
| completion.through_pct | 87.61 | 89.29 | **88.45** |
| completion_pct | 84.40 | 86.59 | **85.50** |
| forward_share_pct | 59.56 | 53.93 | **56.74** |
| ground_share_pct | 54.28 | 54.30 | **54.29** |
| intercepted_pct | 11.95 | 10.40 | **11.17** |
| lofted_share_pct | 10.40 | 9.69 | **10.05** |
| mean_length_m | 12.57 | 11.97 | **12.27** |
| restart_passes_per_10min | 10.67 | 11.67 | **11.17** |
| switch_share_pct | 3.08 | 3.38 | **3.23** |
| through_share_pct | 35.33 | 36.00 | **35.66** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.33 | 19 | **17.17** |
| interceptions_per_10min | 20.67 | 23 | **21.83** |
| tackle_attempts_per_10min | 30 | 28.33 | **29.17** |
| tackle_success_pct | 64.44 | 67.21 | **65.82** |
| tackles_won_per_10min | 19.33 | 18.67 | **19** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.24 | 0.25 | **0.24** |
| closing_down_median_s | 0.04 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 46.29 | 48.19 | **47.24** |
| pressure_share_pct | 33.18 | 29.46 | **31.32** |
| receptions_per_10min | 229.3 | 211 | **220.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.36 | 7.41 | **6.89** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 12.33 | 14.33 | **13.33** |
| shot_pct_of_high_turnovers | 37.12 | 51.63 | **44.38** |
| shots_within_10s_per_10min | 4.67 | 8 | **6.33** |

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
| carrier_episodes_per_10min | 20 | 22 | **21** |
| controlled_player_episodes_per_10min | 92 | 95 | **93.50** |
| episodes_per_10min | 123.7 | 123.7 | **123.7** |
| initiated_per_10min | 63 | 60.67 | **61.83** |
| off_ball_episodes_per_10min | 81.67 | 81.67 | **81.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 47.37 | 61.38 | **54.37** |
| catches | 6.67 | 2.67 | **4.67** |
| claims_non_save | 2.67 | 0.33 | **1.50** |
| dive.count | 13.33 | 6.67 | **10** |
| dive.down_max_ticks | 39 | 30.33 | **34.67** |
| dive.down_mean_ticks | 17.59 | 15 | **16.29** |
| dive.duration_max_ticks | 55.33 | 48.33 | **51.83** |
| dive.duration_mean_ticks | 30.52 | 29.02 | **29.77** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 7.78 | 8.33 | **8.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 156.3 | 85.67 | **121** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 180 | 95 | **137.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.33 | 15 | **17.17** |
| dive.live_ball_down_ticks | 199.3 | 110 | **154.7** |
| dive.live_ball_down_ticks_per_10min | 199.3 | 110 | **154.7** |
| dive.per_10min | 13.33 | 6.67 | **10** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.08 | 56.94 | **59.01** |
| excursion_mean_s | 0.38 | 0.08 | **0.23** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 9.33 | 3 | **6.17** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 1.51 | **1.71** |
| hands.hold_mean_s | 1.30 | 1.34 | **1.32** |
| hands.holds | 7.67 | 2.67 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.26 | 1.94 | **2.10** |
| line_dist_max_m | 5.53 | 5.38 | **5.46** |
| line_dist_mean_m | 3.02 | 3.08 | **3.05** |
| parries | 6.33 | 2.67 | **4.50** |
| parry_central_rest_pct | 0 | 12.50 | **6.25** |
| pct_outside_6yd | 0.06 | 0.01 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 14 | 5.67 | **9.83** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.14 | 6.09 | **6.12** |
| attacking.anchor_dist_m.forward | 13.21 | 12.97 | **13.09** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.12 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.49 | 18.24 | **16.87** |
| attacking.anchor_dist_shape_m.defender | 6.41 | 6.74 | **6.57** |
| attacking.anchor_dist_shape_m.forward | 8.77 | 9.13 | **8.95** |
| attacking.anchor_dist_shape_m.midfielder | 9.85 | 13.18 | **11.51** |
| attacking.bbox_area_m2 | 381.1 | 378.4 | **379.8** |
| attacking.bbox_depth_m | 22.20 | 22.75 | **22.48** |
| attacking.bbox_width_m | 16.75 | 16.28 | **16.52** |
| attacking.length_m | 22.20 | 22.75 | **22.48** |
| attacking.nearest_mate_mean_m | 11.35 | 11.20 | **11.28** |
| attacking.nearest_mate_p10_m | 4.23 | 3.93 | **4.08** |
| attacking.pct_of_open_play | 50.14 | 49.86 | **50** |
| attacking.stretch_m | 10.30 | 10.38 | **10.34** |
| attacking.width_m | 16.75 | 16.28 | **16.52** |
| defending.anchor_dist_m.defender | 6.90 | 7.00 | **6.95** |
| defending.anchor_dist_m.forward | 17.09 | 15.62 | **16.35** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.35 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.09 | 16.06 | **15.07** |
| defending.anchor_dist_shape_m.defender | 8.40 | 8.05 | **8.22** |
| defending.anchor_dist_shape_m.forward | 9.90 | 9.70 | **9.80** |
| defending.anchor_dist_shape_m.midfielder | 8.43 | 10.88 | **9.66** |
| defending.bbox_area_m2 | 262.1 | 300.0 | **281.0** |
| defending.bbox_depth_m | 16.14 | 18.03 | **17.09** |
| defending.bbox_width_m | 15.71 | 16.05 | **15.88** |
| defending.length_m | 16.14 | 18.03 | **17.09** |
| defending.line_x_std_m | 4.88 | 5.85 | **5.37** |
| defending.line_x_variance_m2 | 40.20 | 55.74 | **47.97** |
| defending.nearest_mate_mean_m | 9.48 | 9.98 | **9.73** |
| defending.nearest_mate_p10_m | 4.04 | 4.07 | **4.06** |
| defending.pct_of_open_play | 49.86 | 50.14 | **50** |
| defending.pct_outfield_behind_ball | 64.65 | 67.48 | **66.06** |
| defending.stretch_m | 8.35 | 8.96 | **8.65** |
| defending.swarm2_pct | 0.74 | 0.69 | **0.71** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.71 | 16.05 | **15.88** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39 | 38.67 | **38.83** |
| counterpress_pct | 59.44 | 57.19 | **58.32** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.41 | **6.36** |
| forward_sprint_share_0_5s | 55.97 | 58.72 | **57.34** |
| forward_sprint_share_0_5s_7mps | 45.84 | 48.01 | **46.93** |
| forwards_staying_high_mean | 0.85 | 0.68 | **0.76** |
| in_shape_at_turnover_pct | 45.91 | 56.37 | **51.14** |
| mid_recovery_speed_mps_0_5s | 6.29 | 6.33 | **6.31** |
| mid_sprint_share_0_5s | 59.34 | 59.09 | **59.22** |
| mid_sprint_share_0_5s_7mps | 48.92 | 49.41 | **49.16** |
| outfield_stamina_end_permille | 906.6 | 919.4 | **913** |
| pct_outfield_behind_ball_at_3s | 69.51 | 64.94 | **67.22** |
| pct_outfield_behind_ball_at_6s | 56.58 | 74.95 | **65.76** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.60 | 13.13 | **13.36** |
| time_to_shape_s | 0.69 | 0.57 | **0.63** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.16 | 24.89 | **26.53** |
| time_to_shape_static_s | 0.84 | 0.51 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.55 | 21.00 | **19.78** |
| cluster_pct | 3.28 | 3.27 | **3.27** |
| depth_m | 23.53 | 23.92 | **23.73** |
| forward_options_mean | 0.27 | 0.20 | **0.24** |
| nearest_option_dist_m | 12.65 | 12.43 | **12.54** |
| open_options_mean | 1.18 | 1.13 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.01 | 63.29 | **63.15** |
| passes_completed_tracked | 153.7 | 169.3 | **161.5** |
| release_pass_completed_pct | 61.96 | 69.91 | **65.93** |
| releases_per_10min | 24 | 25 | **24.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 6 | **4.67** |
| ticks_with_le1_option_pct | 60.42 | 63.48 | **61.95** |
| width_m | 16.24 | 15.87 | **16.05** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.38 | 14.40 | **14.39** |
| accel_gt10_pct | 49.27 | 48.70 | **48.98** |
| accel_mean_mps2 | 14.29 | 14.30 | **14.29** |
| class_time_pct.0 | 12.67 | 12.72 | **12.69** |
| class_time_pct.1 | 7.44 | 7.22 | **7.33** |
| class_time_pct.2 | 63.14 | 63.19 | **63.17** |
| class_time_pct.3 | 16.75 | 16.87 | **16.81** |
| dspeed_max_mps_per_tick | 6.52 | 6.79 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 5.14 | 5.12 | **5.13** |
| heading_change_pct.0_10 | 97.25 | 97.26 | **97.26** |
| heading_change_pct.10_45 | 2.74 | 2.72 | **2.73** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 15.77 | 16.15 | **15.96** |
| lateral_accel_mean_mps2 | 9.41 | 9.55 | **9.48** |
| reversals_per_player_min | 0.01 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 121.3 | 129.1 | **125.2** |
| side_flips_by_class.0_share_pct | 42.87 | 43.87 | **43.37** |
| side_flips_by_class.1_per_player_min | 39.25 | 38.45 | **38.85** |
| side_flips_by_class.1_share_pct | 8.12 | 7.43 | **7.78** |
| side_flips_by_class.2_per_player_min | 23.63 | 24.03 | **23.83** |
| side_flips_by_class.2_share_pct | 41.51 | 40.56 | **41.04** |
| side_flips_by_class.3_per_player_min | 16.14 | 18.04 | **17.09** |
| side_flips_by_class.3_share_pct | 7.50 | 8.14 | **7.82** |
| side_flips_cause.desired_per_player_min | 16.99 | 17.72 | **17.35** |
| side_flips_cause.filter_per_player_min | 15.24 | 15.82 | **15.53** |
| side_flips_cause.limiter_per_player_min | 1.47 | 1.70 | **1.58** |
| side_flips_cause.sampler_per_player_min | 2.19 | 2.18 | **2.19** |
| side_flips_per_player_min | 35.89 | 37.42 | **36.66** |
| side_flips_schmitt_per_player_min | 43.75 | 44.73 | **44.24** |
| side_flips_speed_ge3_per_player_min | 45.86 | 48.73 | **47.30** |
| side_flips_speed_lt3_per_player_min | 14.71 | 14.21 | **14.46** |
| speed_oscillation_pct | 5.90 | 5.96 | **5.93** |
| turn_rate_mean_deg_per_s | 121.5 | 120.7 | **121.1** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 12.15 | 12.89 | **12.52** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 14.31 | 13.61 | **13.96** |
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
| cruise_over72_pct | 37.53 | 35.62 | **36.58** |
| dual_chaser_pct_of_loose | 21.09 | 20.86 | **20.97** |
| dual_chaser_ticks_per_min | 439.7 | 435.4 | **437.6** |
| engagers3_pct_of_carrier_ticks | 0.10 | 0.02 | **0.06** |
| engagers3_ticks_per_min | 0.80 | 0.13 | **0.47** |
| mark_steal_per_defender_min | 0.25 | 0.28 | **0.27** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.67 | 14.67 | **13.67** |
| headers_clear | 2.67 | 2.33 | **2.50** |
| headers_pass | 8 | 8.33 | **8.17** |
| headers_shot | 2 | 4 | **3** |
| jumps_gk | 11.33 | 6.67 | **9** |
| jumps_outfield | 28.67 | 32.33 | **30.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.48 | 17.09 | 31-46 |
| width_m | 16.52 | 15.88 | 35-48 |
| stretch_m | 10.34 | 8.65 | 7-16 |
| nearest_mate_mean_m | 11.28 | 9.73 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.08 | 4.06 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 13 / 14 | 14 / 16 | 11 / 14 |
| aerial.headers_clear | 4 / 2 | 1 / 4 | 3 / 1 |
| aerial.headers_pass | 7 / 8 | 10 / 10 | 7 / 7 |
| aerial.headers_shot | 2 / 4 | 3 / 2 | 1 / 6 |
| aerial.jumps_gk | 14 / 5 | 8 / 10 | 12 / 5 |
| aerial.jumps_outfield | 30 / 35 | 30 / 35 | 26 / 27 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.correction_vel_corrected_p50_mps | 0.34 / 0.33 | 0.35 / 0.34 | 0.37 / 0.35 |
| collision.correction_vel_corrected_p99_mps | 12.65 / 12.84 | 11.61 / 12.91 | 12.20 / 12.91 |
| collision.correction_vel_corrected_pct | 0.13 / 0.13 | 0.14 / 0.14 | 0.12 / 0.12 |
| collision.correction_vel_max_mps | 13.29 / 13.87 | 16.28 / 13.17 | 13.37 / 13.81 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 / 0.07 | 0.08 / 0.09 | 0.07 / 0.07 |
| collision.opponent.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.max_cm | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| contact.carrier_episodes_per_10min | 27 / 23 | 18 / 26 | 15 / 17 |
| contact.controlled_player_episodes_per_10min | 107 / 111 | 100 / 100 | 69 / 74 |
| contact.episodes_per_10min | 133 / 133 | 139 / 139 | 99 / 99 |
| contact.initiated_per_10min | 66 / 67 | 69 / 70 | 54 / 45 |
| contact.off_ball_episodes_per_10min | 83 / 83 | 95 / 95 | 67 / 67 |
| coord.cruise_over72_pct | 35.32 / 36.16 | 37.66 / 37.00 | 39.62 / 33.70 |
| coord.dual_chaser_pct_of_loose | 22.67 / 22.12 | 17.94 / 20.57 | 22.66 / 19.89 |
| coord.dual_chaser_ticks_per_min | 455.7 / 444.6 | 386.4 / 443.1 | 477 / 418.6 |
| coord.engagers3_pct_of_carrier_ticks | 0.20 / 0.05 | 0.10 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 1.70 / 0.40 | 0.70 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.54 / 0.24 | 0 / 0.61 | 0.23 / 0 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 4 | 4 / 5 |
| def.interception_events_per_10min | 18 / 16 | 14 / 18 | 14 / 23 |
| def.interceptions_per_10min | 20 / 19 | 24 / 26 | 18 / 24 |
| def.tackle_attempts_per_10min | 31 / 33 | 31 / 24 | 28 / 28 |
| def.tackle_success_pct | 58.06 / 57.58 | 70.97 / 83.33 | 64.29 / 60.71 |
| def.tackles_won_per_10min | 18 / 19 | 22 / 20 | 18 / 17 |
| gk.catch_share_pct | 46.67 / 28.57 | 45.45 / 55.56 | 50 / 100 |
| gk.catches | 7 / 2 | 5 / 5 | 8 / 1 |
| gk.claims_non_save | 3 / 0 | 2 / 1 | 3 / 0 |
| gk.dive.count | 15 / 6 | 10 / 10 | 15 / 4 |
| gk.dive.down_max_ticks | 47 / 15 | 39 / 38 | 31 / 38 |
| gk.dive.down_mean_ticks | 17.60 / 11 | 18.70 / 16 | 16.47 / 18 |
| gk.dive.duration_max_ticks | 72 / 37 | 55 / 54 | 39 / 54 |
| gk.dive.duration_mean_ticks | 33 / 24.50 | 31.30 / 31.80 | 27.27 / 30.75 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 13.33 / 0 | 10 / 0 | 0 / 25 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 177 / 79 | 124 / 128 | 168 / 50 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 199 / 87 | 153 / 138 | 188 / 60 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 31 / 16 | 7 / 10 | 20 / 19 |
| gk.dive.live_ball_down_ticks | 230 / 103 | 160 / 148 | 208 / 79 |
| gk.dive.live_ball_down_ticks_per_10min | 230 / 103 | 160 / 148 | 208 / 79 |
| gk.dive.per_10min | 15 / 6 | 10 / 10 | 15 / 4 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 64.33 / 43.17 | 62.30 / 64.40 | 56.60 / 63.25 |
| gk.excursion_mean_s | 0 / 0 | 0.15 / 0.25 | 1 / 0 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.gathers | 10 / 2 | 7 / 6 | 11 / 1 |
| gk.goals_conceded | 3 / 2 | 1 / 0 | 0 / 2 |
| gk.goals_conceded_gk_gt3m_off_line | 1 / 1 | 1 / 0 | 0 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt6s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt8s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.hold_max_s | 1.85 / 0.47 | 2.15 / 2.20 | 1.73 / 1.87 |
| gk.hands.hold_mean_s | 1.11 / 0.47 | 1.23 / 1.69 | 1.55 / 1.87 |
| gk.hands.holds | 9 / 2 | 6 / 5 | 8 / 1 |
| gk.line_dist_at_conceded_shot_mean_m | 3.07 / 2.83 | 3.71 / 0 | 0 / 3.00 |
| gk.line_dist_max_m | 5.47 / 5.07 | 5.58 / 5.71 | 5.55 / 5.37 |
| gk.line_dist_mean_m | 3.01 / 3.10 | 3.06 / 3.04 | 3.00 / 3.10 |
| gk.parries | 6 / 4 | 5 / 4 | 8 / 0 |
| gk.parry_central_rest_pct | 0 / 25 | 0 / 0 | 0 / NaN |
| gk.pct_outside_6yd | 0 / 0 | 0.03 / 0.04 | 0.17 / 0 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 0 / 0 | 1 / 1 | 1 / 0 |
| gk.rush_per_10min | 0 / 0 | 1 / 1 | 1 / 0 |
| gk.saves | 15 / 7 | 11 / 9 | 16 / 1 |
| gk.tips_over | 2 / 1 | 1 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 2 / 3 | 0 / 1 | 2 / 0 |
| match.offsides | 0 / 0 | 0 / 1 | 1 / 3 |
| match.passes_completed_pct | 86.86 / 87.28 | 85.45 / 88.89 | 85.91 / 89.95 |
| match.possession_pct | 47.31 / 52.69 | 51.35 / 48.65 | 46.77 / 53.23 |
| match.shots | 13 / 22 | 15 / 15 | 9 / 25 |
| match.shots_on_target | 8 / 12 | 6 / 9 | 3 / 13 |
| move.accel_from_pos_mean_mps2 | 14.19 / 14.42 | 14.55 / 14.64 | 14.42 / 14.13 |
| move.accel_gt10_pct | 48.57 / 48.90 | 50.05 / 49.34 | 49.19 / 47.85 |
| move.accel_mean_mps2 | 14.09 / 14.32 | 14.47 / 14.52 | 14.30 / 14.05 |
| move.class_time_pct.0 | 12.35 / 12.78 | 13.03 / 12.66 | 12.64 / 12.71 |
| move.class_time_pct.1 | 8.02 / 7.18 | 6.95 / 7.44 | 7.37 / 7.06 |
| move.class_time_pct.2 | 62.48 / 63.22 | 62.67 / 63.14 | 64.27 / 63.22 |
| move.class_time_pct.3 | 17.16 / 16.82 | 17.36 / 16.76 | 15.72 / 17.01 |
| move.dspeed_max_mps_per_tick | 6.76 / 6.44 | 6.42 / 7.25 | 6.38 / 6.68 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.14 / 5.12 | 5.18 / 5.13 | 5.11 / 5.09 |
| move.heading_change_pct.0_10 | 97.03 / 97.33 | 97.42 / 97.24 | 97.29 / 97.21 |
| move.heading_change_pct.10_45 | 2.95 / 2.65 | 2.56 / 2.74 | 2.70 / 2.78 |
| move.heading_change_pct.45_90 | 0.02 / 0.01 | 0.02 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0 | 0 / 0 | 0.00 / 0 |
| move.heading_sign_flips_per_player_min | 16.21 / 15.89 | 15.79 / 17.15 | 15.31 / 15.41 |
| move.lateral_accel_mean_mps2 | 9.46 / 9.53 | 9.61 / 9.53 | 9.17 / 9.58 |
| move.reversals_per_player_min | 0 / 0 | 0 / 0 | 0.04 / 0 |
| move.side_flips_by_class.0_per_player_min | 120.3 / 131.4 | 117.2 / 133.4 | 126.5 / 122.5 |
| move.side_flips_by_class.0_share_pct | 40.11 / 44.46 | 43.78 / 43.33 | 44.71 / 43.83 |
| move.side_flips_by_class.1_per_player_min | 38.19 / 32.08 | 42.35 / 43.85 | 37.20 / 39.42 |
| move.side_flips_by_class.1_share_pct | 8.27 / 6.09 | 8.43 / 8.37 | 7.67 / 7.83 |
| move.side_flips_by_class.2_per_player_min | 25.88 / 24.12 | 22.77 / 25.32 | 22.23 / 22.63 |
| move.side_flips_by_class.2_share_pct | 43.68 / 40.38 | 40.91 / 41.02 | 39.96 / 40.28 |
| move.side_flips_by_class.3_per_player_min | 17.15 / 20.34 | 13.83 / 16.95 | 17.44 / 16.82 |
| move.side_flips_by_class.3_share_pct | 7.95 / 9.06 | 6.88 / 7.29 | 7.67 / 8.06 |
| move.side_flips_cause.desired_per_player_min | 16.97 / 17.49 | 16.43 / 18.97 | 17.57 / 16.69 |
| move.side_flips_cause.filter_per_player_min | 16.41 / 15.79 | 14.77 / 15.77 | 14.53 / 15.91 |
| move.side_flips_cause.limiter_per_player_min | 1.58 / 1.46 | 1.54 / 2.48 | 1.28 / 1.16 |
| move.side_flips_cause.sampler_per_player_min | 2.06 / 3.02 | 2.14 / 1.76 | 2.38 / 1.76 |
| move.side_flips_per_player_min | 37.02 / 37.76 | 34.88 / 38.98 | 35.76 / 35.52 |
| move.side_flips_schmitt_per_player_min | 44.03 / 44.89 | 43.88 / 44.42 | 43.33 / 44.87 |
| move.side_flips_speed_ge3_per_player_min | 47.87 / 49.57 | 44.75 / 50.19 | 44.98 / 46.43 |
| move.side_flips_speed_lt3_per_player_min | 14.91 / 13.77 | 14.19 / 14.83 | 15.03 / 14.03 |
| move.speed_oscillation_pct | 5.98 / 6.08 | 5.88 / 5.94 | 5.84 / 5.86 |
| move.turn_rate_mean_deg_per_s | 123.3 / 120.4 | 122.0 / 120.7 | 119.1 / 120.9 |
| pass.attempts_per_10min | 167 / 212 | 202 / 190 | 207 / 197 |
| pass.clearances_per_10min | 5 / 3 | 3 / 5 | 5 / 3 |
| pass.completion.ground_pct | 91.75 / 95.08 | 92.11 / 92.78 | 92 / 94.39 |
| pass.completion.lofted_pct | 31.25 / 45 | 36.67 / 26.32 | 35.71 / 31.58 |
| pass.completion.switch_pct | 50 / 20 | 33.33 / 33.33 | 50 / 0 |
| pass.completion.through_pct | 88.89 / 87.14 | 87.93 / 89.19 | 86.02 / 91.55 |
| pass.completion_pct | 85.03 / 87.74 | 82.67 / 84.74 | 85.51 / 87.31 |
| pass.forward_share_pct | 57.49 / 54.72 | 56.93 / 55.79 | 64.25 / 51.27 |
| pass.ground_share_pct | 58.08 / 57.55 | 56.44 / 51.05 | 48.31 / 54.31 |
| pass.intercepted_pct | 11.38 / 9.43 | 12.87 / 12.63 | 11.59 / 9.14 |
| pass.lofted_share_pct | 9.58 / 9.43 | 14.85 / 10 | 6.76 / 9.64 |
| pass.mean_length_m | 12.38 / 11.61 | 12.42 / 12.87 | 12.91 / 11.42 |
| pass.restart_passes_per_10min | 8 / 15 | 11 / 8 | 13 / 12 |
| pass.switch_share_pct | 2.40 / 2.36 | 2.97 / 4.74 | 3.86 / 3.05 |
| pass.through_share_pct | 32.34 / 33.02 | 28.71 / 38.95 | 44.93 / 36.04 |
| press.closing_down_mean_s | 0.26 / 0.32 | 0.24 / 0.24 | 0.22 / 0.19 |
| press.closing_down_median_s | 0.03 / 0.02 | 0.03 / 0.03 | 0.05 / 0.03 |
| press.closing_down_unpressed_pct | 48.32 / 40.66 | 43.93 / 50 | 46.64 / 53.92 |
| press.pressure_share_pct | 32.07 / 31.45 | 33.48 / 29.45 | 33.98 / 27.48 |
| press.receptions_per_10min | 241 / 186 | 218 / 223 | 229 / 224 |
| punish.goal_pct_of_high_turnovers | 9.09 / 22.22 | 0 / 0 | 10 / 0 |
| punish.goals_within_10s_per_10min | 1 / 2 | 0 / 0 | 1 / 0 |
| punish.high_turnovers_won_per_10min | 11 / 9 | 16 / 17 | 10 / 17 |
| punish.shot_pct_of_high_turnovers | 36.36 / 66.67 | 25 / 35.29 | 50 / 52.94 |
| punish.shots_within_10s_per_10min | 5 / 8 | 4 / 6 | 5 / 10 |
| ref.advantages_played | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.challenge_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.double_touch_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.other_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_awarded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.attacking.anchor_dist_m.defender | 5.82 / 6.92 | 6.40 / 5.56 | 6.20 / 5.79 |
| shape.attacking.anchor_dist_m.forward | 13.61 / 13.66 | 12.72 / 13.06 | 13.29 / 12.19 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.18 / 1.11 | 1.16 / 1.16 | 1.18 / 1.10 |
| shape.attacking.anchor_dist_m.midfielder | 17.57 / 19.06 | 14.90 / 19.15 | 14.00 / 16.52 |
| shape.attacking.anchor_dist_shape_m.defender | 6.26 / 7.20 | 6.59 / 6.20 | 6.37 / 6.81 |
| shape.attacking.anchor_dist_shape_m.forward | 8.57 / 9.41 | 9.30 / 8.82 | 8.45 / 9.16 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.41 / 13.53 | 8.92 / 14.48 | 8.20 / 11.53 |
| shape.attacking.bbox_area_m2 | 383.4 / 356.7 | 399.3 / 400.7 | 360.7 / 377.8 |
| shape.attacking.bbox_depth_m | 22.70 / 22.19 | 22.63 / 22.60 | 21.28 / 23.46 |
| shape.attacking.bbox_width_m | 16.60 / 15.54 | 17.14 / 17.41 | 16.52 / 15.91 |
| shape.attacking.length_m | 22.70 / 22.19 | 22.63 / 22.60 | 21.28 / 23.46 |
| shape.attacking.nearest_mate_mean_m | 11.44 / 10.76 | 11.57 / 11.56 | 11.06 / 11.29 |
| shape.attacking.nearest_mate_p10_m | 4.43 / 3.55 | 4.07 / 4.24 | 4.18 / 3.99 |
| shape.attacking.pct_of_open_play | 48.24 / 51.76 | 51.20 / 48.80 | 50.99 / 49.01 |
| shape.attacking.stretch_m | 10.37 / 10.03 | 10.51 / 10.59 | 10.01 / 10.53 |
| shape.attacking.width_m | 16.60 / 15.54 | 17.14 / 17.41 | 16.52 / 15.91 |
| shape.defending.anchor_dist_m.defender | 7.05 / 7.30 | 6.98 / 7.29 | 6.66 / 6.41 |
| shape.defending.anchor_dist_m.forward | 17.36 / 16.16 | 16.27 / 16.56 | 17.65 / 14.13 |
| shape.defending.anchor_dist_m.goalkeeper | 1.40 / 1.32 | 1.34 / 1.43 | 1.39 / 1.29 |
| shape.defending.anchor_dist_m.midfielder | 15.95 / 17.58 | 12.96 / 16.64 | 13.36 / 13.95 |
| shape.defending.anchor_dist_shape_m.defender | 8.49 / 8.33 | 8.27 / 8.54 | 8.44 / 7.27 |
| shape.defending.anchor_dist_shape_m.forward | 10.01 / 10.04 | 9.34 / 10.07 | 10.35 / 8.98 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.65 / 11.85 | 7.02 / 11.58 | 7.64 / 9.23 |
| shape.defending.bbox_area_m2 | 247.6 / 281.6 | 282.1 / 276.9 | 256.7 / 341.3 |
| shape.defending.bbox_depth_m | 15.89 / 17.60 | 17.25 / 16.53 | 15.29 / 19.97 |
| shape.defending.bbox_width_m | 14.97 / 15.65 | 15.85 / 16.22 | 16.33 / 16.28 |
| shape.defending.length_m | 15.89 / 17.60 | 17.25 / 16.53 | 15.29 / 19.97 |
| shape.defending.line_x_std_m | 4.71 / 5.65 | 5.17 / 5.33 | 4.77 / 6.58 |
| shape.defending.line_x_variance_m2 | 38.03 / 53.40 | 44.40 / 46.92 | 38.16 / 66.88 |
| shape.defending.nearest_mate_mean_m | 9.14 / 9.64 | 9.93 / 9.57 | 9.37 / 10.73 |
| shape.defending.nearest_mate_p10_m | 3.67 / 3.66 | 4.39 / 4.00 | 4.07 / 4.56 |
| shape.defending.pct_of_open_play | 51.76 / 48.24 | 48.80 / 51.20 | 49.01 / 50.99 |
| shape.defending.pct_outfield_behind_ball | 64.30 / 66.88 | 67.48 / 65.84 | 62.17 / 69.70 |
| shape.defending.stretch_m | 8.10 / 8.76 | 8.66 / 8.60 | 8.29 / 9.52 |
| shape.defending.swarm2_pct | 1.18 / 0.73 | 0.70 / 0.73 | 0.34 / 0.60 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 14.97 / 15.65 | 15.85 / 16.22 | 16.33 / 16.28 |
| shot.count | 13 / 22 | 15 / 15 | 9 / 25 |
| shot.goals_per_shot | 0.15 / 0.14 | 0 / 0.07 | 0.22 / 0 |
| shot.mean_distance_m | 9.87 / 10.11 | 10.85 / 10.13 | 11.29 / 10.14 |
| shot.outside_box_pct | 23.08 / 13.64 | 13.33 / 20 | 33.33 / 16 |
| shot.penalties | 0 / 0 | 0 / 0 | 0 / 0 |
| shot.per_10min | 13 / 22 | 15 / 15 | 9 / 25 |
| shot.sot_pct | 61.54 / 54.55 | 40 / 60 | 33.33 / 52 |
| shot.xg | 2.84 / 4.51 | 2.71 / 3.03 | 1.54 / 5.05 |
| shot.xg_per_10min | 2.84 / 4.51 | 2.71 / 3.03 | 1.54 / 5.05 |
| shot.xg_per_shot | 0.22 / 0.20 | 0.18 / 0.20 | 0.17 / 0.20 |
| support.carrier_pct_of_open_play | 19.16 / 23.11 | 19.32 / 18.10 | 17.18 / 21.79 |
| support.cluster_pct | 1.70 / 4.31 | 4.41 / 2.01 | 3.72 / 3.48 |
| support.depth_m | 24.82 / 23.61 | 23.34 / 24.27 | 22.45 / 23.89 |
| support.forward_options_mean | 0.25 / 0.22 | 0.23 / 0.24 | 0.34 / 0.14 |
| support.nearest_option_dist_m | 12.64 / 12.11 | 12.87 / 12.46 | 12.43 / 12.73 |
| support.open_options_mean | 1.18 / 1.12 | 1.12 / 1.16 | 1.25 / 1.11 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 58.21 / 63.93 | 63.75 / 60.26 | 67.07 / 65.68 |
| support.passes_completed_tracked | 134 / 183 | 160 / 156 | 167 / 169 |
| support.release_pass_completed_pct | 79.17 / 57.69 | 60.87 / 73.08 | 45.83 / 78.95 |
| support.releases_per_10min | 25 / 27 | 23 / 26 | 24 / 22 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 5 / 11 | 2 / 1 | 3 / 6 |
| support.ticks_with_le1_option_pct | 58.46 / 63.37 | 65.21 / 61.13 | 57.58 / 65.96 |
| support.width_m | 16.14 / 15.32 | 16.27 / 16.73 | 16.32 / 15.54 |
| trans.count_per_10min | 36 / 35 | 40 / 43 | 41 / 38 |
| trans.counterpress_pct | 47.22 / 48.57 | 75 / 65.12 | 56.10 / 57.89 |
| trans.forward_recovery_speed_mps_0_5s | 6.41 / 6.66 | 6.28 / 6.18 | 6.20 / 6.40 |
| trans.forward_sprint_share_0_5s | 57.50 / 61.00 | 55.70 / 54.99 | 54.70 / 60.17 |
| trans.forward_sprint_share_0_5s_7mps | 47.76 / 51.63 | 44.23 / 43.97 | 45.53 / 48.43 |
| trans.forwards_staying_high_mean | 1 / 0.75 | 0.56 / 0.58 | 1 / 0.69 |
| trans.in_shape_at_turnover_pct | 53.12 / 53.33 | 48.48 / 56.41 | 36.11 / 59.38 |
| trans.mid_recovery_speed_mps_0_5s | 6.36 / 6.37 | 6.28 / 6.41 | 6.24 / 6.22 |
| trans.mid_sprint_share_0_5s | 60.46 / 58.90 | 58.49 / 61.11 | 59.07 / 57.27 |
| trans.mid_sprint_share_0_5s_7mps | 51.05 / 49.78 | 48.35 / 49.91 | 47.35 / 48.55 |
| trans.outfield_stamina_end_permille | 947.8 / 915.8 | 900.8 / 891.2 | 871.2 / 951.2 |
| trans.pct_outfield_behind_ball_at_3s | 69.57 / 65 | 65 / 67.31 | 73.96 / 62.50 |
| trans.pct_outfield_behind_ball_at_6s | 56.25 / 75 | 77.78 / 72.92 | 35.71 / 76.92 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 11.11 / 14.29 | 17.50 / 9.30 | 12.20 / 15.79 |
| trans.time_to_shape_s | 0.74 / 0.39 | 0.46 / 0.69 | 0.86 / 0.63 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 27.78 / 25.71 | 25 / 27.91 | 31.71 / 21.05 |
| trans.time_to_shape_static_s | 1.07 / 0.41 | 0.48 / 0.53 | 0.95 / 0.58 |

GK scenario field: not present in the public state.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6e96660993af22d2` | 1-5 |
| 2 | `39efd813a48768db` | 3-0 |
| 3 | `60183fe8f0a8e03e` | 2-5 |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.40, shots_total = 34.67, ticks_simulated = 38562.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 2 | 3.33 | **2.67** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 86.72 | 82.84 | **84.78** |
| possession_pct | 48.38 | 51.62 | **50** |
| shots | 18.67 | 16 | **17.33** |
| shots_on_target | 7.67 | 8.67 | **8.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18.67 | 16 | **17.33** |
| goals_per_shot | 0.10 | 0.19 | **0.15** |
| mean_distance_m | 10.22 | 10.41 | **10.31** |
| outside_box_pct | 25.22 | 28.67 | **26.95** |
| penalties | 0 | 0 | **0** |
| per_10min | 18.66 | 16.00 | **17.33** |
| sot_pct | 41.09 | 53.62 | **47.35** |
| xg | 3.83 | 3.26 | **3.55** |
| xg_per_10min | 3.83 | 3.26 | **3.54** |
| xg_per_shot | 0.21 | 0.20 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178.6 | 189.0 | **183.8** |
| clearances_per_10min | 4.33 | 5.67 | **5.00** |
| completion.ground_pct | 92.51 | 91.52 | **92.01** |
| completion.lofted_pct | 44.49 | 29.80 | **37.14** |
| completion.switch_pct | 68.33 | 41.27 | **54.80** |
| completion.through_pct | 89.10 | 84.49 | **86.80** |
| completion_pct | 85.43 | 80.75 | **83.09** |
| forward_share_pct | 55.27 | 54.20 | **54.74** |
| ground_share_pct | 49.31 | 51.25 | **50.28** |
| intercepted_pct | 12.55 | 15.52 | **14.04** |
| lofted_share_pct | 12.20 | 13.63 | **12.92** |
| mean_length_m | 11.83 | 12.43 | **12.13** |
| restart_passes_per_10min | 12.00 | 13.00 | **12.50** |
| switch_share_pct | 3.22 | 3.87 | **3.54** |
| through_share_pct | 38.49 | 35.11 | **36.80** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.66 | 21.99 | **25.33** |
| interceptions_per_10min | 29.33 | 22.33 | **25.83** |
| tackle_attempts_per_10min | 19.33 | 26.66 | **22.99** |
| tackle_success_pct | 59.47 | 63.82 | **61.65** |
| tackles_won_per_10min | 11.33 | 16.99 | **14.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.23 | 0.25 | **0.24** |
| closing_down_median_s | 0.04 | 0.04 | **0.04** |
| closing_down_unpressed_pct | 44.80 | 41.69 | **43.24** |
| pressure_share_pct | 34.21 | 36.93 | **35.57** |
| receptions_per_10min | 209.6 | 211.6 | **210.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.25 | 14.76 | **10.51** |
| goals_within_10s_per_10min | 0.67 | 2.00 | **1.33** |
| high_turnovers_won_per_10min | 10.33 | 17.33 | **13.83** |
| shot_pct_of_high_turnovers | 68.15 | 45.24 | **56.70** |
| shots_within_10s_per_10min | 7.00 | 8.33 | **7.66** |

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
| carrier_episodes_per_10min | 16.99 | 15.00 | **15.99** |
| controlled_player_episodes_per_10min | 86.98 | 81.65 | **84.31** |
| episodes_per_10min | 115.3 | 115.3 | **115.3** |
| initiated_per_10min | 55.65 | 59.65 | **57.65** |
| off_ball_episodes_per_10min | 83.31 | 83.31 | **83.31** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.50 | 39.54 | **31.02** |
| catches | 2 | 4 | **3** |
| claims_non_save | 0.67 | 1.33 | **1** |
| dive.count | 9.67 | 11 | **10.33** |
| dive.down_max_ticks | 36 | 34 | **35** |
| dive.down_mean_ticks | 18.05 | 13.52 | **15.78** |
| dive.duration_max_ticks | 50.67 | 47 | **48.83** |
| dive.duration_mean_ticks | 28.25 | 27.24 | **27.74** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 15 | 3.92 | **9.46** |
| dive.live_ball_down.airborne_ticks_per_10min | 115.6 | 131.3 | **123.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 132.3 | 165.0 | **148.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 20.33 | 30.99 | **25.66** |
| dive.live_ball_down_ticks | 152.7 | 196 | **174.3** |
| dive.live_ball_down_ticks_per_10min | 152.6 | 196.0 | **174.3** |
| dive.per_10min | 9.66 | 11.00 | **10.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 59.48 | 54.82 | **57.15** |
| excursion_mean_s | 0.12 | 0 | **0.06** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 5.33 | **4** |
| goals_conceded | 3.33 | 2 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.86 | 2 | **1.93** |
| hands.hold_mean_s | 1.76 | 1.29 | **1.53** |
| hands.holds | 2 | 4.33 | **3.17** |
| line_dist_at_conceded_shot_mean_m | 1.91 | 2.75 | **2.33** |
| line_dist_max_m | 5.54 | 5.24 | **5.39** |
| line_dist_mean_m | 3.02 | 3.07 | **3.04** |
| parries | 6.67 | 5.33 | **6** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.02 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 8.67 | 10.67 | **9.67** |
| tips_over | 0 | 1.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.28 | 7.18 | **6.73** |
| attacking.anchor_dist_m.forward | 14.59 | 12.71 | **13.65** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.72 | 16.82 | **16.27** |
| attacking.anchor_dist_shape_m.defender | 6.52 | 6.67 | **6.59** |
| attacking.anchor_dist_shape_m.forward | 10.00 | 9.52 | **9.76** |
| attacking.anchor_dist_shape_m.midfielder | 10.54 | 11.49 | **11.02** |
| attacking.bbox_area_m2 | 347.9 | 383.1 | **365.5** |
| attacking.bbox_depth_m | 20.84 | 22.13 | **21.48** |
| attacking.bbox_width_m | 16.41 | 17.08 | **16.75** |
| attacking.length_m | 20.84 | 22.13 | **21.48** |
| attacking.nearest_mate_mean_m | 10.80 | 11.29 | **11.04** |
| attacking.nearest_mate_p10_m | 4.02 | 3.98 | **4.00** |
| attacking.pct_of_open_play | 48.99 | 51.01 | **50** |
| attacking.stretch_m | 9.86 | 10.39 | **10.12** |
| attacking.width_m | 16.41 | 17.08 | **16.75** |
| defending.anchor_dist_m.defender | 6.96 | 7.35 | **7.15** |
| defending.anchor_dist_m.forward | 16.86 | 15.22 | **16.04** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.34 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.57 | 15.19 | **14.88** |
| defending.anchor_dist_shape_m.defender | 8.41 | 8.30 | **8.35** |
| defending.anchor_dist_shape_m.forward | 10.08 | 9.59 | **9.84** |
| defending.anchor_dist_shape_m.midfielder | 9.34 | 10.07 | **9.70** |
| defending.bbox_area_m2 | 275.7 | 295.6 | **285.6** |
| defending.bbox_depth_m | 16.53 | 17.33 | **16.93** |
| defending.bbox_width_m | 16.21 | 16.18 | **16.19** |
| defending.length_m | 16.53 | 17.33 | **16.93** |
| defending.line_x_std_m | 5.21 | 5.58 | **5.39** |
| defending.line_x_variance_m2 | 44.34 | 50.61 | **47.47** |
| defending.nearest_mate_mean_m | 9.67 | 9.95 | **9.81** |
| defending.nearest_mate_p10_m | 4.00 | 3.67 | **3.83** |
| defending.pct_of_open_play | 51.01 | 48.99 | **50** |
| defending.pct_outfield_behind_ball | 66.99 | 66.21 | **66.60** |
| defending.stretch_m | 8.61 | 8.80 | **8.70** |
| defending.swarm2_pct | 0.49 | 1.23 | **0.86** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.21 | 16.18 | **16.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.99 | 38.32 | **39.16** |
| counterpress_pct | 54.76 | 62.62 | **58.69** |
| forward_recovery_speed_mps_0_5s | 6.36 | 6.47 | **6.42** |
| forward_sprint_share_0_5s | 58.47 | 59.89 | **59.18** |
| forward_sprint_share_0_5s_7mps | 46.52 | 48.49 | **47.50** |
| forwards_staying_high_mean | 0.68 | 0.78 | **0.73** |
| in_shape_at_turnover_pct | 51.35 | 37.28 | **44.31** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.45 | **6.38** |
| mid_sprint_share_0_5s | 59.00 | 60.33 | **59.67** |
| mid_sprint_share_0_5s_7mps | 48.71 | 51.28 | **49.99** |
| outfield_stamina_end_permille | 947.9 | 964 | **956.0** |
| pct_outfield_behind_ball_at_3s | 66.61 | 65.87 | **66.24** |
| pct_outfield_behind_ball_at_6s | 68.75 | 57.83 | **63.29** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.70 | 18.33 | **15.52** |
| time_to_shape_s | 0.68 | 0.79 | **0.74** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.17 | 26.90 | **27.54** |
| time_to_shape_static_s | 0.73 | 0.73 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.68 | 21.75 | **21.21** |
| cluster_pct | 2.69 | 4.55 | **3.62** |
| depth_m | 22.27 | 23.08 | **22.68** |
| forward_options_mean | 0.21 | 0.23 | **0.22** |
| nearest_option_dist_m | 12.39 | 12.82 | **12.60** |
| open_options_mean | 1.11 | 1.16 | **1.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.92 | 58.89 | **57.91** |
| passes_completed_tracked | 149.7 | 147.3 | **148.5** |
| release_pass_completed_pct | 77.62 | 57.13 | **67.38** |
| releases_per_10min | 15.99 | 19.66 | **17.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.33 | 3.33 | **4.33** |
| ticks_with_le1_option_pct | 63.27 | 61.62 | **62.44** |
| width_m | 15.71 | 16.50 | **16.11** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.92 | 14.01 | **13.96** |
| accel_gt10_pct | 47.32 | 47.49 | **47.40** |
| accel_mean_mps2 | 13.82 | 13.95 | **13.88** |
| class_time_pct.0 | 12.49 | 12.87 | **12.68** |
| class_time_pct.1 | 7.64 | 7.17 | **7.41** |
| class_time_pct.2 | 63.19 | 63.32 | **63.26** |
| class_time_pct.3 | 16.68 | 16.64 | **16.66** |
| dspeed_max_mps_per_tick | 6.12 | 6.69 | **6.41** |
| heading_change_p95_deg_per_tick_gt3mps | 4.96 | 4.99 | **4.98** |
| heading_change_pct.0_10 | 97.51 | 97.38 | **97.44** |
| heading_change_pct.10_45 | 2.48 | 2.61 | **2.54** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.37 | 15.15 | **15.26** |
| lateral_accel_mean_mps2 | 9.13 | 9.33 | **9.23** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 120.6 | 121.1 | **120.9** |
| side_flips_by_class.0_share_pct | 43.98 | 44.45 | **44.22** |
| side_flips_by_class.1_per_player_min | 37.45 | 39.32 | **38.39** |
| side_flips_by_class.1_share_pct | 8.38 | 8.11 | **8.25** |
| side_flips_by_class.2_per_player_min | 21.68 | 21.78 | **21.73** |
| side_flips_by_class.2_share_pct | 40.06 | 39.35 | **39.70** |
| side_flips_by_class.3_per_player_min | 15.58 | 17.11 | **16.34** |
| side_flips_by_class.3_share_pct | 7.57 | 8.09 | **7.83** |
| side_flips_cause.desired_per_player_min | 16.67 | 16.93 | **16.80** |
| side_flips_cause.filter_per_player_min | 14.11 | 14.81 | **14.46** |
| side_flips_cause.limiter_per_player_min | 1.60 | 1.47 | **1.54** |
| side_flips_cause.sampler_per_player_min | 1.85 | 1.85 | **1.85** |
| side_flips_per_player_min | 34.23 | 35.07 | **34.65** |
| side_flips_schmitt_per_player_min | 42.80 | 44.00 | **43.40** |
| side_flips_speed_ge3_per_player_min | 43.76 | 45.77 | **44.76** |
| side_flips_speed_lt3_per_player_min | 14.02 | 12.73 | **13.38** |
| speed_oscillation_pct | 5.74 | 5.85 | **5.80** |
| turn_rate_mean_deg_per_s | 115.5 | 117.4 | **116.5** |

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
| correction_vel_corrected_p99_mps | 12.73 | 12.32 | **12.52** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.43 | 13.47 | **13.45** |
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
| cruise_over72_pct | 36.54 | 36.42 | **36.48** |
| dual_chaser_pct_of_loose | 22.02 | 20.01 | **21.02** |
| dual_chaser_ticks_per_min | 443.7 | 403.1 | **423.4** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.62 | **0.33** |
| engagers3_ticks_per_min | 0.23 | 4.77 | **2.50** |
| mark_steal_per_defender_min | 0.29 | 0.16 | **0.22** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14.33 | 12.33 | **13.33** |
| headers_clear | 2 | 0.67 | **1.33** |
| headers_pass | 9.33 | 10 | **9.67** |
| headers_shot | 3 | 1.67 | **2.33** |
| jumps_gk | 7.67 | 10.67 | **9.17** |
| jumps_outfield | 32.33 | 29.67 | **31** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.48 | 16.93 | 31-46 |
| width_m | 16.75 | 16.19 | 35-48 |
| stretch_m | 10.12 | 8.70 | 7-16 |
| nearest_mate_mean_m | 11.04 | 9.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.00 | 3.83 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 15 / 14 | 16 / 12 | 12 / 11 |
| aerial.headers_clear | 1 / 1 | 3 / 0 | 2 / 1 |
| aerial.headers_pass | 11 / 10 | 8 / 12 | 9 / 8 |
| aerial.headers_shot | 3 / 3 | 5 / 0 | 1 / 2 |
| aerial.jumps_gk | 8 / 10 | 6 / 14 | 9 / 8 |
| aerial.jumps_outfield | 32 / 24 | 33 / 36 | 32 / 29 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.correction_vel_corrected_p50_mps | 0.40 / 0.39 | 0.43 / 0.43 | 0.41 / 0.41 |
| collision.correction_vel_corrected_p99_mps | 13.56 / 12.18 | 12.54 / 12.48 | 12.09 / 12.29 |
| collision.correction_vel_corrected_pct | 0.08 / 0.08 | 0.08 / 0.09 | 0.11 / 0.11 |
| collision.correction_vel_max_mps | 13.82 / 12.25 | 13.70 / 14.97 | 12.77 / 13.18 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.05 / 0.05 | 0.06 / 0.06 | 0.07 / 0.07 |
| collision.opponent.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.max_cm | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| contact.carrier_episodes_per_10min | 23.98 / 14.99 | 17 / 12 | 10 / 18 |
| contact.controlled_player_episodes_per_10min | 86.93 / 75.94 | 80 / 80 | 94 / 89 |
| contact.episodes_per_10min | 111.9 / 111.9 | 111 / 111 | 123 / 123 |
| contact.initiated_per_10min | 54.95 / 56.95 | 50 / 61 | 62 / 61 |
| contact.off_ball_episodes_per_10min | 72.94 / 72.94 | 82 / 82 | 95 / 95 |
| coord.cruise_over72_pct | 37.22 / 35.52 | 36.92 / 36.78 | 35.49 / 36.95 |
| coord.dual_chaser_pct_of_loose | 20.55 / 21.49 | 19.24 / 20.20 | 26.29 / 18.34 |
| coord.dual_chaser_ticks_per_min | 412.6 / 431.5 | 388.7 / 408 | 529.9 / 369.7 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0.29 | 0 / 0.91 | 0.08 / 0.67 |
| coord.engagers3_ticks_per_min | 0 / 2.30 | 0 / 7 | 0.70 / 5 |
| coord.mark_steal_per_defender_min | 0.33 / 0.34 | 0.33 / 0 | 0.21 / 0.12 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 5 | 5 / 4 |
| def.interception_events_per_10min | 26.98 / 18.98 | 30 / 25 | 29 / 22 |
| def.interceptions_per_10min | 27.98 / 19.98 | 34 / 24 | 26 / 23 |
| def.tackle_attempts_per_10min | 14.99 / 26.98 | 19 / 27 | 24 / 26 |
| def.tackle_success_pct | 60 / 70.37 | 68.42 / 51.85 | 50 / 69.23 |
| def.tackles_won_per_10min | 8.99 / 18.98 | 13 / 14 | 12 / 18 |
| gk.catch_share_pct | 30 / 40 | 25 / 23.08 | 12.50 / 55.56 |
| gk.catches | 3 / 4 | 2 / 3 | 1 / 5 |
| gk.claims_non_save | 0 / 1 | 1 / 3 | 1 / 0 |
| gk.dive.count | 10 / 8 | 7 / 17 | 12 / 8 |
| gk.dive.down_max_ticks | 41 / 48 | 27 / 27 | 40 / 27 |
| gk.dive.down_mean_ticks | 21 / 13.38 | 15.14 / 12.06 | 18 / 15.12 |
| gk.dive.duration_max_ticks | 57 / 73 | 39 / 38 | 56 / 30 |
| gk.dive.duration_mean_ticks | 33.50 / 33 | 25.57 / 25.47 | 25.67 / 23.25 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 20 / 0 | 0 / 11.76 | 25 / 0 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 130.9 / 118.9 | 81 / 207 | 135 / 68 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 146.9 / 148.9 | 96 / 262 | 154 / 84 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 14.99 / 18.98 | 18 / 52 | 28 / 22 |
| gk.dive.live_ball_down_ticks | 162 / 168 | 114 / 314 | 182 / 106 |
| gk.dive.live_ball_down_ticks_per_10min | 161.9 / 167.9 | 114 / 314 | 182 / 106 |
| gk.dive.per_10min | 9.99 / 7.99 | 7 / 17 | 12 / 8 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 69.90 / 67.50 | 54.71 / 50.71 | 53.83 / 46.25 |
| gk.excursion_mean_s | 0 / 0 | 0.35 / 0 | 0 / 0 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.gathers | 3 / 5 | 3 / 6 | 2 / 5 |
| gk.goals_conceded | 5 / 1 | 0 / 3 | 5 / 2 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 1 | 0 / 3 | 3 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt6s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt8s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.hold_max_s | 2.10 / 2.70 | 1.77 / 1.63 | 1.72 / 1.67 |
| gk.hands.hold_mean_s | 1.92 / 1.20 | 1.64 / 1.30 | 1.72 / 1.37 |
| gk.hands.holds | 3 / 4 | 2 / 4 | 1 / 5 |
| gk.line_dist_at_conceded_shot_mean_m | 2.45 / 3.13 | 0 / 3.16 | 3.27 / 1.95 |
| gk.line_dist_max_m | 5.21 / 5.19 | 5.92 / 5.24 | 5.50 / 5.28 |
| gk.line_dist_mean_m | 3.02 / 3.01 | 3.01 / 3.08 | 3.01 / 3.11 |
| gk.parries | 7 / 6 | 6 / 7 | 7 / 3 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.pct_outside_6yd | 0 / 0 | 0.06 / 0 | 0 / 0 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 1 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 0 / 0 | 1 / 0 | 0 / 0 |
| gk.rush_per_10min | 0 / 0 | 1 / 0 | 0 / 0 |
| gk.saves | 10 / 10 | 8 / 13 | 8 / 9 |
| gk.tips_over | 0 / 0 | 0 / 3 | 0 / 1 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 1 / 5 | 3 / 0 | 2 / 5 |
| match.offsides | 0 / 1 | 0 / 1 | 0 / 0 |
| match.passes_completed_pct | 88.14 / 82.20 | 85.08 / 82.52 | 86.93 / 83.81 |
| match.possession_pct | 49.20 / 50.80 | 48.85 / 51.15 | 47.08 / 52.92 |
| match.shots | 17 / 17 | 22 / 13 | 17 / 18 |
| match.shots_on_target | 5 / 11 | 9 / 6 | 9 / 9 |
| move.accel_from_pos_mean_mps2 | 13.57 / 13.94 | 13.74 / 13.93 | 14.44 / 14.14 |
| move.accel_gt10_pct | 45.80 / 47.36 | 46.80 / 47.13 | 49.35 / 47.98 |
| move.accel_mean_mps2 | 13.46 / 13.90 | 13.67 / 13.86 | 14.32 / 14.07 |
| move.class_time_pct.0 | 12.73 / 12.25 | 12.37 / 13.02 | 12.37 / 13.33 |
| move.class_time_pct.1 | 7.30 / 7.79 | 7.69 / 7.10 | 7.94 / 6.63 |
| move.class_time_pct.2 | 63.03 / 63.01 | 63.56 / 63.62 | 62.98 / 63.33 |
| move.class_time_pct.3 | 16.94 / 16.95 | 16.37 / 16.26 | 16.71 / 16.71 |
| move.dspeed_max_mps_per_tick | 6.21 / 6.83 | 5.66 / 6.37 | 6.50 / 6.87 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.89 / 5.03 | 4.97 / 4.93 | 5.04 / 5.02 |
| move.heading_change_pct.0_10 | 97.48 / 97.36 | 97.63 / 97.32 | 97.43 / 97.44 |
| move.heading_change_pct.10_45 | 2.51 / 2.63 | 2.36 / 2.67 | 2.56 / 2.54 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0.00 / 0.00 | 0 / 0.00 | 0.00 / 0 |
| move.heading_sign_flips_per_player_min | 15.82 / 15.00 | 13.91 / 15.11 | 16.37 / 15.35 |
| move.lateral_accel_mean_mps2 | 8.98 / 9.20 | 9.06 / 9.36 | 9.35 / 9.44 |
| move.reversals_per_player_min | 0.02 / 0.04 | 0 / 0.02 | 0.02 / 0 |
| move.side_flips_by_class.0_per_player_min | 119.1 / 117.4 | 112.2 / 121.6 | 130.5 / 124.5 |
| move.side_flips_by_class.0_share_pct | 44.22 / 42.39 | 43.43 / 44.36 | 44.29 / 46.60 |
| move.side_flips_by_class.1_per_player_min | 35.05 / 42.34 | 37.23 / 40.33 | 40.07 / 35.31 |
| move.side_flips_by_class.1_share_pct | 7.47 / 9.73 | 8.95 / 8.02 | 8.74 / 6.58 |
| move.side_flips_by_class.2_per_player_min | 22.02 / 21.68 | 20.53 / 21.74 | 22.50 / 21.93 |
| move.side_flips_by_class.2_share_pct | 40.49 / 40.27 | 40.80 / 38.75 | 38.90 / 39.01 |
| move.side_flips_by_class.3_per_player_min | 15.82 / 15.22 | 13.32 / 19.45 | 17.61 / 16.65 |
| move.side_flips_by_class.3_share_pct | 7.82 / 7.61 | 6.82 / 8.86 | 8.08 / 7.81 |
| move.side_flips_cause.desired_per_player_min | 17.20 / 15.90 | 15.19 / 17.01 | 17.61 / 17.89 |
| move.side_flips_cause.filter_per_player_min | 14.10 / 14.40 | 13.75 / 15.47 | 14.47 / 14.55 |
| move.side_flips_cause.limiter_per_player_min | 1.18 / 1.56 | 1.34 / 1.44 | 2.28 / 1.42 |
| move.side_flips_cause.sampler_per_player_min | 1.80 / 2.06 | 1.70 / 1.76 | 2.06 / 1.74 |
| move.side_flips_per_player_min | 34.27 / 33.91 | 31.98 / 35.68 | 36.43 / 35.61 |
| move.side_flips_schmitt_per_player_min | 42.33 / 44.85 | 40.65 / 43.91 | 45.42 / 43.23 |
| move.side_flips_speed_ge3_per_player_min | 43.66 / 43.67 | 40.75 / 46.71 | 46.86 / 46.93 |
| move.side_flips_speed_lt3_per_player_min | 14.61 / 13.01 | 13.24 / 13.24 | 14.22 / 11.94 |
| move.speed_oscillation_pct | 5.61 / 5.86 | 5.62 / 5.77 | 6.00 / 5.93 |
| move.turn_rate_mean_deg_per_s | 114.5 / 116.6 | 112.8 / 117.7 | 119.3 / 117.9 |
| pass.attempts_per_10min | 181.8 / 178.9 | 168 / 194 | 186 / 194 |
| pass.clearances_per_10min | 6.00 / 2.00 | 5 / 7 | 2 / 8 |
| pass.completion.ground_pct | 89.13 / 88.51 | 95.29 / 90.72 | 93.10 / 95.33 |
| pass.completion.lofted_pct | 47.37 / 28.57 | 48 / 20.83 | 38.10 / 40 |
| pass.completion.switch_pct | 80 / 33.33 | 75 / 57.14 | 50 / 33.33 |
| pass.completion.through_pct | 94.37 / 90.62 | 84.48 / 82.19 | 88.46 / 80.65 |
| pass.completion_pct | 86.81 / 79.89 | 84.52 / 78.87 | 84.95 / 83.51 |
| pass.forward_share_pct | 53.30 / 56.42 | 57.14 / 56.19 | 55.38 / 50 |
| pass.ground_share_pct | 50.55 / 48.60 | 50.60 / 50 | 46.77 / 55.15 |
| pass.intercepted_pct | 10.99 / 15.64 | 14.29 / 17.53 | 12.37 / 13.40 |
| pass.lofted_share_pct | 10.44 / 15.64 | 14.88 / 12.37 | 11.29 / 12.89 |
| pass.mean_length_m | 12.55 / 12.38 | 11.93 / 12.41 | 11.02 / 12.49 |
| pass.restart_passes_per_10min | 11.99 / 11.99 | 12 / 11 | 12 / 16 |
| pass.switch_share_pct | 2.75 / 3.35 | 4.76 / 3.61 | 2.15 / 4.64 |
| pass.through_share_pct | 39.01 / 35.75 | 34.52 / 37.63 | 41.94 / 31.96 |
| press.closing_down_mean_s | 0.27 / 0.28 | 0.23 / 0.25 | 0.20 / 0.21 |
| press.closing_down_median_s | 0.05 / 0.03 | 0.03 / 0.05 | 0.03 / 0.03 |
| press.closing_down_unpressed_pct | 41.88 / 46.41 | 47.87 / 37.06 | 44.65 / 41.59 |
| press.pressure_share_pct | 33.79 / 31.39 | 34.20 / 40.13 | 34.66 / 39.27 |
| press.receptions_per_10min | 195.8 / 214.8 | 213 / 200 | 220 / 220 |
| punish.goal_pct_of_high_turnovers | 6.25 / 30 | 0 / 0 | 12.50 / 14.29 |
| punish.goals_within_10s_per_10min | 1.00 / 3.00 | 0 / 0 | 1 / 3 |
| punish.high_turnovers_won_per_10min | 15.99 / 9.99 | 7 / 21 | 8 / 21 |
| punish.shot_pct_of_high_turnovers | 43.75 / 50 | 85.71 / 38.10 | 75 / 47.62 |
| punish.shots_within_10s_per_10min | 7.99 / 5.00 | 7 / 9 | 6 / 11 |
| ref.advantages_played | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.challenge_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.double_touch_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.other_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_awarded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.attacking.anchor_dist_m.defender | 5.77 / 7.48 | 6.62 / 6.85 | 6.44 / 7.21 |
| shape.attacking.anchor_dist_m.forward | 12.98 / 14.22 | 15.87 / 12.97 | 14.93 / 10.95 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.13 / 1.20 | 1.21 / 1.15 | 1.17 / 1.12 |
| shape.attacking.anchor_dist_m.midfielder | 16.52 / 15.32 | 15.69 / 18.91 | 14.95 / 16.22 |
| shape.attacking.anchor_dist_shape_m.defender | 5.84 / 7.22 | 7.08 / 6.51 | 6.64 / 6.27 |
| shape.attacking.anchor_dist_shape_m.forward | 9.19 / 9.90 | 10.21 / 9.70 | 10.61 / 8.96 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.67 / 9.65 | 10.09 / 14.38 | 9.87 / 10.42 |
| shape.attacking.bbox_area_m2 | 377.9 / 365.9 | 342.3 / 382.5 | 323.5 / 401.0 |
| shape.attacking.bbox_depth_m | 21.67 / 21.11 | 20.60 / 21.87 | 20.25 / 23.41 |
| shape.attacking.bbox_width_m | 17.04 / 16.87 | 16.51 / 17.11 | 15.69 / 17.28 |
| shape.attacking.length_m | 21.67 / 21.11 | 20.60 / 21.87 | 20.25 / 23.41 |
| shape.attacking.nearest_mate_mean_m | 11.36 / 10.98 | 10.78 / 11.25 | 10.27 / 11.63 |
| shape.attacking.nearest_mate_p10_m | 4.32 / 3.80 | 4.18 / 4.03 | 3.56 / 4.09 |
| shape.attacking.pct_of_open_play | 50.52 / 49.48 | 49.44 / 50.56 | 47 / 53 |
| shape.attacking.stretch_m | 10.22 / 10.03 | 9.83 / 10.31 | 9.53 / 10.84 |
| shape.attacking.width_m | 17.04 / 16.87 | 16.51 / 17.11 | 15.69 / 17.28 |
| shape.defending.anchor_dist_m.defender | 7.34 / 7.07 | 6.64 / 8.19 | 6.90 / 6.78 |
| shape.defending.anchor_dist_m.forward | 16.23 / 15.08 | 16.74 / 15.50 | 17.61 / 15.08 |
| shape.defending.anchor_dist_m.goalkeeper | 1.44 / 1.35 | 1.36 / 1.35 | 1.40 / 1.31 |
| shape.defending.anchor_dist_m.midfielder | 16.49 / 12.77 | 13.25 / 18.09 | 13.97 / 14.69 |
| shape.defending.anchor_dist_shape_m.defender | 8.85 / 8.23 | 8.09 / 8.80 | 8.29 / 7.87 |
| shape.defending.anchor_dist_shape_m.forward | 10.32 / 9.34 | 9.97 / 9.93 | 9.96 / 9.51 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.67 / 7.55 | 7.97 / 12.95 | 8.37 / 9.72 |
| shape.defending.bbox_area_m2 | 305.2 / 270.4 | 261.3 / 312.4 | 260.5 / 304.0 |
| shape.defending.bbox_depth_m | 17.61 / 16.72 | 16.41 / 17.70 | 15.57 / 17.56 |
| shape.defending.bbox_width_m | 16.73 / 15.61 | 15.87 / 16.47 | 16.02 / 16.46 |
| shape.defending.length_m | 17.61 / 16.72 | 16.41 / 17.70 | 15.57 / 17.56 |
| shape.defending.line_x_std_m | 5.43 / 5.27 | 5.35 / 6.00 | 4.84 / 5.47 |
| shape.defending.line_x_variance_m2 | 48.92 / 44.80 | 45.65 / 59.98 | 38.45 / 47.04 |
| shape.defending.nearest_mate_mean_m | 9.99 / 9.69 | 9.66 / 10.00 | 9.37 / 10.18 |
| shape.defending.nearest_mate_p10_m | 3.75 / 3.56 | 4.36 / 3.42 | 3.87 / 4.04 |
| shape.defending.pct_of_open_play | 49.48 / 50.52 | 50.56 / 49.44 | 53 / 47 |
| shape.defending.pct_outfield_behind_ball | 64.33 / 67.94 | 70.00 / 63.04 | 66.64 / 67.66 |
| shape.defending.stretch_m | 9.06 / 8.48 | 8.46 / 9.02 | 8.29 / 8.91 |
| shape.defending.swarm2_pct | 0.56 / 0.52 | 0.16 / 1.01 | 0.76 / 2.16 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 16.73 / 15.61 | 15.87 / 16.47 | 16.02 / 16.46 |
| shot.count | 17 / 17 | 22 / 13 | 17 / 18 |
| shot.goals_per_shot | 0.06 / 0.29 | 0.14 / 0 | 0.12 / 0.28 |
| shot.mean_distance_m | 10.16 / 9.92 | 10.22 / 11.00 | 10.29 / 10.30 |
| shot.outside_box_pct | 23.53 / 17.65 | 22.73 / 46.15 | 29.41 / 22.22 |
| shot.penalties | 0 / 0 | 0 / 0 | 0 / 0 |
| shot.per_10min | 16.99 / 16.99 | 22 / 13 | 17 / 18 |
| shot.sot_pct | 29.41 / 64.71 | 40.91 / 46.15 | 52.94 / 50 |
| shot.xg | 3.54 / 3.81 | 4.38 / 2.37 | 3.57 / 3.60 |
| shot.xg_per_10min | 3.53 / 3.81 | 4.38 / 2.37 | 3.57 / 3.60 |
| shot.xg_per_shot | 0.21 / 0.22 | 0.20 / 0.18 | 0.21 / 0.20 |
| support.carrier_pct_of_open_play | 20.80 / 21.59 | 20.83 / 21.52 | 20.41 / 22.14 |
| support.cluster_pct | 2.51 / 6.61 | 2.76 / 2.56 | 2.79 / 4.48 |
| support.depth_m | 22.43 / 22.59 | 22.60 / 22.85 | 21.78 / 23.81 |
| support.forward_options_mean | 0.27 / 0.21 | 0.18 / 0.23 | 0.17 / 0.23 |
| support.nearest_option_dist_m | 12.57 / 12.73 | 11.99 / 12.41 | 12.60 / 13.31 |
| support.open_options_mean | 1.18 / 1.13 | 1.09 / 1.23 | 1.06 / 1.11 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 61.04 / 59.56 | 54.01 / 61.07 | 55.70 / 56.05 |
| support.passes_completed_tracked | 154 / 136 | 137 / 149 | 158 / 157 |
| support.release_pass_completed_pct | 90.91 / 73.33 | 69.23 / 40.91 | 72.73 / 57.14 |
| support.releases_per_10min | 21.98 / 14.99 | 13 / 22 | 13 / 22 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 6.00 / 4.00 | 5 / 2 | 5 / 4 |
| support.ticks_with_le1_option_pct | 60.14 / 63.28 | 64.13 / 57.60 | 65.55 / 63.96 |
| support.width_m | 16.41 / 16.87 | 15.96 / 16.24 | 14.76 / 16.39 |
| trans.count_per_10min | 35.97 / 39.97 | 42 / 40 | 42 / 35 |
| trans.counterpress_pct | 50 / 60 | 57.14 / 65 | 57.14 / 62.86 |
| trans.forward_recovery_speed_mps_0_5s | 6.57 / 6.25 | 6.52 / 6.56 | 6.00 / 6.59 |
| trans.forward_sprint_share_0_5s | 60.57 / 54.95 | 62.26 / 62.37 | 52.59 / 62.34 |
| trans.forward_sprint_share_0_5s_7mps | 50.18 / 45.34 | 48.97 / 49.99 | 40.39 / 50.13 |
| trans.forwards_staying_high_mean | 0.64 / 0.86 | 0.58 / 0.89 | 0.83 / 0.60 |
| trans.in_shape_at_turnover_pct | 50 / 52.78 | 51.28 / 23.33 | 52.78 / 35.71 |
| trans.mid_recovery_speed_mps_0_5s | 6.37 / 6.41 | 6.38 / 6.42 | 6.20 / 6.52 |
| trans.mid_sprint_share_0_5s | 61.76 / 58.94 | 58.56 / 60.26 | 56.69 / 61.78 |
| trans.mid_sprint_share_0_5s_7mps | 51.26 / 50.38 | 48.89 / 51.94 | 45.98 / 51.52 |
| trans.outfield_stamina_end_permille | 915.2 / 981.2 | 951.8 / 940.2 | 976.8 / 970.5 |
| trans.pct_outfield_behind_ball_at_3s | 65.91 / 63.39 | 71.43 / 63.64 | 62.50 / 70.59 |
| trans.pct_outfield_behind_ball_at_6s | 75 / 48.21 | 70.83 / 52.78 | 60.42 / 72.50 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 16.67 / 10 | 7.14 / 25 | 14.29 / 20 |
| trans.time_to_shape_s | 0.70 / 0.66 | 0.55 / 0.82 | 0.80 / 0.89 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 25 / 25 | 26.19 / 30 | 33.33 / 25.71 |
| trans.time_to_shape_static_s | 0.71 / 0.27 | 0.38 / 1.18 | 1.12 / 0.73 |

GK scenario field: not present in the public state.

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f1cd06f648aaf8fe` | 1-3 |
| 2 | `f2c138ca03672fff` | 1-0 |
| 3 | `a171b1bad1431e0d` | 3-0 |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.66, shots_total = 13.67, ticks_simulated = 37245

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1.67 | 1 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.34 | 79.81 | **79.58** |
| possession_pct | 51.49 | 48.51 | **50** |
| shots | 6.67 | 7 | **6.83** |
| shots_on_target | 2.67 | 3.67 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 7 | **6.83** |
| goals_per_shot | 0.29 | 0.08 | **0.19** |
| mean_distance_m | 12.57 | 12.17 | **12.37** |
| outside_box_pct | 7.41 | 5.56 | **6.48** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 7 | **6.83** |
| sot_pct | 39.26 | 49.44 | **44.35** |
| xg | 0.99 | 1.13 | **1.06** |
| xg_per_10min | 0.99 | 1.13 | **1.06** |
| xg_per_shot | 0.15 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151 | 181.7 | **166.3** |
| clearances_per_10min | 6.67 | 4.67 | **5.67** |
| completion.ground_pct | 90.80 | 92.68 | **91.74** |
| completion.lofted_pct | 39.62 | 34.05 | **36.83** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 84.71 | 91.76 | **88.23** |
| completion_pct | 76.97 | 76.32 | **76.64** |
| forward_share_pct | 65.21 | 62.71 | **63.96** |
| ground_share_pct | 39.70 | 36.66 | **38.18** |
| intercepted_pct | 21.05 | 18.73 | **19.89** |
| lofted_share_pct | 23.60 | 27.39 | **25.50** |
| mean_length_m | 16.07 | 16.65 | **16.36** |
| restart_passes_per_10min | 5.33 | 6 | **5.67** |
| switch_share_pct | 0.39 | 0.38 | **0.39** |
| through_share_pct | 36.69 | 35.95 | **36.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.33 | 27.33 | **27.83** |
| interceptions_per_10min | 34 | 31.67 | **32.83** |
| tackle_attempts_per_10min | 14.33 | 16 | **15.17** |
| tackle_success_pct | 57.23 | 58.70 | **57.97** |
| tackles_won_per_10min | 8.33 | 9.33 | **8.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.24 | **0.28** |
| closing_down_median_s | 0.04 | 0.04 | **0.04** |
| closing_down_unpressed_pct | 52.05 | 51.93 | **51.99** |
| pressure_share_pct | 26.44 | 29.77 | **28.11** |
| receptions_per_10min | 191 | 169.7 | **180.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.06 | 2.08 | **4.07** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 9 | 11.67 | **10.33** |
| shot_pct_of_high_turnovers | 29.92 | 25.32 | **27.62** |
| shots_within_10s_per_10min | 2.67 | 3.67 | **3.17** |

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
| carrier_episodes_per_10min | 12.33 | 11.33 | **11.83** |
| controlled_player_episodes_per_10min | 94.67 | 89.33 | **92** |
| episodes_per_10min | 126 | 126 | **126** |
| initiated_per_10min | 63.33 | 62.67 | **63** |
| off_ball_episodes_per_10min | 102.3 | 102.3 | **102.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.33 | 22.22 | **37.78** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 3.33 | 4.33 | **3.83** |
| dive.down_max_ticks | 50.33 | 29 | **39.67** |
| dive.down_mean_ticks | 39.95 | 12.17 | **26.06** |
| dive.duration_max_ticks | 76.33 | 50 | **63.17** |
| dive.duration_mean_ticks | 58.33 | 28.69 | **43.51** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 4.76 | 27.78 | **16.27** |
| dive.live_ball_down.airborne_ticks_per_10min | 40.67 | 53.67 | **47.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.33 | 62 | **52.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 7 | **3.50** |
| dive.live_ball_down_ticks | 42.33 | 69 | **55.67** |
| dive.live_ball_down_ticks_per_10min | 42.33 | 69 | **55.67** |
| dive.per_10min | 3.33 | 4.33 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 114.5 | 60.58 | **87.53** |
| excursion_mean_s | 0.92 | 1.00 | **0.96** |
| excursions_gt1s_per_10min | 1.33 | 1.67 | **1.50** |
| gathers | 1.67 | 0.67 | **1.17** |
| goals_conceded | 1 | 1.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.15 | 0.94 | **1.05** |
| hands.hold_mean_s | 0.96 | 2.14 | **1.55** |
| hands.holds | 1.67 | 0.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.36 | 3.87 | **2.61** |
| line_dist_max_m | 7.51 | 7.72 | **7.61** |
| line_dist_mean_m | 4.54 | 4.61 | **4.58** |
| parries | 1.33 | 1.67 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.57 | 0.79 | **0.68** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 5.33 | **4.50** |
| rush_per_10min | 3.67 | 5.33 | **4.50** |
| saves | 3 | 2.33 | **2.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.62 | 20.72 | **19.67** |
| attacking.anchor_dist_m.forward | 22.98 | 22.32 | **22.65** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | **2.21** |
| attacking.anchor_dist_m.midfielder | 15.80 | 16.32 | **16.06** |
| attacking.anchor_dist_shape_m.defender | 15.26 | 16.22 | **15.74** |
| attacking.anchor_dist_shape_m.forward | 17.61 | 17.22 | **17.42** |
| attacking.anchor_dist_shape_m.midfielder | 9.20 | 10.01 | **9.60** |
| attacking.bbox_area_m2 | 1762.0 | 1864.3 | **1813.2** |
| attacking.bbox_depth_m | 39.64 | 39.92 | **39.78** |
| attacking.bbox_width_m | 43.41 | 45.24 | **44.32** |
| attacking.length_m | 39.64 | 39.92 | **39.78** |
| attacking.nearest_mate_mean_m | 11.61 | 11.99 | **11.80** |
| attacking.nearest_mate_p10_m | 5.90 | 5.89 | **5.89** |
| attacking.pct_of_open_play | 47.39 | 52.61 | **50** |
| attacking.stretch_m | 18.58 | 18.93 | **18.76** |
| attacking.width_m | 43.41 | 45.24 | **44.32** |
| defending.anchor_dist_m.defender | 17.11 | 19.06 | **18.08** |
| defending.anchor_dist_m.forward | 26.71 | 24.33 | **25.52** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.47 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.51 | 16.67 | **16.59** |
| defending.anchor_dist_shape_m.defender | 16.20 | 16.78 | **16.49** |
| defending.anchor_dist_shape_m.forward | 18.59 | 17.50 | **18.05** |
| defending.anchor_dist_shape_m.midfielder | 9.09 | 9.90 | **9.49** |
| defending.bbox_area_m2 | 1368.5 | 1454.7 | **1411.6** |
| defending.bbox_depth_m | 35.54 | 36.20 | **35.87** |
| defending.bbox_width_m | 36.99 | 38.25 | **37.62** |
| defending.length_m | 35.54 | 36.20 | **35.87** |
| defending.line_x_std_m | 4.89 | 5.34 | **5.12** |
| defending.line_x_variance_m2 | 46.83 | 49.17 | **48.00** |
| defending.nearest_mate_mean_m | 10.19 | 10.62 | **10.40** |
| defending.nearest_mate_p10_m | 5.70 | 5.76 | **5.73** |
| defending.pct_of_open_play | 52.61 | 47.39 | **50** |
| defending.pct_outfield_behind_ball | 74.51 | 70.38 | **72.45** |
| defending.stretch_m | 16.19 | 16.47 | **16.33** |
| defending.swarm2_pct | 0.11 | 0.58 | **0.35** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.99 | 38.25 | **37.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.67 | 25 | **29.83** |
| counterpress_pct | 53.92 | 58.94 | **56.43** |
| forward_recovery_speed_mps_0_5s | 7.09 | 7.01 | **7.05** |
| forward_sprint_share_0_5s | 66.30 | 65.74 | **66.02** |
| forward_sprint_share_0_5s_7mps | 58.68 | 58.68 | **58.68** |
| forwards_staying_high_mean | 1.41 | 1.57 | **1.49** |
| in_shape_at_turnover_pct | 56.05 | 51.52 | **53.78** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.44 | **6.48** |
| mid_sprint_share_0_5s | 60.31 | 57.93 | **59.12** |
| mid_sprint_share_0_5s_7mps | 51.68 | 48.70 | **50.19** |
| outfield_stamina_end_permille | 903.9 | 901.4 | **902.6** |
| pct_outfield_behind_ball_at_3s | 74.39 | 74.75 | **74.57** |
| pct_outfield_behind_ball_at_6s | 77.52 | 75.07 | **76.29** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 2.70 | 14.57 | **8.64** |
| time_to_shape_s | 0.90 | 1.01 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 12.26 | 21.20 | **16.73** |
| time_to_shape_static_s | 0.76 | 0.75 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.66 | 17.70 | **18.18** |
| cluster_pct | 4.50 | 5.33 | **4.92** |
| depth_m | 38.91 | 38.45 | **38.68** |
| forward_options_mean | 0.56 | 0.65 | **0.61** |
| nearest_option_dist_m | 12.97 | 13.02 | **13.00** |
| open_options_mean | 3.45 | 3.60 | **3.52** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.64 | 67.15 | **66.39** |
| passes_completed_tracked | 117.7 | 138.3 | **128** |
| release_pass_completed_pct | 44.84 | 46.03 | **45.44** |
| releases_per_10min | 4.67 | 6.33 | **5.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 25.76 | 20.77 | **23.26** |
| width_m | 42.96 | 44.59 | **43.78** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.30 | 11.20 | **11.25** |
| accel_gt10_pct | 42.62 | 41.75 | **42.19** |
| accel_mean_mps2 | 11.28 | 11.18 | **11.23** |
| class_time_pct.0 | 6.07 | 6.14 | **6.10** |
| class_time_pct.1 | 3.07 | 3.02 | **3.05** |
| class_time_pct.2 | 70.38 | 69.76 | **70.07** |
| class_time_pct.3 | 20.48 | 21.08 | **20.78** |
| dspeed_max_mps_per_tick | 6.55 | 7.00 | **6.77** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.07 | **4.08** |
| heading_change_pct.0_10 | 98.62 | 98.59 | **98.60** |
| heading_change_pct.10_45 | 1.38 | 1.40 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.66 | 7.17 | **6.91** |
| lateral_accel_mean_mps2 | 7.22 | 7.02 | **7.12** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.11 | 114.0 | **106.5** |
| side_flips_by_class.0_share_pct | 35.55 | 38.76 | **37.15** |
| side_flips_by_class.1_per_player_min | 36.69 | 37.78 | **37.24** |
| side_flips_by_class.1_share_pct | 6.65 | 6.33 | **6.49** |
| side_flips_by_class.2_per_player_min | 10.75 | 10.98 | **10.87** |
| side_flips_by_class.2_share_pct | 44.69 | 42.42 | **43.55** |
| side_flips_by_class.3_per_player_min | 10.87 | 10.75 | **10.81** |
| side_flips_by_class.3_share_pct | 13.11 | 12.50 | **12.80** |
| side_flips_cause.desired_per_player_min | 6.10 | 7.08 | **6.59** |
| side_flips_cause.filter_per_player_min | 9.24 | 9.40 | **9.32** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.79 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.78 | 0.78 | **0.78** |
| side_flips_per_player_min | 16.94 | 18.05 | **17.49** |
| side_flips_schmitt_per_player_min | 36.16 | 35.51 | **35.83** |
| side_flips_speed_ge3_per_player_min | 18.34 | 19.92 | **19.13** |
| side_flips_speed_lt3_per_player_min | 11.53 | 11.00 | **11.27** |
| speed_oscillation_pct | 3.53 | 3.68 | **3.61** |
| turn_rate_mean_deg_per_s | 88.40 | 86.16 | **87.28** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.41 | **0.40** |
| correction_vel_corrected_p99_mps | 12.42 | 12.53 | **12.48** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.25 | 13.24 | **13.25** |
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
| cruise_over72_pct | 43.81 | 44.78 | **44.30** |
| dual_chaser_pct_of_loose | 15.50 | 16.62 | **16.06** |
| dual_chaser_ticks_per_min | 351.5 | 377.4 | **364.4** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.23 | 0 | **0.12** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.19** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 25.33 | **23.83** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 21.67 | 21 | **21.33** |
| headers_shot | 0.67 | 3.33 | **2** |
| jumps_gk | 3.67 | 5.33 | **4.50** |
| jumps_outfield | 57.67 | 59 | **58.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.78 | 35.87 | 31-46 |
| width_m | 44.32 | 37.62 | 35-48 |
| stretch_m | 18.76 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.80 | 10.40 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.89 | 5.73 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 25 / 28 | 23 / 20 | 19 / 28 |
| aerial.headers_clear | 0 / 0 | 0 / 1 | 0 / 2 |
| aerial.headers_pass | 25 / 22 | 21 / 18 | 19 / 23 |
| aerial.headers_shot | 0 / 6 | 2 / 1 | 0 / 3 |
| aerial.jumps_gk | 6 / 5 | 3 / 7 | 2 / 4 |
| aerial.jumps_outfield | 62 / 57 | 56 / 58 | 55 / 62 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.correction_vel_corrected_p50_mps | 0.39 / 0.43 | 0.44 / 0.42 | 0.37 / 0.37 |
| collision.correction_vel_corrected_p99_mps | 13.11 / 14.00 | 11.75 / 12.84 | 12.40 / 10.76 |
| collision.correction_vel_corrected_pct | 0.05 / 0.05 | 0.05 / 0.05 | 0.05 / 0.05 |
| collision.correction_vel_max_mps | 13.41 / 14.08 | 13.58 / 13.31 | 12.76 / 12.34 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 / 0.03 | 0.03 / 0.03 | 0.03 / 0.03 |
| collision.opponent.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.max_cm | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| contact.carrier_episodes_per_10min | 16 / 12 | 10 / 12 | 11 / 10 |
| contact.controlled_player_episodes_per_10min | 98 / 101 | 95 / 79 | 91 / 88 |
| contact.episodes_per_10min | 133 / 133 | 127 / 127 | 118 / 118 |
| contact.initiated_per_10min | 73 / 60 | 55 / 72 | 62 / 56 |
| contact.off_ball_episodes_per_10min | 105 / 105 | 105 / 105 | 97 / 97 |
| coord.cruise_over72_pct | 44.29 / 43.31 | 43.98 / 45.43 | 43.17 / 45.61 |
| coord.dual_chaser_pct_of_loose | 17.64 / 14.62 | 11.33 / 19.94 | 17.53 / 15.29 |
| coord.dual_chaser_ticks_per_min | 393.3 / 326 | 258.6 / 455.1 | 402.5 / 351.1 |
| coord.engagers3_pct_of_carrier_ticks | 0.10 / 0 | 0 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 0.70 / 0 | 0 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.21 / 0.05 | 0.06 / 0.41 | 0.28 / 0.11 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 5 | 4 / 4 |
| def.interception_events_per_10min | 23 / 27 | 32 / 28 | 30 / 27 |
| def.interceptions_per_10min | 30 / 33 | 35 / 29 | 37 / 33 |
| def.tackle_attempts_per_10min | 16 / 16 | 13 / 14 | 14 / 18 |
| def.tackle_success_pct | 75 / 56.25 | 53.85 / 64.29 | 42.86 / 55.56 |
| def.tackles_won_per_10min | 12 / 9 | 7 / 9 | 6 / 10 |
| gk.catch_share_pct | 60 / 0 | 50 / 66.67 | 50 / 0 |
| gk.catches | 3 / 0 | 1 / 2 | 1 / 0 |
| gk.claims_non_save | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.count | 7 / 3 | 1 / 6 | 2 / 4 |
| gk.dive.down_max_ticks | 59 / 9 | 31 / 58 | 61 / 20 |
| gk.dive.down_mean_ticks | 32.86 / 3 | 31 / 22.50 | 56 / 11 |
| gk.dive.duration_max_ticks | 94 / 29 | 39 / 93 | 96 / 28 |
| gk.dive.duration_mean_ticks | 50 / 24.33 | 39 / 38 | 86 / 23.75 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 1 / 0 | 0 / 1 | 1 / 0 |
| gk.dive.in_goal_scored_pct | 14.29 / 33.33 | 0 / 0 | 0 / 50 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 86 / 30 | 0 / 77 | 36 / 54 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 91 / 35 | 0 / 95 | 36 / 56 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 0 / 3 | 0 / 14 | 0 / 4 |
| gk.dive.live_ball_down_ticks | 91 / 38 | 0 / 109 | 36 / 60 |
| gk.dive.live_ball_down_ticks_per_10min | 91 / 38 | 0 / 109 | 36 / 60 |
| gk.dive.per_10min | 7 / 3 | 1 / 6 | 2 / 4 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 101.4 / 55 | 75 / 75 | 167 / 51.75 |
| gk.excursion_mean_s | 0.96 / 1.37 | 1.15 / 0.68 | 0.66 / 0.94 |
| gk.excursions_gt1s_per_10min | 2 / 3 | 1 / 0 | 1 / 2 |
| gk.gathers | 3 / 0 | 1 / 2 | 1 / 0 |
| gk.goals_conceded | 3 / 1 | 0 / 1 | 0 / 3 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 1 | 0 / 1 | 0 / 2 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt6s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt8s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.hold_max_s | 2.52 / 0 | 0.47 / 2.83 | 0.47 / 0 |
| gk.hands.hold_mean_s | 1.93 / NaN | 0.47 / 2.14 | 0.47 / NaN |
| gk.hands.holds | 3 / 0 | 1 / 2 | 1 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 4.08 / 3.10 | 0 / 4.03 | 0 / 4.47 |
| gk.line_dist_max_m | 7.92 / 7.74 | 6.71 / 7.46 | 7.89 / 7.97 |
| gk.line_dist_mean_m | 4.47 / 4.68 | 4.63 / 4.48 | 4.53 / 4.67 |
| gk.parries | 2 / 3 | 1 / 1 | 1 / 1 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.pct_outside_6yd | 1.12 / 0.68 | 0.38 / 0.91 | 0.22 / 0.79 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 7 / 3 | 2 / 8 | 2 / 5 |
| gk.rush_per_10min | 7 / 3 | 2 / 8 | 2 / 5 |
| gk.saves | 5 / 3 | 2 / 3 | 2 / 1 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 1 / 3 | 1 / 0 | 3 / 0 |
| match.offsides | 0 / 0 | 0 / 0 | 0 / 0 |
| match.passes_completed_pct | 80 / 81.91 | 76.76 / 77.20 | 81.25 / 80.33 |
| match.possession_pct | 50.58 / 49.42 | 53.07 / 46.93 | 50.81 / 49.19 |
| match.shots | 6 / 12 | 9 / 4 | 5 / 5 |
| match.shots_on_target | 2 / 7 | 4 / 2 | 2 / 2 |
| move.accel_from_pos_mean_mps2 | 11.38 / 11.13 | 11.10 / 11.17 | 11.43 / 11.29 |
| move.accel_gt10_pct | 42.83 / 41.32 | 41.77 / 41.60 | 43.28 / 42.32 |
| move.accel_mean_mps2 | 11.36 / 11.10 | 11.08 / 11.15 | 11.40 / 11.28 |
| move.class_time_pct.0 | 6.00 / 6.12 | 5.95 / 6.19 | 6.26 / 6.10 |
| move.class_time_pct.1 | 3.12 / 2.89 | 3.18 / 3.12 | 2.92 / 3.06 |
| move.class_time_pct.2 | 71.01 / 68.77 | 70.24 / 70.18 | 69.90 / 70.31 |
| move.class_time_pct.3 | 19.88 / 22.21 | 20.63 / 20.51 | 20.92 / 20.53 |
| move.dspeed_max_mps_per_tick | 6.48 / 7.60 | 6.63 / 6.82 | 6.53 / 6.57 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.07 / 4.09 | 4.10 / 4.08 | 4.06 / 4.04 |
| move.heading_change_pct.0_10 | 98.52 / 98.57 | 98.68 / 98.59 | 98.65 / 98.63 |
| move.heading_change_pct.10_45 | 1.48 / 1.42 | 1.32 / 1.41 | 1.34 / 1.37 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.00 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0.00 / 0.00 | 0.00 / 0.00 | 0 / 0 |
| move.heading_sign_flips_per_player_min | 6.81 / 7.08 | 6.71 / 7.29 | 6.46 / 7.13 |
| move.lateral_accel_mean_mps2 | 7.22 / 7.00 | 7.18 / 6.95 | 7.25 / 7.12 |
| move.reversals_per_player_min | 0.01 / 0.01 | 0.01 / 0.01 | 0 / 0 |
| move.side_flips_by_class.0_per_player_min | 92.30 / 113.0 | 105.8 / 111.0 | 99.19 / 117.9 |
| move.side_flips_by_class.0_share_pct | 32.45 / 39.93 | 36.72 / 37.25 | 37.47 / 39.10 |
| move.side_flips_by_class.1_per_player_min | 40.56 / 37.06 | 34.65 / 36.76 | 34.87 / 39.52 |
| move.side_flips_by_class.1_share_pct | 7.41 / 6.19 | 6.41 / 6.22 | 6.14 / 6.57 |
| move.side_flips_by_class.2_per_player_min | 11.19 / 10.59 | 10.64 / 11.39 | 10.42 / 10.96 |
| move.side_flips_by_class.2_share_pct | 46.56 / 42.03 | 43.56 / 43.36 | 43.94 / 41.87 |
| move.side_flips_by_class.3_per_player_min | 11.67 / 9.25 | 11.06 / 11.84 | 9.87 / 11.16 |
| move.side_flips_by_class.3_share_pct | 13.59 / 11.86 | 13.30 / 13.17 | 12.45 / 12.46 |
| move.side_flips_cause.desired_per_player_min | 5.76 / 6.73 | 6.39 / 7.41 | 6.16 / 7.11 |
| move.side_flips_cause.filter_per_player_min | 9.65 / 8.97 | 9.17 / 9.50 | 8.90 / 9.73 |
| move.side_flips_cause.limiter_per_player_min | 0.77 / 0.85 | 0.88 / 0.72 | 0.80 / 0.82 |
| move.side_flips_cause.sampler_per_player_min | 0.89 / 0.79 | 0.72 / 0.80 | 0.72 / 0.74 |
| move.side_flips_per_player_min | 17.07 / 17.33 | 17.16 / 18.43 | 16.58 / 18.40 |
| move.side_flips_schmitt_per_player_min | 35.87 / 34.87 | 36.46 / 35.20 | 36.14 / 36.44 |
| move.side_flips_speed_ge3_per_player_min | 18.21 / 19.47 | 18.73 / 20.11 | 18.07 / 20.17 |
| move.side_flips_speed_lt3_per_player_min | 12.54 / 9.54 | 11.23 / 12.03 | 10.82 / 11.44 |
| move.speed_oscillation_pct | 3.57 / 3.64 | 3.41 / 3.70 | 3.62 / 3.69 |
| move.turn_rate_mean_deg_per_s | 89.41 / 86.69 | 87.63 / 85.42 | 88.16 / 86.37 |
| pass.attempts_per_10min | 147 / 182 | 137 / 186 | 169 / 177 |
| pass.clearances_per_10min | 9 / 4 | 5 / 8 | 6 / 2 |
| pass.completion.ground_pct | 93.10 / 90.91 | 85.19 / 90.41 | 94.12 / 96.72 |
| pass.completion.lofted_pct | 25 / 44.90 | 60.53 / 23.91 | 33.33 / 33.33 |
| pass.completion.switch_pct | NaN / NaN | NaN / NaN | 100 / 0 |
| pass.completion.through_pct | 84.21 / 91.04 | 82.22 / 95.52 | 87.69 / 88.71 |
| pass.completion_pct | 74.83 / 78.57 | 77.37 / 75.81 | 78.70 / 74.58 |
| pass.forward_share_pct | 63.95 / 63.74 | 64.23 / 64.52 | 67.46 / 59.89 |
| pass.ground_share_pct | 39.46 / 36.26 | 39.42 / 39.25 | 40.24 / 34.46 |
| pass.intercepted_pct | 22.45 / 16.48 | 21.17 / 18.82 | 19.53 / 20.90 |
| pass.lofted_share_pct | 21.77 / 26.92 | 27.74 / 24.73 | 21.30 / 30.51 |
| pass.mean_length_m | 15.49 / 16.17 | 16.53 / 16.70 | 16.19 / 17.08 |
| pass.restart_passes_per_10min | 5 / 5 | 5 / 7 | 6 / 6 |
| pass.switch_share_pct | 0 / 0 | 0 / 0 | 1.18 / 1.13 |
| pass.through_share_pct | 38.78 / 36.81 | 32.85 / 36.02 | 38.46 / 35.03 |
| press.closing_down_mean_s | 0.32 / 0.19 | 0.22 / 0.23 | 0.39 / 0.30 |
| press.closing_down_median_s | 0.02 / 0 | 0.07 / 0.05 | 0.03 / 0.07 |
| press.closing_down_unpressed_pct | 49.74 / 58.90 | 58.64 / 47.71 | 47.78 / 49.18 |
| press.pressure_share_pct | 28.81 / 22.92 | 26.01 / 34.76 | 24.50 / 31.64 |
| press.receptions_per_10min | 196 / 165 | 195 / 157 | 182 / 187 |
| punish.goal_pct_of_high_turnovers | 0 / 6.25 | 0 / 0 | 18.18 / 0 |
| punish.goals_within_10s_per_10min | 0 / 1 | 0 / 0 | 2 / 0 |
| punish.high_turnovers_won_per_10min | 8 / 16 | 8 / 9 | 11 / 10 |
| punish.shot_pct_of_high_turnovers | 37.50 / 43.75 | 25 / 22.22 | 27.27 / 10 |
| punish.shots_within_10s_per_10min | 3 / 8 | 2 / 2 | 3 / 1 |
| ref.advantages_played | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.challenge_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.double_touch_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.other_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_awarded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.attacking.anchor_dist_m.defender | 17.31 / 22.21 | 20.98 / 16.77 | 17.57 / 23.19 |
| shape.attacking.anchor_dist_m.forward | 26.63 / 24.10 | 20.52 / 22.06 | 21.79 / 20.81 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.22 / 2.22 | 2.22 / 2.19 | 2.20 / 2.23 |
| shape.attacking.anchor_dist_m.midfielder | 15.06 / 16.20 | 15.55 / 17.50 | 16.80 / 15.26 |
| shape.attacking.anchor_dist_shape_m.defender | 14.84 / 16.79 | 16.20 / 13.50 | 14.73 / 18.38 |
| shape.attacking.anchor_dist_shape_m.forward | 20.21 / 19.97 | 16.58 / 16.08 | 16.04 / 15.61 |
| shape.attacking.anchor_dist_shape_m.midfielder | 7.62 / 9.72 | 8.93 / 11.63 | 11.04 / 8.67 |
| shape.attacking.bbox_area_m2 | 1673.3 / 1904.3 | 1821.9 / 1922.3 | 1791.0 / 1766.2 |
| shape.attacking.bbox_depth_m | 38.25 / 40.89 | 40.71 / 40.88 | 39.95 / 37.99 |
| shape.attacking.bbox_width_m | 42.53 / 45.24 | 43.89 / 45.52 | 43.82 / 44.95 |
| shape.attacking.length_m | 38.25 / 40.89 | 40.71 / 40.88 | 39.95 / 37.99 |
| shape.attacking.nearest_mate_mean_m | 11.32 / 12.13 | 11.84 / 12.06 | 11.68 / 11.79 |
| shape.attacking.nearest_mate_p10_m | 5.75 / 6.14 | 6.31 / 5.51 | 5.63 / 6.03 |
| shape.attacking.pct_of_open_play | 48.00 / 52.00 | 46.39 / 53.61 | 47.77 / 52.23 |
| shape.attacking.stretch_m | 18.05 / 19.14 | 19.11 / 19.18 | 18.58 / 18.48 |
| shape.attacking.width_m | 42.53 / 45.24 | 43.89 / 45.52 | 43.82 / 44.95 |
| shape.defending.anchor_dist_m.defender | 16.02 / 19.89 | 19.12 / 15.97 | 16.19 / 21.31 |
| shape.defending.anchor_dist_m.forward | 29.09 / 26.34 | 24.09 / 24.20 | 26.94 / 22.46 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 / 2.42 | 2.51 / 2.55 | 2.43 / 2.45 |
| shape.defending.anchor_dist_m.midfielder | 16.24 / 16.10 | 15.47 / 18.37 | 17.81 / 15.55 |
| shape.defending.anchor_dist_shape_m.defender | 15.56 / 16.78 | 17.41 / 14.84 | 15.64 / 18.73 |
| shape.defending.anchor_dist_shape_m.forward | 20.06 / 20.08 | 17.97 / 16.65 | 17.76 / 15.76 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.92 / 9.34 | 8.79 / 11.66 | 10.57 / 8.69 |
| shape.defending.bbox_area_m2 | 1345.3 / 1471.2 | 1418.1 / 1484.1 | 1342.0 / 1408.7 |
| shape.defending.bbox_depth_m | 35.09 / 36.31 | 37.09 / 36.86 | 34.46 / 35.42 |
| shape.defending.bbox_width_m | 36.91 / 38.56 | 36.84 / 38.27 | 37.24 / 37.92 |
| shape.defending.length_m | 35.09 / 36.31 | 37.09 / 36.86 | 34.46 / 35.42 |
| shape.defending.line_x_std_m | 4.70 / 5.46 | 4.95 / 5.50 | 5.03 / 5.07 |
| shape.defending.line_x_variance_m2 | 42.13 / 51.25 | 49.59 / 50.44 | 48.79 / 45.83 |
| shape.defending.nearest_mate_mean_m | 10.24 / 10.79 | 10.35 / 10.65 | 9.97 / 10.41 |
| shape.defending.nearest_mate_p10_m | 5.57 / 6.20 | 6.01 / 5.38 | 5.53 / 5.71 |
| shape.defending.pct_of_open_play | 52.00 / 48.00 | 53.61 / 46.39 | 52.23 / 47.77 |
| shape.defending.pct_outfield_behind_ball | 71.30 / 73.72 | 79.14 / 64.78 | 73.10 / 72.65 |
| shape.defending.stretch_m | 16.00 / 16.52 | 16.44 / 16.70 | 16.13 / 16.19 |
| shape.defending.swarm2_pct | 0.04 / 0.03 | 0.15 / 0.94 | 0.14 / 0.77 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 36.91 / 38.56 | 36.84 / 38.27 | 37.24 / 37.92 |
| shot.count | 6 / 12 | 9 / 4 | 5 / 5 |
| shot.goals_per_shot | 0.17 / 0.25 | 0.11 / 0 | 0.60 / 0 |
| shot.mean_distance_m | 11.25 / 14.42 | 14.18 / 8.06 | 12.29 / 14.04 |
| shot.outside_box_pct | 0 / 16.67 | 22.22 / 0 | 0 / 0 |
| shot.penalties | 0 / 0 | 0 / 0 | 0 / 0 |
| shot.per_10min | 6 / 12 | 9 / 4 | 5 / 5 |
| shot.sot_pct | 33.33 / 58.33 | 44.44 / 50 | 40 / 40 |
| shot.xg | 1.12 / 1.63 | 1.11 / 1.08 | 0.74 / 0.67 |
| shot.xg_per_10min | 1.12 / 1.63 | 1.11 / 1.08 | 0.74 / 0.67 |
| shot.xg_per_shot | 0.19 / 0.14 | 0.12 / 0.27 | 0.15 / 0.13 |
| support.carrier_pct_of_open_play | 18.29 / 18.82 | 19.35 / 16.47 | 18.33 / 17.82 |
| support.cluster_pct | 3.04 / 3.47 | 3.53 / 7.84 | 6.94 / 4.69 |
| support.depth_m | 37.54 / 39.65 | 40.29 / 39.47 | 38.92 / 36.22 |
| support.forward_options_mean | 0.60 / 0.52 | 0.36 / 0.85 | 0.72 / 0.58 |
| support.nearest_option_dist_m | 13.37 / 13.52 | 12.66 / 12.24 | 12.89 / 13.30 |
| support.open_options_mean | 3.92 / 3.27 | 2.95 / 3.75 | 3.48 / 3.77 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 72.57 / 65.49 | 59.43 / 71.33 | 64.93 / 64.62 |
| support.passes_completed_tracked | 113 / 142 | 106 / 143 | 134 / 130 |
| support.release_pass_completed_pct | 25 / 42.86 | 66.67 / 66.67 | 42.86 / 28.57 |
| support.releases_per_10min | 4 / 7 | 3 / 3 | 7 / 9 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 0 / 0 | 1 / 1 | 2 / 0 |
| support.ticks_with_le1_option_pct | 20.47 / 23.06 | 33.14 / 20.88 | 23.66 / 18.38 |
| support.width_m | 42.68 / 44.11 | 43.13 / 45.24 | 43.08 / 44.42 |
| trans.count_per_10min | 36 / 24 | 37 / 25 | 31 / 26 |
| trans.counterpress_pct | 55.56 / 66.67 | 51.35 / 64 | 54.84 / 46.15 |
| trans.forward_recovery_speed_mps_0_5s | 6.92 / 6.90 | 7.37 / 7.07 | 6.99 / 7.05 |
| trans.forward_sprint_share_0_5s | 63.27 / 65.58 | 71.31 / 65.47 | 64.34 / 66.16 |
| trans.forward_sprint_share_0_5s_7mps | 55.26 / 58.39 | 64.95 / 58.72 | 55.82 / 58.94 |
| trans.forwards_staying_high_mean | 1.33 / 1.29 | 1.07 / 2.25 | 1.82 / 1.18 |
| trans.in_shape_at_turnover_pct | 33.33 / 54.55 | 73.53 / 50 | 61.29 / 50 |
| trans.mid_recovery_speed_mps_0_5s | 6.41 / 6.11 | 6.54 / 6.68 | 6.61 / 6.54 |
| trans.mid_sprint_share_0_5s | 58.85 / 51.78 | 60.54 / 63.70 | 61.55 / 58.31 |
| trans.mid_sprint_share_0_5s_7mps | 49.87 / 43.04 | 52.21 / 53.36 | 52.95 / 49.70 |
| trans.outfield_stamina_end_permille | 892 / 906 | 914.2 / 903.1 | 905.4 / 895 |
| trans.pct_outfield_behind_ball_at_3s | 66.92 / 75.29 | 80.74 / 70.62 | 75.50 / 78.33 |
| trans.pct_outfield_behind_ball_at_6s | 80.00 / 77.14 | 88.00 / 66.25 | 64.55 / 81.82 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 0 / 8.33 | 8.11 / 20 | 0 / 15.38 |
| trans.time_to_shape_s | 1.39 / 0.71 | 0.55 / 1.48 | 0.76 / 0.83 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 22.22 / 16.67 | 8.11 / 20 | 6.45 / 26.92 |
| trans.time_to_shape_static_s | 1.07 / 0.56 | 0.55 / 0.91 | 0.65 / 0.78 |

GK scenario field: not present in the public state.

## 5v5 autopilot-world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6d65fb8cd43abbd8` | 4-8 |
| 2 | `aa9db6a9d8fb66c8` | 4-11 |
| 3 | `2467ba38018aa36d` | 2-10 |

Match meta (mean over seeds): goals_total = 13, open_play_minutes = 10, open_play_pct_of_ticks = 86.62, shots_total = 31.33, ticks_simulated = 41566.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 3.33 | 9.67 | **6.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 78.75 | 82.59 | **80.67** |
| possession_pct | 58.24 | 41.76 | **50** |
| shots | 9 | 22.33 | **15.67** |
| shots_on_target | 6.67 | 12.67 | **9.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 22.33 | **15.67** |
| goals_per_shot | 0.41 | 0.44 | **0.43** |
| mean_distance_m | 9.13 | 7.32 | **8.23** |
| outside_box_pct | 9.72 | 8.06 | **8.89** |
| penalties | 0 | 0 | **0** |
| per_10min | 9 | 22.33 | **15.67** |
| sot_pct | 79.17 | 57.45 | **68.31** |
| xg | 2.17 | 8.01 | **5.09** |
| xg_per_10min | 2.17 | 8.01 | **5.09** |
| xg_per_shot | 0.24 | 0.35 | **0.30** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 211.3 | 140.7 | **176** |
| clearances_per_10min | 9.67 | 4.67 | **7.17** |
| completion.ground_pct | 76.19 | 91.42 | **83.80** |
| completion.lofted_pct | 57.91 | 31.71 | **44.81** |
| completion.switch_pct | 75 | 30.56 | **52.78** |
| completion.through_pct | 87.20 | 87.98 | **87.59** |
| completion_pct | 76.88 | 81.07 | **78.97** |
| forward_share_pct | 52.27 | 50.63 | **51.45** |
| ground_share_pct | 59.19 | 56.05 | **57.62** |
| intercepted_pct | 14.78 | 17.50 | **16.14** |
| lofted_share_pct | 14.24 | 16.40 | **15.32** |
| mean_length_m | 11.78 | 12.02 | **11.90** |
| restart_passes_per_10min | 21.67 | 24.33 | **23** |
| switch_share_pct | 0.49 | 2.60 | **1.54** |
| through_share_pct | 26.57 | 27.56 | **27.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 27 | **24.17** |
| interceptions_per_10min | 24.33 | 31 | **27.67** |
| tackle_attempts_per_10min | 56 | 32.33 | **44.17** |
| tackle_success_pct | 70.57 | 86.35 | **78.46** |
| tackles_won_per_10min | 39.67 | 28 | **33.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.14 | 0.17 | **0.16** |
| closing_down_median_s | 0.02 | 0 | **0.01** |
| closing_down_unpressed_pct | 26.05 | 44.61 | **35.33** |
| pressure_share_pct | 62.76 | 36.32 | **49.54** |
| receptions_per_10min | 192 | 224 | **208** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.19 | 22.73 | **15.46** |
| goals_within_10s_per_10min | 2 | 6 | **4** |
| high_turnovers_won_per_10min | 23.67 | 26.67 | **25.17** |
| shot_pct_of_high_turnovers | 28.25 | 51.67 | **39.96** |
| shots_within_10s_per_10min | 6.67 | 14.33 | **10.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.33 | **0.67** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23.67 | 181.3 | **102.5** |
| controlled_player_episodes_per_10min | 265 | 265.7 | **265.3** |
| episodes_per_10min | 296.7 | 296.7 | **296.7** |
| initiated_per_10min | 238 | 58.67 | **148.3** |
| off_ball_episodes_per_10min | 91.67 | 91.67 | **91.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.33 | 73.61 | **58.47** |
| catches | 2 | 5.33 | **3.67** |
| claims_non_save | 28.67 | 1 | **14.83** |
| dive.count | 19.33 | 7.33 | **13.33** |
| dive.down_max_ticks | 48.67 | 50 | **49.33** |
| dive.down_mean_ticks | 25.37 | 27.29 | **26.33** |
| dive.duration_max_ticks | 74 | 76 | **75** |
| dive.duration_mean_ticks | 32.83 | 37.93 | **35.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 25.54 | 26.19 | **25.87** |
| dive.live_ball_down.airborne_ticks_per_10min | 157 | 64 | **110.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 164 | 65.33 | **114.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 4 | **5** |
| dive.live_ball_down_ticks | 170 | 69.33 | **119.7** |
| dive.live_ball_down_ticks_per_10min | 170 | 69.33 | **119.7** |
| dive.per_10min | 19.33 | 7.33 | **13.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.75 | 78.58 | **73.16** |
| excursion_mean_s | 0.76 | 0.58 | **0.67** |
| excursions_gt1s_per_10min | 2.67 | 0 | **1.33** |
| gathers | 30.67 | 6.33 | **18.50** |
| goals_conceded | 9.67 | 3.33 | **6.50** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.77 | 2.46 | **2.11** |
| hands.hold_mean_s | 0.99 | 1.23 | **1.11** |
| hands.holds | 4 | 6 | **5** |
| line_dist_at_conceded_shot_mean_m | 3.10 | 2.58 | **2.84** |
| line_dist_max_m | 9.55 | 6.61 | **8.08** |
| line_dist_mean_m | 3.02 | 3.10 | **3.06** |
| parries | 2 | 2 | **2** |
| parry_central_rest_pct | 11.11 | 0 | **5.56** |
| pct_outside_6yd | 1.44 | 0.15 | **0.79** |
| pct_outside_box | 0.02 | 0 | **0.01** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 10 | 1.33 | **5.67** |
| rush_per_10min | 10 | 1.33 | **5.67** |
| saves | 4.33 | 7.33 | **5.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.02 | 9.38 | **8.70** |
| attacking.anchor_dist_m.forward | 12.42 | 13.15 | **12.79** |
| attacking.anchor_dist_m.goalkeeper | 1.38 | 1.21 | **1.30** |
| attacking.anchor_dist_m.midfielder | 12.73 | 14.05 | **13.39** |
| attacking.anchor_dist_shape_m.defender | 7.34 | 7.75 | **7.54** |
| attacking.anchor_dist_shape_m.forward | 9.15 | 10.06 | **9.61** |
| attacking.anchor_dist_shape_m.midfielder | 9.43 | 8.94 | **9.18** |
| attacking.bbox_area_m2 | 460.2 | 353.6 | **406.9** |
| attacking.bbox_depth_m | 21.90 | 20.71 | **21.30** |
| attacking.bbox_width_m | 20.13 | 16.49 | **18.31** |
| attacking.length_m | 21.90 | 20.71 | **21.30** |
| attacking.nearest_mate_mean_m | 12.26 | 10.86 | **11.56** |
| attacking.nearest_mate_p10_m | 4.30 | 3.87 | **4.09** |
| attacking.pct_of_open_play | 59.85 | 40.15 | **50** |
| attacking.stretch_m | 11.00 | 9.81 | **10.40** |
| attacking.width_m | 20.13 | 16.49 | **18.31** |
| defending.anchor_dist_m.defender | 7.74 | 8.72 | **8.23** |
| defending.anchor_dist_m.forward | 15.93 | 12.71 | **14.32** |
| defending.anchor_dist_m.goalkeeper | 1.48 | 1.31 | **1.39** |
| defending.anchor_dist_m.midfielder | 12.54 | 11.00 | **11.77** |
| defending.anchor_dist_shape_m.defender | 8.53 | 8.17 | **8.35** |
| defending.anchor_dist_shape_m.forward | 10.95 | 9.34 | **10.14** |
| defending.anchor_dist_shape_m.midfielder | 8.28 | 7.57 | **7.92** |
| defending.bbox_area_m2 | 323.1 | 310.4 | **316.7** |
| defending.bbox_depth_m | 17.81 | 18.62 | **18.22** |
| defending.bbox_width_m | 17.91 | 16.58 | **17.24** |
| defending.length_m | 17.81 | 18.62 | **18.22** |
| defending.line_x_std_m | 5.77 | 4.73 | **5.25** |
| defending.line_x_variance_m2 | 52.98 | 36.46 | **44.72** |
| defending.nearest_mate_mean_m | 10.41 | 10.47 | **10.44** |
| defending.nearest_mate_p10_m | 3.92 | 4.49 | **4.21** |
| defending.pct_of_open_play | 40.15 | 59.85 | **50** |
| defending.pct_outfield_behind_ball | 59.93 | 76.55 | **68.24** |
| defending.stretch_m | 9.36 | 9.20 | **9.28** |
| defending.swarm2_pct | 1.78 | 1.26 | **1.52** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.91 | 16.58 | **17.24** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 56 | 55 | **55.50** |
| counterpress_pct | 65.44 | 58.45 | **61.95** |
| forward_recovery_speed_mps_0_5s | 6.50 | 6.28 | **6.39** |
| forward_sprint_share_0_5s | 61.73 | 56.55 | **59.14** |
| forward_sprint_share_0_5s_7mps | 50.88 | 44.94 | **47.91** |
| forwards_staying_high_mean | 0.83 | 0.45 | **0.64** |
| in_shape_at_turnover_pct | 61.17 | 42.90 | **52.04** |
| mid_recovery_speed_mps_0_5s | 6.54 | 6.34 | **6.44** |
| mid_sprint_share_0_5s | 63.08 | 59.00 | **61.04** |
| mid_sprint_share_0_5s_7mps | 52.09 | 48.61 | **50.35** |
| outfield_stamina_end_permille | 970.9 | 954.3 | **962.6** |
| pct_outfield_behind_ball_at_3s | 51.94 | 66.96 | **59.45** |
| pct_outfield_behind_ball_at_6s | 56.49 | 79.58 | **68.04** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 32.41 | 25.37 | **28.89** |
| time_to_shape_s | 0.60 | 0.64 | **0.62** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 44.80 | 42.81 | **43.81** |
| time_to_shape_static_s | 0.44 | 0.37 | **0.40** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.83 | 16.18 | **17.00** |
| cluster_pct | 3.97 | 7.50 | **5.74** |
| depth_m | 21.65 | 22.15 | **21.90** |
| forward_options_mean | 0.40 | 0.14 | **0.27** |
| nearest_option_dist_m | 12.89 | 11.94 | **12.42** |
| open_options_mean | 1.20 | 0.70 | **0.95** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.08 | 46.17 | **56.62** |
| passes_completed_tracked | 147.3 | 110.7 | **129** |
| release_pass_completed_pct | 55.56 | 60.71 | **58.13** |
| releases_per_10min | 4.67 | 8.33 | **6.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4 | 5 | **4.50** |
| ticks_with_le1_option_pct | 57.96 | 76.62 | **67.29** |
| width_m | 17.39 | 15.66 | **16.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.89 | 14.15 | **14.52** |
| accel_gt10_pct | 50.13 | 47.27 | **48.70** |
| accel_mean_mps2 | 14.74 | 13.97 | **14.36** |
| class_time_pct.0 | 16.28 | 11.24 | **13.76** |
| class_time_pct.1 | 9.77 | 8.43 | **9.10** |
| class_time_pct.2 | 57.70 | 62.40 | **60.05** |
| class_time_pct.3 | 16.25 | 17.93 | **17.09** |
| dspeed_max_mps_per_tick | 6.42 | 6.92 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 5.02 | 4.99 | **5.01** |
| heading_change_pct.0_10 | 97.33 | 97.37 | **97.35** |
| heading_change_pct.10_45 | 2.66 | 2.62 | **2.64** |
| heading_change_pct.45_90 | 0.02 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 29.81 | 13.48 | **21.65** |
| lateral_accel_mean_mps2 | 9.10 | 8.91 | **9.01** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 304.6 | 120.2 | **212.4** |
| side_flips_by_class.0_share_pct | 64.25 | 43.53 | **53.89** |
| side_flips_by_class.1_per_player_min | 142.7 | 29.29 | **86.02** |
| side_flips_by_class.1_share_pct | 18.22 | 7.98 | **13.10** |
| side_flips_by_class.2_per_player_min | 19.01 | 20.05 | **19.53** |
| side_flips_by_class.2_share_pct | 14.26 | 40.47 | **27.37** |
| side_flips_by_class.3_per_player_min | 15.63 | 13.82 | **14.72** |
| side_flips_by_class.3_share_pct | 3.26 | 8.02 | **5.64** |
| side_flips_cause.desired_per_player_min | 64.59 | 14.02 | **39.31** |
| side_flips_cause.filter_per_player_min | 8.68 | 13.15 | **10.92** |
| side_flips_cause.limiter_per_player_min | 2.53 | 1.80 | **2.16** |
| side_flips_cause.sampler_per_player_min | 1.16 | 2.05 | **1.61** |
| side_flips_per_player_min | 76.96 | 31.02 | **53.99** |
| side_flips_schmitt_per_player_min | 40.77 | 39.12 | **39.94** |
| side_flips_speed_ge3_per_player_min | 103.2 | 40.66 | **71.95** |
| side_flips_speed_lt3_per_player_min | 17.62 | 12.28 | **14.95** |
| speed_oscillation_pct | 5.80 | 5.59 | **5.69** |
| turn_rate_mean_deg_per_s | 116.1 | 114.1 | **115.1** |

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
| correction_vel_corrected_p50_mps | 2.76 | 0.34 | **1.55** |
| correction_vel_corrected_p99_mps | 12.46 | 13.56 | **13.01** |
| correction_vel_corrected_pct | 0.30 | 0.15 | **0.22** |
| correction_vel_max_mps | 13.90 | 14.21 | **14.05** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.23 | 0.09 | **0.16** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.05 | 0 | **0.02** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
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
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 13.68 | 13.68 | **13.68** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.32 | 36.97 | **37.64** |
| dual_chaser_pct_of_loose | 20.41 | 16.05 | **18.23** |
| dual_chaser_ticks_per_min | 427.9 | 336.8 | **382.4** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.11 | **0.09** |
| engagers3_ticks_per_min | 0.53 | 0.80 | **0.67** |
| mark_steal_per_defender_min | 0.21 | 0.11 | **0.16** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 11.33 | **10.67** |
| headers_clear | 3.67 | 0 | **1.83** |
| headers_pass | 6 | 9.33 | **7.67** |
| headers_shot | 0.33 | 2 | **1.17** |
| jumps_gk | 17.67 | 5 | **11.33** |
| jumps_outfield | 42.33 | 26 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.30 | 18.22 | 31-46 |
| width_m | 18.31 | 17.24 | 35-48 |
| stretch_m | 10.40 | 9.28 | 7-16 |
| nearest_mate_mean_m | 11.56 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.09 | 4.21 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 9 / 16 | 9 / 6 | 12 / 12 |
| aerial.headers_clear | 2 / 0 | 6 / 0 | 3 / 0 |
| aerial.headers_pass | 6 / 14 | 3 / 5 | 9 / 9 |
| aerial.headers_shot | 1 / 2 | 0 / 1 | 0 / 3 |
| aerial.jumps_gk | 9 / 8 | 21 / 3 | 23 / 4 |
| aerial.jumps_outfield | 44 / 35 | 32 / 14 | 51 / 29 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0 / 0 | 0.22 / 0.22 | 0 / 0 |
| collision.any.depth_mean_m | 0 / 0 | 0.14 / 0.14 | 0 / 0 |
| collision.any.events_per_min | 0 / 0 | 0.10 / 0.10 | 0 / 0 |
| collision.any.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0.20 / 0.20 | 0 / 0 |
| collision.any.ticks_per_min | 0 / 0 | 0.20 / 0.20 | 0 / 0 |
| collision.correction_vel_corrected_p50_mps | 0.37 / 0.39 | 0.50 / 0.34 | 7.42 / 0.30 |
| collision.correction_vel_corrected_p99_mps | 12.94 / 13.72 | 12.38 / 13.75 | 12.07 / 13.21 |
| collision.correction_vel_corrected_pct | 0.14 / 0.14 | 0.21 / 0.16 | 0.54 / 0.14 |
| collision.correction_vel_max_mps | 13.75 / 14.40 | 14.26 / 14.16 | 13.70 / 14.05 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.09 / 0.09 | 0.14 / 0.10 | 0.46 / 0.07 |
| collision.opponent.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_max_m | 0 / 0 | 0.22 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0.14 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0.10 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0.20 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0.20 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.max_cm | 0 / 0 | 22.00 / 22.00 | 0 / 0 |
| collisions.depth.mean_cm | NaN / NaN | 13.68 / 13.68 | NaN / NaN |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 1 / 1 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 1 / 1 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 2 / 2 | 0 / 0 |
| contact.carrier_episodes_per_10min | 26 / 168 | 28 / 179 | 17 / 197 |
| contact.controlled_player_episodes_per_10min | 251 / 255 | 268 / 271 | 276 / 271 |
| contact.episodes_per_10min | 281 / 281 | 314 / 314 | 295 / 295 |
| contact.initiated_per_10min | 207 / 74 | 256 / 58 | 251 / 44 |
| contact.off_ball_episodes_per_10min | 87 / 87 | 107 / 107 | 81 / 81 |
| coord.cruise_over72_pct | 37.45 / 40.90 | 39.06 / 34.67 | 38.45 / 35.34 |
| coord.dual_chaser_pct_of_loose | 21.76 / 17.42 | 19.95 / 15.65 | 19.51 / 15.09 |
| coord.dual_chaser_ticks_per_min | 471.3 / 377.3 | 400.1 / 314 | 412.4 / 319 |
| coord.engagers3_pct_of_carrier_ticks | 0.19 / 0.24 | 0 / 0.08 | 0.04 / 0 |
| coord.engagers3_ticks_per_min | 1.40 / 1.70 | 0 / 0.70 | 0.20 / 0 |
| coord.mark_steal_per_defender_min | 0 / 0.13 | 0.27 / 0.19 | 0.37 / 0 |
| coord.max_simultaneous_chasers | 4 / 4 | 5 / 4 | 4 / 4 |
| def.interception_events_per_10min | 30 / 33 | 15 / 26 | 19 / 22 |
| def.interceptions_per_10min | 32 / 38 | 18 / 33 | 23 / 22 |
| def.tackle_attempts_per_10min | 60 / 31 | 64 / 37 | 44 / 29 |
| def.tackle_success_pct | 71.67 / 87.10 | 71.88 / 89.19 | 68.18 / 82.76 |
| def.tackles_won_per_10min | 43 / 27 | 46 / 33 | 30 / 24 |
| gk.catch_share_pct | 25 / 75 | 80 / 62.50 | 25 / 83.33 |
| gk.catches | 1 / 6 | 4 / 5 | 1 / 5 |
| gk.claims_non_save | 20 / 2 | 28 / 0 | 38 / 1 |
| gk.dive.count | 14 / 10 | 22 / 7 | 22 / 5 |
| gk.dive.down_max_ticks | 39 / 61 | 49 / 58 | 58 / 31 |
| gk.dive.down_mean_ticks | 23.07 / 30.50 | 26.41 / 29.57 | 26.64 / 21.80 |
| gk.dive.duration_max_ticks | 55 / 96 | 74 / 93 | 93 / 39 |
| gk.dive.duration_mean_ticks | 29.57 / 44.10 | 33.23 / 39.29 | 35.68 / 30.40 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 1 | 0 / 1 | 1 / 0 |
| gk.dive.in_goal_scored_pct | 35.71 / 30 | 31.82 / 28.57 | 9.09 / 20 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 100 / 78 | 182 / 98 | 189 / 16 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 116 / 80 | 184 / 100 | 192 / 16 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 8 / 7 | 3 / 5 | 7 / 0 |
| gk.dive.live_ball_down_ticks | 124 / 87 | 187 / 105 | 199 / 16 |
| gk.dive.live_ball_down_ticks_per_10min | 124 / 87 | 187 / 105 | 199 / 16 |
| gk.dive.per_10min | 14 / 10 | 22 / 7 | 22 / 5 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 60.79 / 90.90 | 70.95 / 78.43 | 71.50 / 66.40 |
| gk.excursion_mean_s | 0.45 / 0.59 | 0.88 / 0.73 | 0.95 / 0.40 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 2 / 0 | 6 / 0 |
| gk.gathers | 21 / 8 | 32 / 5 | 39 / 6 |
| gk.goals_conceded | 8 / 4 | 11 / 4 | 10 / 2 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 0 | 6 / 3 | 2 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt6s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt8s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.hold_max_s | 1.47 / 2.43 | 2.17 / 3.22 | 1.68 / 1.72 |
| gk.hands.hold_mean_s | 1.08 / 1.19 | 1.20 / 1.47 | 0.70 / 1.03 |
| gk.hands.holds | 2 / 7 | 5 / 5 | 5 / 6 |
| gk.line_dist_at_conceded_shot_mean_m | 2.64 / 2.26 | 3.74 / 3.81 | 2.91 / 1.68 |
| gk.line_dist_max_m | 6.69 / 7.03 | 11.78 / 6.80 | 10.18 / 6.00 |
| gk.line_dist_mean_m | 2.94 / 3.09 | 3.05 / 3.12 | 3.05 / 3.08 |
| gk.parries | 2 / 2 | 1 / 3 | 3 / 1 |
| gk.parry_central_rest_pct | 0 / 0 | 0 / 0 | 33.33 / 0 |
| gk.pct_outside_6yd | 0.30 / 0.20 | 1.31 / 0.12 | 2.70 / 0.13 |
| gk.pct_outside_box | 0 / 0 | 0.05 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 4 / 2 | 9 / 1 | 17 / 1 |
| gk.rush_per_10min | 4 / 2 | 9 / 1 | 17 / 1 |
| gk.saves | 4 / 8 | 5 / 8 | 4 / 6 |
| gk.tips_over | 1 / 0 | 0 / 0 | 0 / 0 |
| human.contact.forward_kept_mean | 0.95 / NaN | 0.95 / NaN | 0.95 / NaN |
| human.contact.heading_dev_mean_deg | 3.49 / NaN | 2.89 / NaN | 3.03 / NaN |
| human.contact.heading_dev_p95_deg | 21.44 / NaN | 18.88 / NaN | 19.08 / NaN |
| human.contact.reversal_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.contact.ticks_per_10min | 1490 / NaN | 1545 / NaN | 2148 / NaN |
| human.contact_stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumble_mean_ticks | 22 / NaN | 0 / NaN | 0 / NaN |
| human.stumbles_per_10min | 1 / NaN | 0 / NaN | 0 / NaN |
| match.fouls | 1 / 0 | 2 / 1 | 0 / 0 |
| match.goals | 4 / 8 | 4 / 11 | 2 / 10 |
| match.offsides | 0 / 1 | 0 / 0 | 0 / 0 |
| match.passes_completed_pct | 74.21 / 81.43 | 79.41 / 86.96 | 82.64 / 79.39 |
| match.possession_pct | 49.39 / 50.61 | 58.06 / 41.94 | 67.28 / 32.72 |
| match.shots | 8 / 16 | 7 / 26 | 12 / 25 |
| match.shots_on_target | 7 / 10 | 7 / 14 | 6 / 14 |
| move.accel_from_pos_mean_mps2 | 15.16 / 14.33 | 15.25 / 14.43 | 14.27 / 13.68 |
| move.accel_gt10_pct | 51.19 / 47.82 | 51.26 / 48.49 | 47.92 / 45.50 |
| move.accel_mean_mps2 | 15.02 / 14.14 | 15.06 / 14.25 | 14.14 / 13.53 |
| move.class_time_pct.0 | 15.68 / 12.92 | 16.07 / 10.74 | 17.09 / 10.07 |
| move.class_time_pct.1 | 10.05 / 6.76 | 10.56 / 8.93 | 8.69 / 9.61 |
| move.class_time_pct.2 | 59.42 / 63.60 | 57.56 / 62.03 | 56.13 / 61.57 |
| move.class_time_pct.3 | 14.86 / 16.72 | 15.81 / 18.31 | 18.09 / 18.76 |
| move.dspeed_max_mps_per_tick | 6.28 / 6.39 | 6.61 / 7.16 | 6.36 / 7.20 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.05 / 5.05 | 5.16 / 5.00 | 4.86 / 4.92 |
| move.heading_change_pct.0_10 | 97.20 / 97.42 | 97.28 / 97.26 | 97.50 / 97.42 |
| move.heading_change_pct.10_45 | 2.78 / 2.56 | 2.71 / 2.73 | 2.48 / 2.57 |
| move.heading_change_pct.45_90 | 0.02 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0.00 / 0 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 33.80 / 15.00 | 27.62 / 12.82 | 28.02 / 12.64 |
| move.lateral_accel_mean_mps2 | 9.39 / 9.10 | 9.13 / 9.23 | 8.79 / 8.40 |
| move.reversals_per_player_min | 0 / 0.02 | 0.02 / 0 | 0.02 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 342.2 / 129.6 | 274.6 / 116.8 | 296.9 / 114.2 |
| move.side_flips_by_class.0_share_pct | 65.49 / 47.96 | 60.22 / 42.59 | 67.05 / 40.03 |
| move.side_flips_by_class.1_per_player_min | 138.3 / 32.88 | 150.9 / 26.24 | 139.0 / 28.75 |
| move.side_flips_by_class.1_share_pct | 16.96 / 6.37 | 21.75 / 7.96 | 15.96 / 9.62 |
| move.side_flips_by_class.2_per_player_min | 19.68 / 21.19 | 18.55 / 19.18 | 18.80 / 19.78 |
| move.side_flips_by_class.2_share_pct | 14.28 / 38.61 | 14.56 / 40.41 | 13.95 / 42.40 |
| move.side_flips_by_class.3_per_player_min | 18.06 / 14.73 | 16.09 / 14.55 | 12.73 / 12.17 |
| move.side_flips_by_class.3_share_pct | 3.28 / 7.06 | 3.47 / 9.05 | 3.04 / 7.95 |
| move.side_flips_cause.desired_per_player_min | 68.55 / 17.62 | 60.96 / 12.68 | 64.26 / 11.77 |
| move.side_flips_cause.filter_per_player_min | 9.83 / 13.70 | 8.63 / 12.96 | 7.59 / 12.80 |
| move.side_flips_cause.limiter_per_player_min | 2.16 / 1.86 | 2.58 / 1.56 | 2.84 / 1.96 |
| move.side_flips_cause.sampler_per_player_min | 1.38 / 1.72 | 1.12 / 2.24 | 0.98 / 2.18 |
| move.side_flips_per_player_min | 81.92 / 34.90 | 73.30 / 29.44 | 75.67 / 28.72 |
| move.side_flips_schmitt_per_player_min | 44.52 / 41.03 | 40.41 / 39.61 | 37.37 / 36.73 |
| move.side_flips_speed_ge3_per_player_min | 109.1 / 45.09 | 97.48 / 38.47 | 103.1 / 38.41 |
| move.side_flips_speed_lt3_per_player_min | 19.36 / 12.73 | 18.19 / 12.69 | 15.30 / 11.43 |
| move.speed_oscillation_pct | 5.86 / 5.58 | 5.92 / 5.52 | 5.62 / 5.67 |
| move.turn_rate_mean_deg_per_s | 120.4 / 114.3 | 117.3 / 118.3 | 110.7 / 109.8 |
| pass.attempts_per_10min | 204 / 178 | 210 / 136 | 220 / 108 |
| pass.clearances_per_10min | 10 / 7 | 11 / 4 | 8 / 3 |
| pass.completion.ground_pct | 68.85 / 93 | 78.91 / 93.98 | 80.80 / 87.27 |
| pass.completion.lofted_pct | 47.37 / 38.71 | 58.06 / 23.08 | 68.29 / 33.33 |
| pass.completion.switch_pct | 50 / 66.67 | 100 / 0 | NaN / 25 |
| pass.completion.through_pct | 90.48 / 80.85 | 80.39 / 90 | 90.74 / 93.10 |
| pass.completion_pct | 73.53 / 80.34 | 76.19 / 86.03 | 80.91 / 76.85 |
| pass.forward_share_pct | 54.90 / 51.12 | 51.90 / 47.06 | 50 / 53.70 |
| pass.ground_share_pct | 59.80 / 56.18 | 60.95 / 61.03 | 56.82 / 50.93 |
| pass.intercepted_pct | 18.63 / 17.98 | 15.71 / 13.24 | 10 / 21.30 |
| pass.lofted_share_pct | 9.31 / 17.42 | 14.76 / 9.56 | 18.64 / 22.22 |
| pass.mean_length_m | 11.49 / 12.43 | 12.58 / 10.91 | 11.27 / 12.71 |
| pass.restart_passes_per_10min | 17 / 28 | 26 / 22 | 22 / 23 |
| pass.switch_share_pct | 0.98 / 3.37 | 0.48 / 0.74 | 0 / 3.70 |
| pass.through_share_pct | 30.88 / 26.40 | 24.29 / 29.41 | 24.55 / 26.85 |
| press.closing_down_mean_s | 0.17 / 0.16 | 0.13 / 0.12 | 0.12 / 0.24 |
| press.closing_down_median_s | 0.07 / 0 | 0 / 0 | 0 / 0 |
| press.closing_down_unpressed_pct | 34.98 / 38.60 | 21.32 / 49.30 | 21.85 / 45.93 |
| press.pressure_share_pct | 51.45 / 36.03 | 67.96 / 36.87 | 68.86 / 36.06 |
| press.receptions_per_10min | 226 / 224 | 199 / 226 | 151 / 222 |
| punish.goal_pct_of_high_turnovers | 10.71 / 17.39 | 4.76 / 22.22 | 9.09 / 28.57 |
| punish.goals_within_10s_per_10min | 3 / 4 | 1 / 8 | 2 / 6 |
| punish.high_turnovers_won_per_10min | 28 / 23 | 21 / 36 | 22 / 21 |
| punish.shot_pct_of_high_turnovers | 25 / 34.78 | 14.29 / 58.33 | 45.45 / 61.90 |
| punish.shots_within_10s_per_10min | 7 / 8 | 3 / 21 | 10 / 14 |
| ref.advantages_played | 0 / 1 | 0 / 2 | 0 / 0 |
| ref.fouls | 1 / 0 | 2 / 1 | 0 / 0 |
| ref.fouls.challenge_per_10min | 1 / 0 | 2 / 1 | 0 / 0 |
| ref.fouls.double_touch_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.other_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls_per_10min | 1 / 0 | 2 / 1 | 0 / 0 |
| ref.penalties_awarded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.attacking.anchor_dist_m.defender | 7.16 / 9.52 | 8.26 / 9.47 | 8.65 / 9.15 |
| shape.attacking.anchor_dist_m.forward | 14.18 / 13.26 | 11.10 / 12.14 | 11.97 / 14.07 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.25 / 1.20 | 1.38 / 1.20 | 1.51 / 1.23 |
| shape.attacking.anchor_dist_m.midfielder | 12.73 / 14.02 | 12.61 / 14.17 | 12.85 / 13.97 |
| shape.attacking.anchor_dist_shape_m.defender | 6.67 / 7.41 | 7.27 / 8.17 | 8.08 / 7.68 |
| shape.attacking.anchor_dist_shape_m.forward | 9.98 / 10.02 | 8.42 / 9.97 | 9.07 / 10.20 |
| shape.attacking.anchor_dist_shape_m.midfielder | 8.93 / 8.73 | 9.64 / 9.02 | 9.73 / 9.06 |
| shape.attacking.bbox_area_m2 | 384.9 / 361.8 | 481.2 / 349.4 | 514.3 / 349.6 |
| shape.attacking.bbox_depth_m | 20.50 / 20.52 | 21.98 / 21.35 | 23.22 / 20.26 |
| shape.attacking.bbox_width_m | 18.19 / 17.19 | 21.17 / 15.71 | 21.01 / 16.56 |
| shape.attacking.length_m | 20.50 / 20.52 | 21.98 / 21.35 | 23.22 / 20.26 |
| shape.attacking.nearest_mate_mean_m | 11.24 / 11.03 | 12.63 / 10.82 | 12.90 / 10.74 |
| shape.attacking.nearest_mate_p10_m | 4.14 / 4.13 | 4.56 / 3.62 | 4.21 / 3.88 |
| shape.attacking.pct_of_open_play | 51.20 / 48.80 | 62.40 / 37.60 | 65.95 / 34.05 |
| shape.attacking.stretch_m | 10.15 / 9.88 | 11.33 / 9.78 | 11.53 / 9.75 |
| shape.attacking.width_m | 18.19 / 17.19 | 21.17 / 15.71 | 21.01 / 16.56 |
| shape.defending.anchor_dist_m.defender | 7.87 / 8.27 | 8.11 / 9.38 | 7.23 / 8.51 |
| shape.defending.anchor_dist_m.forward | 15.90 / 13.33 | 16.81 / 12.36 | 15.08 / 12.46 |
| shape.defending.anchor_dist_m.goalkeeper | 1.47 / 1.34 | 1.53 / 1.26 | 1.44 / 1.32 |
| shape.defending.anchor_dist_m.midfielder | 12.28 / 12.20 | 12.90 / 10.16 | 12.45 / 10.64 |
| shape.defending.anchor_dist_shape_m.defender | 7.98 / 7.93 | 9.57 / 8.66 | 8.02 / 7.91 |
| shape.defending.anchor_dist_shape_m.forward | 10.81 / 9.91 | 10.92 / 9.26 | 11.12 / 8.85 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.28 / 8.24 | 8.24 / 7.24 | 8.31 / 7.22 |
| shape.defending.bbox_area_m2 | 309.4 / 309.1 | 312.2 / 309.3 | 347.6 / 312.8 |
| shape.defending.bbox_depth_m | 17.98 / 18.38 | 16.61 / 18.74 | 18.84 / 18.75 |
| shape.defending.bbox_width_m | 17.00 / 16.87 | 18.12 / 16.39 | 18.61 / 16.47 |
| shape.defending.length_m | 17.98 / 18.38 | 16.61 / 18.74 | 18.84 / 18.75 |
| shape.defending.line_x_std_m | 5.72 / 5.36 | 5.40 / 4.62 | 6.19 / 4.23 |
| shape.defending.line_x_variance_m2 | 49.86 / 46.61 | 51.70 / 33.86 | 57.37 / 28.89 |
| shape.defending.nearest_mate_mean_m | 10.32 / 10.39 | 10.06 / 10.55 | 10.86 / 10.46 |
| shape.defending.nearest_mate_p10_m | 3.83 / 4.39 | 3.59 / 4.49 | 4.33 / 4.61 |
| shape.defending.pct_of_open_play | 48.80 / 51.20 | 37.60 / 62.40 | 34.05 / 65.95 |
| shape.defending.pct_outfield_behind_ball | 63.53 / 70.31 | 56.87 / 80.40 | 59.39 / 78.95 |
| shape.defending.stretch_m | 9.13 / 9.24 | 9.14 / 9.17 | 9.80 / 9.18 |
| shape.defending.swarm2_pct | 1.53 / 1.88 | 1.78 / 0.99 | 2.04 / 0.90 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 17.00 / 16.87 | 18.12 / 16.39 | 18.61 / 16.47 |
| shot.count | 8 / 16 | 7 / 26 | 12 / 25 |
| shot.goals_per_shot | 0.50 / 0.50 | 0.57 / 0.42 | 0.17 / 0.40 |
| shot.mean_distance_m | 8.56 / 8.45 | 9.18 / 7.53 | 9.65 / 5.99 |
| shot.outside_box_pct | 12.50 / 12.50 | 0 / 7.69 | 16.67 / 4 |
| shot.penalties | 0 / 0 | 0 / 0 | 0 / 0 |
| shot.per_10min | 8 / 16 | 7 / 26 | 12 / 25 |
| shot.sot_pct | 87.50 / 62.50 | 100 / 53.85 | 50 / 56 |
| shot.xg | 2.09 / 4.70 | 1.62 / 8.64 | 2.80 / 10.70 |
| shot.xg_per_10min | 2.09 / 4.70 | 1.62 / 8.64 | 2.80 / 10.70 |
| shot.xg_per_shot | 0.26 / 0.29 | 0.23 / 0.33 | 0.23 / 0.43 |
| support.carrier_pct_of_open_play | 17.51 / 18.71 | 17.33 / 17.35 | 18.66 / 12.47 |
| support.cluster_pct | 3.32 / 7.62 | 2.89 / 8.61 | 5.70 / 6.28 |
| support.depth_m | 20.90 / 21.46 | 21.65 / 22.82 | 22.40 / 22.18 |
| support.forward_options_mean | 0.32 / 0.17 | 0.49 / 0.08 | 0.39 / 0.16 |
| support.nearest_option_dist_m | 12.51 / 11.71 | 13.04 / 12.57 | 13.12 / 11.55 |
| support.open_options_mean | 1.10 / 0.90 | 1.30 / 0.58 | 1.19 / 0.61 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 63.24 / 48.57 | 70.07 / 46.90 | 67.92 / 43.04 |
| support.passes_completed_tracked | 136 / 140 | 147 / 113 | 159 / 79 |
| support.release_pass_completed_pct | 50 / 50 | 33.33 / 57.14 | 83.33 / 75 |
| support.releases_per_10min | 2 / 12 | 6 / 9 | 6 / 4 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 3 / 6 | 6 / 5 | 3 / 4 |
| support.ticks_with_le1_option_pct | 61.72 / 68.20 | 52.40 / 81.20 | 59.76 / 80.47 |
| support.width_m | 16.65 / 16.11 | 19.02 / 15.59 | 16.50 / 15.29 |
| trans.count_per_10min | 62 / 62 | 59 / 57 | 47 / 46 |
| trans.counterpress_pct | 69.35 / 66.13 | 61.02 / 61.40 | 65.96 / 47.83 |
| trans.forward_recovery_speed_mps_0_5s | 6.40 / 6.28 | 6.67 / 6.33 | 6.43 / 6.22 |
| trans.forward_sprint_share_0_5s | 61.65 / 56.87 | 63.45 / 57.26 | 60.08 / 55.50 |
| trans.forward_sprint_share_0_5s_7mps | 49.90 / 44.08 | 53.62 / 46.01 | 49.10 / 44.75 |
| trans.forwards_staying_high_mean | 1 / 0.50 | 1 / 0.50 | 0.50 / 0.36 |
| trans.in_shape_at_turnover_pct | 69.23 / 32.56 | 57.14 / 48.78 | 57.14 / 47.37 |
| trans.mid_recovery_speed_mps_0_5s | 6.46 / 6.47 | 6.48 / 6.28 | 6.67 / 6.27 |
| trans.mid_sprint_share_0_5s | 62.10 / 61.11 | 61.74 / 58.38 | 65.39 / 57.50 |
| trans.mid_sprint_share_0_5s_7mps | 51.61 / 50.92 | 50.89 / 47.68 | 53.78 / 47.23 |
| trans.outfield_stamina_end_permille | 970.8 / 963.8 | 990.5 / 985.8 | 951.5 / 913.5 |
| trans.pct_outfield_behind_ball_at_3s | 48.33 / 57.69 | 54.17 / 71.59 | 53.33 / 71.59 |
| trans.pct_outfield_behind_ball_at_6s | 35.71 / 81.25 | 65 / 82.50 | 68.75 / 75 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 16.13 / 30.65 | 40.68 / 28.07 | 40.43 / 17.39 |
| trans.time_to_shape_s | 0.47 / 0.75 | 0.72 / 0.41 | 0.59 / 0.76 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 35.48 / 46.77 | 54.24 / 40.35 | 44.68 / 41.30 |
| trans.time_to_shape_static_s | 0.49 / 0.42 | 0.40 / 0.35 | 0.41 / 0.33 |

GK scenario field: not present in the public state.

## 11v11 autopilot-professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `1906454d95d80898` | 3-2 |
| 2 | `bc2743663de0a449` | 3-3 |
| 3 | `e8898705a967064f` | 3-2 |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.56, shots_total = 17, ticks_simulated = 38483.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 3 | 2.33 | **2.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 77.00 | 74.15 | **75.58** |
| possession_pct | 59.71 | 40.29 | **50** |
| shots | 8 | 9 | **8.50** |
| shots_on_target | 6 | 5.67 | **5.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 9 | **8.50** |
| goals_per_shot | 0.42 | 0.28 | **0.35** |
| mean_distance_m | 11.58 | 12.60 | **12.09** |
| outside_box_pct | 4.17 | 11.43 | **7.80** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.00 | 9.00 | **8.50** |
| sot_pct | 79.55 | 62.38 | **70.96** |
| xg | 1.50 | 1.64 | **1.57** |
| xg_per_10min | 1.50 | 1.64 | **1.57** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.3 | 128.0 | **141.1** |
| clearances_per_10min | 14.67 | 8.33 | **11.50** |
| completion.ground_pct | 82.12 | 88.38 | **85.25** |
| completion.lofted_pct | 51.79 | 28.61 | **40.20** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 89.32 | 90.09 | **89.70** |
| completion_pct | 75.09 | 69.46 | **72.27** |
| forward_share_pct | 44.93 | 53.32 | **49.12** |
| ground_share_pct | 41.42 | 36.05 | **38.73** |
| intercepted_pct | 18.65 | 25.06 | **21.85** |
| lofted_share_pct | 30.06 | 32.50 | **31.28** |
| mean_length_m | 16.43 | 15.67 | **16.05** |
| restart_passes_per_10min | 5.67 | 17.66 | **11.67** |
| switch_share_pct | 0.22 | 0.54 | **0.38** |
| through_share_pct | 28.52 | 31.45 | **29.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.66 | 28.66 | **29.16** |
| interceptions_per_10min | 32.00 | 28.66 | **30.33** |
| tackle_attempts_per_10min | 25.66 | 11.66 | **18.66** |
| tackle_success_pct | 54.77 | 68.69 | **61.73** |
| tackles_won_per_10min | 14.00 | 8.00 | **11.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.16 | 0.26 | **0.21** |
| closing_down_median_s | 0.06 | 0 | **0.03** |
| closing_down_unpressed_pct | 34.87 | 58.09 | **46.48** |
| pressure_share_pct | 59.23 | 31.11 | **45.17** |
| receptions_per_10min | 144.6 | 174.6 | **159.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.37 | 9.91 | **9.14** |
| goals_within_10s_per_10min | 1.33 | 1.33 | **1.33** |
| high_turnovers_won_per_10min | 13.00 | 13.66 | **13.33** |
| shot_pct_of_high_turnovers | 34.62 | 24.27 | **29.45** |
| shots_within_10s_per_10min | 5.00 | 3.67 | **4.33** |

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
| carrier_episodes_per_10min | 14.00 | 81.32 | **47.66** |
| controlled_player_episodes_per_10min | 167.3 | 161.0 | **164.1** |
| episodes_per_10min | 205.3 | 205.3 | **205.3** |
| initiated_per_10min | 138.6 | 66.66 | **102.7** |
| off_ball_episodes_per_10min | 110.0 | 110.0 | **110.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 47.22 | **48.61** |
| catches | 1 | 2.33 | **1.67** |
| claims_non_save | 6.67 | 0 | **3.33** |
| dive.count | 6 | 4.67 | **5.33** |
| dive.down_max_ticks | 53.67 | 31.67 | **42.67** |
| dive.down_mean_ticks | 30.22 | 23.71 | **26.97** |
| dive.duration_max_ticks | 82 | 37 | **59.50** |
| dive.duration_mean_ticks | 43.11 | 27 | **35.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 46.67 | **28.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 71.65 | 46.33 | **58.99** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77.65 | 47.66 | **62.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.00 | 5.33 | **5.17** |
| dive.live_ball_down_ticks | 82.67 | 53 | **67.83** |
| dive.live_ball_down_ticks_per_10min | 82.65 | 53.00 | **67.82** |
| dive.per_10min | 6.00 | 4.67 | **5.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 83.72 | 59.91 | **71.82** |
| excursion_mean_s | 0.87 | 1.24 | **1.06** |
| excursions_gt1s_per_10min | 1 | 3.00 | **2.00** |
| gathers | 7.67 | 2.33 | **5** |
| goals_conceded | 2.33 | 3 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1.33 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.21 | 1.14 | **1.67** |
| hands.hold_mean_s | 1.50 | 1.13 | **1.32** |
| hands.holds | 2.33 | 2.33 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.12 | 3.37 | **3.25** |
| line_dist_max_m | 9.82 | 7.98 | **8.90** |
| line_dist_mean_m | 4.24 | 4.66 | **4.45** |
| parries | 1.67 | 1.67 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.60 | 1.19 | **0.89** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 5.33 | **4.83** |
| rush_per_10min | 4.33 | 5.33 | **4.83** |
| saves | 2.67 | 4 | **3.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.61 | 20.41 | **19.51** |
| attacking.anchor_dist_m.forward | 23.73 | 22.59 | **23.16** |
| attacking.anchor_dist_m.goalkeeper | 2.31 | 2.23 | **2.27** |
| attacking.anchor_dist_m.midfielder | 18.18 | 19.02 | **18.60** |
| attacking.anchor_dist_shape_m.defender | 16.68 | 13.27 | **14.97** |
| attacking.anchor_dist_shape_m.forward | 18.09 | 19.18 | **18.64** |
| attacking.anchor_dist_shape_m.midfielder | 12.44 | 11.62 | **12.03** |
| attacking.bbox_area_m2 | 2057.9 | 1887.8 | **1972.8** |
| attacking.bbox_depth_m | 44.15 | 41.13 | **42.64** |
| attacking.bbox_width_m | 45.20 | 44.86 | **45.03** |
| attacking.length_m | 44.15 | 41.13 | **42.64** |
| attacking.nearest_mate_mean_m | 12.81 | 11.89 | **12.35** |
| attacking.nearest_mate_p10_m | 6.57 | 5.72 | **6.14** |
| attacking.pct_of_open_play | 60.84 | 39.16 | **50** |
| attacking.stretch_m | 20.07 | 19.41 | **19.74** |
| attacking.width_m | 45.20 | 44.86 | **45.03** |
| defending.anchor_dist_m.defender | 17.62 | 20.05 | **18.83** |
| defending.anchor_dist_m.forward | 27.08 | 21.69 | **24.39** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.44 | **2.50** |
| defending.anchor_dist_m.midfielder | 18.78 | 17.24 | **18.01** |
| defending.anchor_dist_shape_m.defender | 16.95 | 14.90 | **15.92** |
| defending.anchor_dist_shape_m.forward | 19.50 | 19.13 | **19.31** |
| defending.anchor_dist_shape_m.midfielder | 11.93 | 11.13 | **11.53** |
| defending.bbox_area_m2 | 1553.6 | 1490.4 | **1522.0** |
| defending.bbox_depth_m | 38.58 | 37.86 | **38.22** |
| defending.bbox_width_m | 39.01 | 37.92 | **38.47** |
| defending.length_m | 38.58 | 37.86 | **38.22** |
| defending.line_x_std_m | 6.52 | 4.95 | **5.74** |
| defending.line_x_variance_m2 | 70.00 | 45.59 | **57.79** |
| defending.nearest_mate_mean_m | 10.62 | 10.72 | **10.67** |
| defending.nearest_mate_p10_m | 5.52 | 5.47 | **5.50** |
| defending.pct_of_open_play | 39.16 | 60.84 | **50** |
| defending.pct_outfield_behind_ball | 65.08 | 77.62 | **71.35** |
| defending.stretch_m | 17.31 | 16.50 | **16.91** |
| defending.swarm2_pct | 0.09 | 0.39 | **0.24** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.01 | 37.92 | **38.47** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.00 | 32.33 | **29.66** |
| counterpress_pct | 68.04 | 52.46 | **60.25** |
| forward_recovery_speed_mps_0_5s | 7.17 | 7.17 | **7.17** |
| forward_sprint_share_0_5s | 67.70 | 67.60 | **67.65** |
| forward_sprint_share_0_5s_7mps | 60.20 | 61.09 | **60.65** |
| forwards_staying_high_mean | 1.40 | 1.13 | **1.27** |
| in_shape_at_turnover_pct | 55.93 | 58.15 | **57.04** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.52 | **6.47** |
| mid_sprint_share_0_5s | 59.77 | 60.28 | **60.02** |
| mid_sprint_share_0_5s_7mps | 47.39 | 49.89 | **48.64** |
| outfield_stamina_end_permille | 941.1 | 919.5 | **930.3** |
| pct_outfield_behind_ball_at_3s | 70.51 | 75.49 | **73.00** |
| pct_outfield_behind_ball_at_6s | 76 | 79.78 | **77.89** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.85 | 19.08 | **17.96** |
| time_to_shape_s | 1.16 | 1.10 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.73 | 27.78 | **28.75** |
| time_to_shape_static_s | 1.12 | 0.56 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.53 | 13.28 | **15.41** |
| cluster_pct | 4.36 | 6.24 | **5.30** |
| depth_m | 41.52 | 39.33 | **40.42** |
| forward_options_mean | 0.74 | 0.35 | **0.54** |
| nearest_option_dist_m | 13.35 | 12.44 | **12.90** |
| open_options_mean | 3.11 | 2.04 | **2.58** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.52 | 45.85 | **59.68** |
| passes_completed_tracked | 120 | 87.67 | **103.8** |
| release_pass_completed_pct | 0 | 27.78 | **13.89** |
| releases_per_10min | 0.67 | 3.33 | **2.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 1.67 | **1.00** |
| ticks_with_le1_option_pct | 31.51 | 54.24 | **42.88** |
| width_m | 42.58 | 43.63 | **43.10** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.49 | 11.27 | **11.38** |
| accel_gt10_pct | 43.04 | 42.18 | **42.61** |
| accel_mean_mps2 | 11.48 | 11.25 | **11.36** |
| class_time_pct.0 | 7.73 | 5.16 | **6.45** |
| class_time_pct.1 | 3.33 | 3.89 | **3.61** |
| class_time_pct.2 | 66.28 | 71.42 | **68.85** |
| class_time_pct.3 | 22.66 | 19.53 | **21.10** |
| dspeed_max_mps_per_tick | 6.68 | 6.55 | **6.61** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.17 | **4.13** |
| heading_change_pct.0_10 | 98.52 | 98.51 | **98.51** |
| heading_change_pct.10_45 | 1.48 | 1.48 | **1.48** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.21 | 5.92 | **10.06** |
| lateral_accel_mean_mps2 | 6.98 | 7.01 | **6.99** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 328.7 | 95.97 | **212.4** |
| side_flips_by_class.0_share_pct | 67.57 | 32.44 | **50.00** |
| side_flips_by_class.1_per_player_min | 108.9 | 26.74 | **67.83** |
| side_flips_by_class.1_share_pct | 9.65 | 6.80 | **8.23** |
| side_flips_by_class.2_per_player_min | 10.06 | 10.09 | **10.08** |
| side_flips_by_class.2_share_pct | 17.75 | 47.13 | **32.44** |
| side_flips_by_class.3_per_player_min | 8.35 | 10.69 | **9.52** |
| side_flips_by_class.3_share_pct | 5.03 | 13.63 | **9.33** |
| side_flips_cause.desired_per_player_min | 29.93 | 5.18 | **17.56** |
| side_flips_cause.filter_per_player_min | 6.32 | 8.47 | **7.40** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.88 | **0.85** |
| side_flips_cause.sampler_per_player_min | 0.51 | 0.76 | **0.64** |
| side_flips_per_player_min | 37.59 | 15.30 | **26.44** |
| side_flips_schmitt_per_player_min | 33.24 | 32.69 | **32.97** |
| side_flips_speed_ge3_per_player_min | 46.02 | 17.03 | **31.53** |
| side_flips_speed_lt3_per_player_min | 10.26 | 9.48 | **9.87** |
| speed_oscillation_pct | 3.77 | 3.50 | **3.64** |
| turn_rate_mean_deg_per_s | 87.55 | 88.34 | **87.94** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.58 | 0.37 | **0.48** |
| correction_vel_corrected_p99_mps | 10.19 | 12.31 | **11.25** |
| correction_vel_corrected_pct | 0.08 | 0.06 | **0.07** |
| correction_vel_max_mps | 13.67 | 13.74 | **13.70** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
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
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.21 | 0.21 | **0.21** |
| depth.mean_cm | 0.58 | 0.58 | **0.58** |
| depth.onset_closing_speed_mean_mps | 2.64 | 2.64 | **2.64** |
| depth.onset_closing_speed_shallow_mean_mps | 2.64 | 2.64 | **2.64** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.21 | 42.35 | **42.78** |
| dual_chaser_pct_of_loose | 14.98 | 13.01 | **14.00** |
| dual_chaser_ticks_per_min | 355.7 | 309.2 | **332.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.20 | **0.10** |
| mark_steal_per_defender_min | 0.27 | 0.10 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26 | 20 | **23** |
| headers_clear | 2.33 | 0.67 | **1.50** |
| headers_pass | 23.33 | 15.33 | **19.33** |
| headers_shot | 0.33 | 4 | **2.17** |
| jumps_gk | 5 | 2 | **3.50** |
| jumps_outfield | 68 | 45.67 | **56.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.64 | 38.22 | 31-46 |
| width_m | 45.03 | 38.47 | 35-48 |
| stretch_m | 19.74 (outside) | 16.91 (outside) | 7-16 |
| nearest_mate_mean_m | 12.35 | 10.67 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.14 | 5.50 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 31 / 22 | 26 / 23 | 21 / 15 |
| aerial.headers_clear | 3 / 0 | 2 / 2 | 2 / 0 |
| aerial.headers_pass | 28 / 15 | 23 / 18 | 19 / 13 |
| aerial.headers_shot | 0 / 7 | 1 / 3 | 0 / 2 |
| aerial.jumps_gk | 6 / 2 | 5 / 0 | 4 / 4 |
| aerial.jumps_outfield | 87 / 46 | 61 / 54 | 56 / 37 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.01 / 0.01 | 0 / 0 | 0 / 0 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0 / 0 | 0 / 0 |
| collision.any.events_per_min | 0.20 / 0.20 | 0 / 0 | 0 / 0 |
| collision.any.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.any.ticks_per_min | 0.20 / 0.20 | 0 / 0 | 0 / 0 |
| collision.correction_vel_corrected_p50_mps | 1.05 / 0.31 | 0.30 / 0.33 | 0.41 / 0.47 |
| collision.correction_vel_corrected_p99_mps | 5.96 / 12.23 | 12.30 / 12.12 | 12.30 / 12.57 |
| collision.correction_vel_corrected_pct | 0.11 / 0.07 | 0.08 / 0.08 | 0.04 / 0.03 |
| collision.correction_vel_max_mps | 13.66 / 14.20 | 14.06 / 13.29 | 13.28 / 13.72 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 / 0.03 | 0.04 / 0.05 | 0.02 / 0.02 |
| collision.opponent.depth_max_m | 0.01 / 0.01 | 0 / 0 | 0 / 0 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0 / 0 | 0 / 0 |
| collision.opponent.events_per_min | 0.10 / 0.10 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.opponent.ticks_per_min | 0.20 / 0.20 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_max_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0.01 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0.10 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 1 / 1 | NaN / NaN | NaN / NaN |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.max_cm | 0.62 / 0.62 | 0 / 0 | 0 / 0 |
| collisions.depth.mean_cm | 0.58 / 0.58 | NaN / NaN | NaN / NaN |
| collisions.depth.onset_closing_speed_mean_mps | 2.64 / 2.64 | NaN / NaN | NaN / NaN |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.64 / 2.64 | NaN / NaN | NaN / NaN |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| contact.carrier_episodes_per_10min | 11 / 47 | 14.99 / 103.0 | 16 / 94 |
| contact.controlled_player_episodes_per_10min | 140 / 136 | 197.9 / 188.9 | 164 / 158 |
| contact.episodes_per_10min | 176 / 176 | 233.9 / 233.9 | 206 / 206 |
| contact.initiated_per_10min | 114 / 62 | 154.9 / 78.97 | 147 / 59 |
| contact.off_ball_episodes_per_10min | 118 / 118 | 116.0 / 116.0 | 96 / 96 |
| coord.cruise_over72_pct | 43.73 / 42.21 | 43.06 / 43.19 | 42.84 / 41.65 |
| coord.dual_chaser_pct_of_loose | 16.75 / 10.82 | 13.83 / 15.21 | 14.35 / 13.01 |
| coord.dual_chaser_ticks_per_min | 400.4 / 258.6 | 334.6 / 368.0 | 332 / 301 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0.01 | 0 / 0 | 0 / 0.07 |
| coord.engagers3_ticks_per_min | 0 / 0.10 | 0 / 0 | 0 / 0.50 |
| coord.mark_steal_per_defender_min | 0.46 / 0 | 0.15 / 0.10 | 0.20 / 0.19 |
| coord.max_simultaneous_chasers | 5 / 4 | 3 / 4 | 4 / 4 |
| def.interception_events_per_10min | 34 / 30 | 27.99 / 35.99 | 27 / 20 |
| def.interceptions_per_10min | 33 / 29 | 31.99 / 32.99 | 31 / 24 |
| def.tackle_attempts_per_10min | 22 / 9 | 29.99 / 14.99 | 25 / 11 |
| def.tackle_success_pct | 63.64 / 66.67 | 56.67 / 66.67 | 44 / 72.73 |
| def.tackles_won_per_10min | 14 / 6 | 16.99 / 10.00 | 11 / 8 |
| gk.catch_share_pct | 0 / 0 | 100 / 75 | 50 / 66.67 |
| gk.catches | 0 / 0 | 1 / 3 | 2 / 4 |
| gk.claims_non_save | 6 / 0 | 5 / 0 | 9 / 0 |
| gk.dive.count | 6 / 5 | 6 / 3 | 6 / 6 |
| gk.dive.down_max_ticks | 49 / 27 | 61 / 27 | 51 / 41 |
| gk.dive.down_mean_ticks | 26.17 / 17.80 | 32.33 / 27 | 32.17 / 26.33 |
| gk.dive.duration_max_ticks | 74 / 27 | 96 / 27 | 76 / 57 |
| gk.dive.duration_mean_ticks | 37 / 21 | 50.50 / 27 | 41.83 / 33 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 1 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 40 | 16.67 / 66.67 | 16.67 / 33.33 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 83 / 50 | 90.96 / 17.99 | 41 / 71 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 86 / 53 | 106.0 / 17.99 | 41 / 72 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 6 / 7 | 9.00 / 0 | 0 / 9 |
| gk.dive.live_ball_down_ticks | 92 / 60 | 115 / 18 | 41 / 81 |
| gk.dive.live_ball_down_ticks_per_10min | 92 / 60 | 115.0 / 17.99 | 41 / 81 |
| gk.dive.per_10min | 6 / 5 | 6.00 / 3.00 | 6 / 6 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 71 / 47.40 | 99.17 / 63 | 81 / 69.33 |
| gk.excursion_mean_s | 1.36 / 0.95 | 0.54 / 1.53 | 0.72 / 1.26 |
| gk.excursions_gt1s_per_10min | 1 / 0 | 0 / 5.00 | 2 / 4 |
| gk.gathers | 6 / 0 | 6 / 3 | 11 / 4 |
| gk.goals_conceded | 2 / 3 | 3 / 3 | 2 / 3 |
| gk.goals_conceded_gk_gt3m_off_line | 1 / 1 | 1 / 2 | 2 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt6s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.gt8s_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.hands.hold_max_s | 2.18 / 0 | 2.82 / 1.65 | 1.63 / 1.77 |
| gk.hands.hold_mean_s | 1.80 / NaN | 1.16 / 0.87 | 1.56 / 1.39 |
| gk.hands.holds | 2 / 0 | 3 / 3 | 2 / 4 |
| gk.line_dist_at_conceded_shot_mean_m | 1.79 / 2.85 | 3.68 / 4.46 | 3.88 / 2.81 |
| gk.line_dist_max_m | 13.98 / 7.43 | 6.79 / 8.19 | 8.68 / 8.33 |
| gk.line_dist_mean_m | 4.13 / 4.75 | 4.33 / 4.62 | 4.26 / 4.61 |
| gk.parries | 3 / 2 | 0 / 1 | 2 / 2 |
| gk.parry_central_rest_pct | 0 / 0 | NaN / 0 | 0 / 0 |
| gk.pct_outside_6yd | 0.68 / 0.16 | 0.27 / 1.53 | 0.84 / 1.88 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rebound_goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 3 / 1 | 3 / 6 | 7 / 9 |
| gk.rush_per_10min | 3 / 1 | 3.00 / 6.00 | 7 / 9 |
| gk.saves | 3 / 2 | 1 / 4 | 4 / 6 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| human.contact.forward_kept_mean | 0.93 / NaN | 0.94 / NaN | 0.95 / NaN |
| human.contact.heading_dev_mean_deg | 5.14 / NaN | 5.03 / NaN | 3.79 / NaN |
| human.contact.heading_dev_p95_deg | 27.23 / NaN | 28.44 / NaN | 23.90 / NaN |
| human.contact.reversal_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.contact.ticks_per_10min | 1056 / NaN | 1238.5 / NaN | 801 / NaN |
| human.contact_stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumble_mean_ticks | 0 / NaN | 0 / NaN | 0 / NaN |
| human.stumbles_per_10min | 0 / NaN | 0 / NaN | 0 / NaN |
| match.fouls | 0 / 0 | 0 / 1 | 0 / 0 |
| match.goals | 3 / 2 | 3 / 3 | 3 / 2 |
| match.offsides | 0 / 0 | 0 / 0 | 0 / 1 |
| match.passes_completed_pct | 77.07 / 71.33 | 71.79 / 78.06 | 82.14 / 73.05 |
| match.possession_pct | 61.02 / 38.98 | 60.27 / 39.73 | 57.85 / 42.15 |
| match.shots | 5 / 10 | 8 / 7 | 11 / 10 |
| match.shots_on_target | 5 / 7 | 6 / 4 | 7 / 6 |
| move.accel_from_pos_mean_mps2 | 11.46 / 10.96 | 11.44 / 11.40 | 11.56 / 11.47 |
| move.accel_gt10_pct | 43.01 / 40.82 | 42.78 / 42.61 | 43.33 / 43.12 |
| move.accel_mean_mps2 | 11.46 / 10.93 | 11.43 / 11.36 | 11.55 / 11.45 |
| move.class_time_pct.0 | 7.79 / 5.11 | 7.80 / 5.36 | 7.60 / 5.02 |
| move.class_time_pct.1 | 3.46 / 3.90 | 3.06 / 3.59 | 3.48 / 4.17 |
| move.class_time_pct.2 | 65.28 / 71.07 | 66.77 / 72.27 | 66.79 / 70.91 |
| move.class_time_pct.3 | 23.47 / 19.92 | 22.38 / 18.77 | 22.14 / 19.90 |
| move.dspeed_max_mps_per_tick | 6.83 / 6.41 | 6.44 / 6.83 | 6.76 / 6.42 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.06 / 4.13 | 4.12 / 4.16 | 4.10 / 4.21 |
| move.heading_change_pct.0_10 | 98.51 / 98.54 | 98.50 / 98.51 | 98.55 / 98.48 |
| move.heading_change_pct.10_45 | 1.49 / 1.45 | 1.50 / 1.48 | 1.45 / 1.51 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.00 / 0.01 | 0.00 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0 / 0.00 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 15.03 / 5.59 | 13.90 / 6.29 | 13.69 / 5.87 |
| move.lateral_accel_mean_mps2 | 6.77 / 6.87 | 7.12 / 7.01 | 7.04 / 7.17 |
| move.reversals_per_player_min | 0 / 0.01 | 0 / 0.01 | 0.02 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 337.9 / 93.08 | 339.3 / 102.7 | 309.1 / 92.09 |
| move.side_flips_by_class.0_share_pct | 68.32 / 33.06 | 68.43 / 34.41 | 65.95 / 29.85 |
| move.side_flips_by_class.1_per_player_min | 104.7 / 24.47 | 115.7 / 28.08 | 106.4 / 27.67 |
| move.side_flips_by_class.1_share_pct | 9.40 / 6.64 | 9.15 / 6.30 | 10.40 / 7.46 |
| move.side_flips_by_class.2_per_player_min | 10.41 / 9.54 | 10.00 / 10.25 | 9.78 / 10.48 |
| move.side_flips_by_class.2_share_pct | 17.65 / 47.09 | 17.27 / 46.28 | 18.34 / 48.00 |
| move.side_flips_by_class.3_per_player_min | 7.60 / 9.55 | 8.90 / 11.09 | 8.55 / 11.43 |
| move.side_flips_by_class.3_share_pct | 4.63 / 13.21 | 5.15 / 13.00 | 5.31 / 14.69 |
| move.side_flips_cause.desired_per_player_min | 30.74 / 4.99 | 30.75 / 5.67 | 28.31 / 4.88 |
| move.side_flips_cause.filter_per_player_min | 6.31 / 7.94 | 6.61 / 8.40 | 6.04 / 9.08 |
| move.side_flips_cause.limiter_per_player_min | 0.84 / 0.73 | 0.85 / 1.04 | 0.79 / 0.87 |
| move.side_flips_cause.sampler_per_player_min | 0.62 / 0.74 | 0.44 / 0.90 | 0.47 / 0.65 |
| move.side_flips_per_player_min | 38.51 / 14.39 | 38.65 / 16.01 | 35.61 / 15.48 |
| move.side_flips_schmitt_per_player_min | 32.04 / 31.37 | 34.76 / 33.09 | 32.91 / 33.62 |
| move.side_flips_speed_ge3_per_player_min | 47.52 / 16.27 | 47.01 / 17.48 | 43.53 / 17.35 |
| move.side_flips_speed_lt3_per_player_min | 10.91 / 8.46 | 10.55 / 10.80 | 9.32 / 9.19 |
| move.speed_oscillation_pct | 4.07 / 3.55 | 3.64 / 3.49 | 3.61 / 3.45 |
| move.turn_rate_mean_deg_per_s | 85.81 / 86.43 | 89.02 / 88.13 | 87.81 / 90.45 |
| pass.attempts_per_10min | 153 / 124 | 149.9 / 136.9 | 160 / 123 |
| pass.clearances_per_10min | 16 / 7 | 10.00 / 6.00 | 18 / 12 |
| pass.completion.ground_pct | 86.67 / 89.58 | 73.77 / 95.56 | 85.92 / 80 |
| pass.completion.lofted_pct | 51.02 / 31.11 | 54.35 / 28.26 | 50 / 26.47 |
| pass.completion.switch_pct | 0 / 0 | NaN / NaN | NaN / NaN |
| pass.completion.through_pct | 90.91 / 90.32 | 83.72 / 91.30 | 93.33 / 88.64 |
| pass.completion_pct | 76.47 / 68.55 | 70.67 / 71.53 | 78.12 / 68.29 |
| pass.forward_share_pct | 43.79 / 50 | 46 / 55.47 | 45 / 54.47 |
| pass.ground_share_pct | 39.22 / 38.71 | 40.67 / 32.85 | 44.38 / 36.59 |
| pass.intercepted_pct | 18.95 / 26.61 | 22 / 23.36 | 15 / 25.20 |
| pass.lofted_share_pct | 32.03 / 36.29 | 30.67 / 33.58 | 27.50 / 27.64 |
| pass.mean_length_m | 16.88 / 16.07 | 16.23 / 15.99 | 16.18 / 14.95 |
| pass.restart_passes_per_10min | 4 / 21 | 6.00 / 15.99 | 7 / 16 |
| pass.switch_share_pct | 0.65 / 1.61 | 0 / 0 | 0 / 0 |
| pass.through_share_pct | 28.76 / 25 | 28.67 / 33.58 | 28.12 / 35.77 |
| press.closing_down_mean_s | 0.18 / 0.32 | 0.12 / 0.20 | 0.18 / 0.27 |
| press.closing_down_median_s | 0.08 / 0 | 0.02 / 0 | 0.07 / 0 |
| press.closing_down_unpressed_pct | 31.16 / 57.41 | 34.87 / 52.50 | 38.57 / 64.37 |
| press.pressure_share_pct | 57.65 / 25.75 | 61.68 / 32.72 | 58.34 / 34.87 |
| press.receptions_per_10min | 138 / 174 | 152.9 / 168.9 | 143 / 181 |
| punish.goal_pct_of_high_turnovers | 0 / 6.67 | 13.33 / 15.38 | 11.76 / 7.69 |
| punish.goals_within_10s_per_10min | 0 / 1 | 2.00 / 2.00 | 2 / 1 |
| punish.high_turnovers_won_per_10min | 7 / 15 | 14.99 / 12.99 | 17 / 13 |
| punish.shot_pct_of_high_turnovers | 28.57 / 26.67 | 40 / 23.08 | 35.29 / 23.08 |
| punish.shots_within_10s_per_10min | 2 / 4 | 6.00 / 4.00 | 7 / 3 |
| ref.advantages_played | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls | 0 / 0 | 0 / 1 | 0 / 0 |
| ref.fouls.challenge_per_10min | 0 / 0 | 0 / 1.00 | 0 / 0 |
| ref.fouls.double_touch_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls.other_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.fouls_per_10min | 0 / 0 | 0 / 1.00 | 0 / 0 |
| ref.penalties_awarded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.penalties_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.red_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards | 0 / 0 | 0 / 0 | 0 / 0 |
| ref.yellow_cards_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.attacking.anchor_dist_m.defender | 21.97 / 22.59 | 18.61 / 17.96 | 15.24 / 20.69 |
| shape.attacking.anchor_dist_m.forward | 24.94 / 23.35 | 22.59 / 22.82 | 23.66 / 21.58 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.36 / 2.22 | 2.32 / 2.27 | 2.26 / 2.20 |
| shape.attacking.anchor_dist_m.midfielder | 18.40 / 20.59 | 16.96 / 17.11 | 19.18 / 19.37 |
| shape.attacking.anchor_dist_shape_m.defender | 21.38 / 12.32 | 15.71 / 12.87 | 12.94 / 14.63 |
| shape.attacking.anchor_dist_shape_m.forward | 18.48 / 21.35 | 18.17 / 17.88 | 17.63 / 18.32 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.84 / 13.24 | 11.67 / 9.76 | 12.82 / 11.86 |
| shape.attacking.bbox_area_m2 | 2109.0 / 1831.5 | 2036.0 / 1882.6 | 2028.6 / 1949.3 |
| shape.attacking.bbox_depth_m | 43.93 / 40.47 | 44.23 / 40.78 | 44.30 / 42.15 |
| shape.attacking.bbox_width_m | 46.21 / 44.42 | 44.66 / 45.02 | 44.73 / 45.14 |
| shape.attacking.length_m | 43.93 / 40.47 | 44.23 / 40.78 | 44.30 / 42.15 |
| shape.attacking.nearest_mate_mean_m | 12.95 / 11.47 | 12.65 / 11.95 | 12.84 / 12.24 |
| shape.attacking.nearest_mate_p10_m | 6.21 / 5.54 | 6.67 / 5.66 | 6.82 / 5.97 |
| shape.attacking.pct_of_open_play | 62.63 / 37.37 | 58.99 / 41.01 | 60.89 / 39.11 |
| shape.attacking.stretch_m | 20.24 / 19.38 | 19.95 / 19.22 | 20.03 / 19.64 |
| shape.attacking.width_m | 46.21 / 44.42 | 44.66 / 45.02 | 44.73 / 45.14 |
| shape.defending.anchor_dist_m.defender | 18.99 / 21.18 | 18.30 / 17.78 | 15.56 / 21.20 |
| shape.defending.anchor_dist_m.forward | 29.46 / 21.33 | 24.99 / 22.88 | 26.79 / 20.88 |
| shape.defending.anchor_dist_m.goalkeeper | 2.58 / 2.37 | 2.58 / 2.46 | 2.51 / 2.49 |
| shape.defending.anchor_dist_m.midfielder | 19.37 / 18.32 | 17.56 / 16.03 | 19.40 / 17.37 |
| shape.defending.anchor_dist_shape_m.defender | 20.02 / 14.40 | 16.56 / 14.37 | 14.26 / 15.92 |
| shape.defending.anchor_dist_shape_m.forward | 19.66 / 20.02 | 19.23 / 18.48 | 19.60 / 18.89 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.67 / 12.91 | 11.58 / 9.29 | 12.54 / 11.19 |
| shape.defending.bbox_area_m2 | 1497.1 / 1507.3 | 1592.7 / 1490.2 | 1571.0 / 1473.8 |
| shape.defending.bbox_depth_m | 36.67 / 39.08 | 39.23 / 37.45 | 39.84 / 37.04 |
| shape.defending.bbox_width_m | 39.34 / 37.53 | 39.18 / 38.29 | 38.52 / 37.93 |
| shape.defending.length_m | 36.67 / 39.08 | 39.23 / 37.45 | 39.84 / 37.04 |
| shape.defending.line_x_std_m | 6.67 / 5.34 | 7.31 / 4.87 | 5.58 / 4.65 |
| shape.defending.line_x_variance_m2 | 67.15 / 51.86 | 87.68 / 42.70 | 55.15 / 42.21 |
| shape.defending.nearest_mate_mean_m | 10.19 / 10.68 | 10.79 / 10.77 | 10.89 / 10.71 |
| shape.defending.nearest_mate_p10_m | 4.87 / 5.62 | 5.84 / 5.38 | 5.83 / 5.42 |
| shape.defending.pct_of_open_play | 37.37 / 62.63 | 41.01 / 58.99 | 39.11 / 60.89 |
| shape.defending.pct_outfield_behind_ball | 56.95 / 82.01 | 68.83 / 73.20 | 69.46 / 77.64 |
| shape.defending.stretch_m | 16.87 / 16.68 | 17.63 / 16.42 | 17.44 / 16.40 |
| shape.defending.swarm2_pct | 0.13 / 0.22 | 0.02 / 0.34 | 0.13 / 0.60 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 39.34 / 37.53 | 39.18 / 38.29 | 38.52 / 37.93 |
| shot.count | 5 / 10 | 8 / 7 | 11 / 10 |
| shot.goals_per_shot | 0.60 / 0.20 | 0.38 / 0.43 | 0.27 / 0.20 |
| shot.mean_distance_m | 10.54 / 14.52 | 14.19 / 13.58 | 10.02 / 9.71 |
| shot.outside_box_pct | 0 / 20 | 12.50 / 14.29 | 0 / 0 |
| shot.penalties | 0 / 0 | 0 / 0 | 0 / 0 |
| shot.per_10min | 5 / 10 | 8.00 / 7.00 | 11 / 10 |
| shot.sot_pct | 100 / 70 | 75 / 57.14 | 63.64 / 60 |
| shot.xg | 0.97 / 1.54 | 1.07 / 1.09 | 2.45 / 2.29 |
| shot.xg_per_10min | 0.97 / 1.54 | 1.07 / 1.09 | 2.45 / 2.29 |
| shot.xg_per_shot | 0.19 / 0.15 | 0.13 / 0.16 | 0.22 / 0.23 |
| support.carrier_pct_of_open_play | 15.34 / 13.10 | 18.02 / 12.60 | 19.24 / 14.14 |
| support.cluster_pct | 7.24 / 7.82 | 2.22 / 6.48 | 3.61 / 4.42 |
| support.depth_m | 39.80 / 38.77 | 41.71 / 39.54 | 43.06 / 39.67 |
| support.forward_options_mean | 0.96 / 0.29 | 0.53 / 0.38 | 0.72 / 0.38 |
| support.nearest_option_dist_m | 12.54 / 13.01 | 13.68 / 12.18 | 13.84 / 12.13 |
| support.open_options_mean | 3.75 / 2.20 | 2.76 / 1.87 | 2.83 / 2.03 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 74.38 / 46.43 | 71.17 / 39.36 | 75 / 51.76 |
| support.passes_completed_tracked | 121 / 84 | 111 / 94 | 128 / 85 |
| support.release_pass_completed_pct | NaN / 33.33 | 0 / 50 | 0 / 0 |
| support.releases_per_10min | 0 / 4 | 1.00 / 4.00 | 1 / 2 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 0 / 4 | 1.00 / 0 | 0 / 1 |
| support.ticks_with_le1_option_pct | 22.72 / 50.38 | 34.20 / 58.09 | 37.62 / 54.25 |
| support.width_m | 42.78 / 42.97 | 42.45 / 44.01 | 42.51 / 43.90 |
| trans.count_per_10min | 22 / 26 | 30.99 / 32.99 | 28 / 38 |
| trans.counterpress_pct | 68.18 / 61.54 | 64.52 / 48.48 | 71.43 / 47.37 |
| trans.forward_recovery_speed_mps_0_5s | 7.04 / 7.12 | 7.14 / 7.18 | 7.34 / 7.22 |
| trans.forward_sprint_share_0_5s | 65.49 / 67.06 | 67.02 / 68.12 | 70.58 / 67.62 |
| trans.forward_sprint_share_0_5s_7mps | 57.88 / 60.47 | 58.96 / 61.27 | 63.77 / 61.53 |
| trans.forwards_staying_high_mean | 1.60 / 0.71 | 1.78 / 1.46 | 0.83 / 1.21 |
| trans.in_shape_at_turnover_pct | 56.25 / 60.87 | 61.54 / 45.83 | 50 / 67.74 |
| trans.mid_recovery_speed_mps_0_5s | 6.44 / 6.52 | 6.41 / 6.53 | 6.43 / 6.51 |
| trans.mid_sprint_share_0_5s | 59.66 / 60.44 | 59.82 / 60.50 | 59.82 / 59.89 |
| trans.mid_sprint_share_0_5s_7mps | 47.00 / 51.00 | 47.15 / 50.14 | 48.02 / 48.54 |
| trans.outfield_stamina_end_permille | 963.4 / 922.9 | 927.1 / 909.1 | 932.8 / 926.4 |
| trans.pct_outfield_behind_ball_at_3s | 66.15 / 81.11 | 76 / 72.27 | 69.38 / 73.08 |
| trans.pct_outfield_behind_ball_at_6s | 68 / 92.86 | 73.33 / 70.77 | 86.67 / 75.71 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 27.27 / 11.54 | 16.13 / 27.27 | 7.14 / 18.42 |
| trans.time_to_shape_s | 1.48 / 0.80 | 0.85 / 1.46 | 1.15 / 1.04 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 40.91 / 15.38 | 16.13 / 36.36 | 32.14 / 31.58 |
| trans.time_to_shape_static_s | 1.73 / 0.55 | 0.73 / 0.82 | 0.88 / 0.31 |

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

