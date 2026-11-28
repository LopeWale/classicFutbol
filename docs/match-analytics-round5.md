# Match analytics, round 5 (goalkeeper dive lifecycle, body contact)

After-numbers for the round-5 fixes, taken on simulation code at commit **`013f408`** on `feat/keen-pascal-bvdins`, compared with the round-5 baseline `docs/match-analytics-baseline-r5.{json,md}` (commit `eeccc24`, the final round-4 head, with only the analytics extended). Machine-readable data: `docs/match-analytics-round5.json` (schema of `psfc-replay analyze --json`). Same procedure, presets and seeds as the baseline:

```sh
cd sim
cargo build --release -p psfc-replay
./target/release/psfc-replay analyze --preset baseline --seeds 3 --seed-base 1 --minutes 10 --per-seed \
    --json ../docs/match-analytics-round5.json --md /tmp/round5.md --compare ../docs/match-analytics-baseline-r5.json
```

Every cell below is `baseline → round 5`, teams mean over 3 seeds (match-level keys are the match mean). The sim changed, so final hashes differ from the baseline by design.

## What changed in the sim (see `docs/goalkeeper-dive-lifecycle.md`, `docs/body-contact-and-jostling.md`)

- Goalkeeper dives run a per-kind lifecycle (launch, airborne, landing, slide: 57 / 76 / 96 / 39 ticks for low, mid, full-extension and reflex) followed by a `GettingUp` state (54 / 72 / 90 / 36 ticks), never clamped and never exited on height. Actions, gravity and the lifecycle keep stepping during the goal celebration, which now lasts 300 ticks and waits for a grounded keeper to get up before the kickoff.
- Body contact uses a 0.50 m hard torso core behind the 0.81 m shell, displacement shared by effective mass (the carrier yields a share), a side-by-side jostle lock at 0.58 m that ramps back to the shell over its cooldown, an outcome ladder (jostle / stumble / fall) and a de-overlap pass after every restart arrangement.

## Metric definitions that moved with the sim

- `gk.dive.frozen_ticks` counts a `GoalScored` tick only when the grounded action's state did not advance since the previous tick (before round 5 every such tick counted, because `tick()` returned early; the baseline numbers are unchanged by this). It now includes `GettingUp`.
- `gk.dive.gt90_count`: a full-extension dive is 96 ticks by design, so this key is informational only; the frozen signals are `frozen_ticks` and `reset_by_kickoff_pct`.
- `collision.*` and `collisions.depth.*` judge a mutual jostle pair against its jostle distance (0.58 m open, ramping to 0.8 m over the cooldown) instead of 0.8 m, and `collisions.depth.jostle_pair_ticks_per_10min` reports the excluded pair-ticks. Without that every shoulder-to-shoulder run read as a 22 cm overlap.

## Goalkeeper dive lifecycle

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| gk.dive.frozen_ticks | 330 → 0 | 165 → 0 | 165 → 0 | 225 → 0 | 225 → 0 |
| gk.dive.reset_by_kickoff_pct | 12.35 → 0 | 5.44 → 0 | 13.76 → 0 | 6.87 → 0 | 19.63 → 0 |
| gk.dive.in_goal_scored_pct | 12.35 → 8.58 | 5.44 → 10.85 | 13.76 → 0 | 6.87 → 17.32 | 19.63 → 3.61 |
| gk.dive.gt90_count | 2.83 → 0 | 1.17 → 0.17 | 1.67 → 0.33 | 1.83 → 0.17 | 2.50 → 0.17 |
| gk.dive.count | 24.67 → 17.83 | 23.33 → 21.67 | 10.67 → 5.17 | 19.67 → 16.67 | 11.50 → 11 |
| gk.dive.duration_mean_ticks | 27.77 → 37.19 | 19.57 → 36.10 | 32.10 → 48.16 | 24.25 → 38.21 | 34.18 → 46.03 |
| gk.dive.duration_max_ticks | 103.17 → 58.83 | 78.33 → 56.67 | 62.33 → 74.83 | 76.17 → 64.83 | 89.17 → 59.67 |
| gk.dive.down_mean_ticks | 27.38 → 29.10 | 19.57 → 28.11 | 32.10 → 35.71 | 23.55 → 28.59 | 34.18 → 34.20 |
| gk.dive.to_normal_mean_ticks | 42.23 → 74.19 | 35.19 → 73.10 | 44.93 → 93.78 | 39.36 → 75.91 | 43.69 → 91.42 |
| gk.saves | 19.17 → 19 | 20.33 → 23 | 8 → 6.33 | 17.33 → 14.67 | 8.17 → 10.50 |
| gk.parries | 17.33 → 16.67 | 19.17 → 20.83 | 6.33 → 5.17 | 14.33 → 12.33 | 7.50 → 8.50 |
| gk.catches | 1.83 → 2.33 | 1.17 → 2.17 | 1.67 → 1.17 | 3 → 2.33 | 0.67 → 2 |
| gk.goals_conceded | 5.67 → 2.83 | 2.83 → 3.17 | 2.17 → 0 | 4.33 → 4.83 | 4 → 2.17 |

`frozen_ticks` and `reset_by_kickoff_pct` are the two signals for the keeper lying frozen beside the post through the celebration: both are 0 in every configuration. `in_goal_scored_pct` stays non-zero by design (a dive that cannot stop the shot is still in progress when the ball crosses the line). `to_normal_mean_ticks` rises because the keeper now lands, slides and gets up (about 1.3 s) instead of standing 0.2 s after touching the ground.

## Body contact

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| collisions.depth.max_cm | 78.74 → 1.79 | 54.06 → 1.52 | 80 → 1.80 | 78.26 → 1.79 | 80 → 1.79 |
| collisions.depth.mean_cm | 25.50 → 0.70 | 22.09 → 0.63 | 24.17 → 0.67 | 26.52 → 0.72 | 26.21 → 0.77 |
| collisions.depth.ticks_gt5cm_per_10min | 28.67 → 0 | 27.31 → 0 | 51 → 0 | 37.33 → 0 | 64.33 → 0 |
| collisions.depth.ticks_gt10cm_per_10min | 23 → 0 | 22.65 → 0 | 41.33 → 0 | 32.33 → 0 | 51 → 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 3 → 0 | 2.00 → 0 | 3.67 → 0 | 2.00 → 0 | 3.67 → 0 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 1.33 → 0 | 0.33 → 0 | 1 → 0 | 0 → 0 | 0.67 → 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 4.67 → 0 | 2.67 → 0 | 7.33 → 0 | 2.33 → 0 | 8 → 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 1.33 → 0 | 0.33 → 0 | 2.67 → 0 | 0 → 0 | 2 → 0 |
| collisions.depth.restart_onset_episodes_per_10min | 5 → 0 | 5.00 → 0 | 7.67 → 0 | 6.00 → 0 | 9.33 → 0 |
| collisions.depth.onset_closing_speed_mean_mps | 10.14 → 1.40 | 11.35 → 1.54 | 11.11 → 1.42 | 9.69 → 1.05 | 11.38 → 1.49 |
| collisions.depth.jostle_pair_ticks_per_10min | n/a → 782.33 | n/a → 813.21 | n/a → 1189 | n/a → 1896.33 | n/a → 1878.33 |
| collision.any.depth_max_m | 0.79 → 0.02 | 0.54 → 0.02 | 0.80 → 0.02 | 0.78 → 0.02 | 0.80 → 0.02 |
| collision.teammate.depth_max_m | 0.77 → 0 | 0.52 → 0 | 0.66 → 0 | 0.75 → 0.00 | 0.79 → 0 |
| collision.opponent.ticks_gt1cm_per_min | 1.37 → 7.43 | 1.00 → 5.23 | 2.50 → 11.17 | 1.00 → 21.43 | 2.17 → 25.03 |
| collision.correction_vel_p99_mps | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 |

Every deep-overlap counter (> 5 cm and > 10 cm, with or without the carrier, running play or restart) is 0 in all five configurations, and the deepest overlap of any pair over 150 minutes of play is under 2 cm (the solver's 1 cm slop plus 0.7 relaxation against a jostle distance that is ramping back to the shell). Before round 5 the restart arrangements stacked teammates on one spot (80 cm maxima) and shoulder challenges ran 20-30 cm into each other. `collision.opponent.ticks_gt1cm_per_min` rises for the same reason the maximum is 1-2 cm: a jostle pair releasing over its cooldown sits a centimetre inside its moving target for a few ticks; the pre-round-5 value counted real 10-80 cm penetrations instead. `jostle_pair_ticks_per_10min` is the amount of legal shoulder-to-shoulder running that the 0.58 m jostle distance now allows and excludes from the overlap measures.

## Match and play

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| goals_total | 11.33 → 5.67 | 5.67 → 6.33 | 4.33 → 0 | 8.67 → 9.67 | 8 → 4.33 |
| shots_total | 55 → 52 | 57 → 62 | 28.33 → 19 | 47.67 → 44.33 | 34.67 → 33.33 |
| open_play_minutes | 10 → 10.00 | 10.00 → 10.00 | 10 → 10 | 10.00 → 10 | 10 → 10 |
| open_play_pct_of_ticks | 93.66 → 92.11 | 95.01 → 91.74 | 96.68 → 97.82 | 93.04 → 88.41 | 94.78 → 93.78 |
| ticks_simulated | 38436 → 39108.67 | 37913 → 39262 | 37241 → 36801.33 | 38702.67 → 40723 | 37990.67 → 38387.33 |

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| match.goals | 5.67 → 2.83 | 2.83 → 3.17 | 2.17 → 0 | 4.33 → 4.83 | 4 → 2.17 |
| match.shots | 27.50 → 26 | 28.50 → 31 | 14.17 → 9.50 | 23.83 → 22.17 | 17.33 → 16.67 |
| match.shots_on_target | 24 → 21.17 | 23 → 26.17 | 10 → 6.17 | 18 → 16.67 | 11.83 → 11.83 |
| match.passes_completed_pct | 88.98 → 86.45 | 87.57 → 87.28 | 82.38 → 79.51 | 76.99 → 77.92 | 74.68 → 75.81 |
| match.possession_pct | 50 → 50 | 50 → 50 | 50 → 50 | 50 → 50 | 50 → 50 |
| match.fouls | 0 → 0 | 0.33 → 0 | 0 → 0.17 | 0.50 → 0.33 | 0 → 0.50 |

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| coord.dual_chaser_ticks_per_min | 385.40 → 399.00 | 406.59 → 375.63 | 350.28 → 343.97 | 384.17 → 375.32 | 378.05 → 368.48 |
| move.side_flips_per_player_min | 36.06 → 37.23 | 35.49 → 35.41 | 22.10 → 22.06 | 56.72 → 57.18 | 32.17 → 32.63 |

Goals fall in the CPU-vs-CPU configurations (5v5 hard 11.3 → 5.7, 11v11 normal 4.3 → 0 per match on these 3 seeds, 11v11 autopilot 8 → 4.3) and are flat in the others: the keeper now commits to a dive kind that reaches the ball and the body contest decides more duels, so 11v11 normal shots also drop 28 → 19. That is a scoring-rate change worth a tuning pass of its own (shot selection and finishing vs the stronger keeper), not something this round hides. Pass completion and possession are within noise. `open_play_pct_of_ticks` drops where more goals or the longer celebration add dead-ball ticks; `open_play_minutes` is unchanged because the match clock does not run during the celebration, so all `*_per_10min` rates stay comparable.

---

# Tool report

# Match analytics

## 5v5 hard vs hard (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty hard --away-difficulty hard`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `cbdcef5ea000d0cb` | 3-3 |
| 2 | `c43ea7af64f2029f` | 2-6 |
| 3 | `e9b54fcd7a74ee67` | 2-1 |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.11, shots_total = 52, ticks_simulated = 39108.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 2.33 | 3.33 | **2.83** |
| offsides | 2.33 | 1 | **1.67** |
| passes_completed_pct | 86.81 | 86.08 | **86.45** |
| possession_pct | 49.69 | 50.31 | **50** |
| shots | 25.67 | 26.33 | **26** |
| shots_on_target | 20 | 22.33 | **21.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catches | 2.33 | 2.33 | **2.33** |
| claims_non_save | 2.33 | 1.33 | **1.83** |
| dive.count | 17.33 | 18.33 | **17.83** |
| dive.down_max_ticks | 40.33 | 42 | **41.17** |
| dive.down_mean_ticks | 29.43 | 28.77 | **29.10** |
| dive.duration_max_ticks | 56.67 | 61 | **58.83** |
| dive.duration_mean_ticks | 37.59 | 36.79 | **37.19** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.77 | 11.39 | **8.58** |
| dive.per_10min | 17.33 | 18.32 | **17.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.59 | 73.80 | **74.19** |
| excursion_mean_s | 0.53 | 0.47 | **0.50** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.67 | 3.67 | **4.17** |
| goals_conceded | 3.33 | 2.33 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 1.33 | **2** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.35 | 3.06 | **3.20** |
| line_dist_max_m | 5.86 | 7.01 | **6.44** |
| line_dist_mean_m | 2.99 | 3.00 | **2.99** |
| parries | 18 | 15.33 | **16.67** |
| pct_outside_6yd | 0.09 | 0.11 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rush_count | 1 | 0.67 | **0.83** |
| rush_per_10min | 1.00 | 0.67 | **0.83** |
| saves | 20.33 | 17.67 | **19** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.51 | 9.34 | **8.92** |
| attacking.anchor_dist_m.forward | 16.07 | 16.17 | **16.12** |
| attacking.anchor_dist_m.goalkeeper | 1.23 | 1.25 | **1.24** |
| attacking.anchor_dist_m.midfielder | 15.63 | 17.26 | **16.45** |
| attacking.anchor_dist_shape_m.defender | 7.67 | 8.42 | **8.04** |
| attacking.anchor_dist_shape_m.forward | 10.72 | 10.97 | **10.84** |
| attacking.anchor_dist_shape_m.midfielder | 10.21 | 11.54 | **10.87** |
| attacking.bbox_area_m2 | 334.0 | 309.4 | **321.7** |
| attacking.bbox_depth_m | 18.27 | 18.18 | **18.23** |
| attacking.bbox_width_m | 16.99 | 15.77 | **16.38** |
| attacking.length_m | 18.27 | 18.18 | **18.23** |
| attacking.nearest_mate_mean_m | 10.30 | 9.79 | **10.05** |
| attacking.nearest_mate_p10_m | 3.75 | 3.40 | **3.57** |
| attacking.pct_of_open_play | 51.08 | 48.92 | **50** |
| attacking.stretch_m | 9.23 | 8.92 | **9.08** |
| attacking.width_m | 16.99 | 15.77 | **16.38** |
| defending.anchor_dist_m.defender | 8.12 | 8.60 | **8.36** |
| defending.anchor_dist_m.forward | 15.79 | 14.91 | **15.35** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.37 | **1.39** |
| defending.anchor_dist_m.midfielder | 14.96 | 15.80 | **15.38** |
| defending.anchor_dist_shape_m.defender | 9.16 | 9.21 | **9.18** |
| defending.anchor_dist_shape_m.forward | 9.79 | 10.15 | **9.97** |
| defending.anchor_dist_shape_m.midfielder | 9.63 | 11.10 | **10.37** |
| defending.bbox_area_m2 | 334.2 | 340.1 | **337.2** |
| defending.bbox_depth_m | 18.82 | 18.65 | **18.74** |
| defending.bbox_width_m | 17.08 | 17.12 | **17.10** |
| defending.length_m | 18.82 | 18.65 | **18.74** |
| defending.line_x_std_m | 6.11 | 5.93 | **6.02** |
| defending.line_x_variance_m2 | 59.71 | 57.69 | **58.70** |
| defending.nearest_mate_mean_m | 10.45 | 10.40 | **10.43** |
| defending.nearest_mate_p10_m | 3.73 | 3.78 | **3.75** |
| defending.pct_of_open_play | 48.92 | 51.08 | **50** |
| defending.pct_outfield_behind_ball | 65.87 | 67.69 | **66.78** |
| defending.stretch_m | 9.46 | 9.42 | **9.44** |
| defending.swarm2_pct | 0.25 | 0.21 | **0.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.08 | 17.12 | **17.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.99 | 23.66 | **22.82** |
| counterpress_pct | 36.67 | 32.65 | **34.66** |
| forward_recovery_speed_mps_0_5s | 6.47 | 6.33 | **6.40** |
| forward_sprint_share_0_5s | 62.56 | 58.86 | **60.71** |
| forward_sprint_share_0_5s_7mps | 45.94 | 42.40 | **44.17** |
| forwards_staying_high_mean | 0.87 | 0.68 | **0.77** |
| in_shape_at_turnover_pct | 58.69 | 67.26 | **62.98** |
| mid_recovery_speed_mps_0_5s | 6.39 | 6.24 | **6.31** |
| mid_sprint_share_0_5s | 62.57 | 59.77 | **61.17** |
| mid_sprint_share_0_5s_7mps | 50.42 | 47.28 | **48.85** |
| outfield_stamina_end_permille | 810 | 827.4 | **818.7** |
| pct_outfield_behind_ball_at_3s | 61.62 | 71.02 | **66.32** |
| pct_outfield_behind_ball_at_6s | 61.81 | 67.95 | **64.88** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.13 | 7.08 | **8.60** |
| time_to_shape_s | 1.10 | 0.51 | **0.80** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.59 | 20.80 | **24.70** |
| time_to_shape_static_s | 0.45 | 0.30 | **0.38** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.23 | 18.49 | **18.36** |
| cluster_pct | 6.57 | 7.43 | **7.00** |
| depth_m | 19.18 | 18.95 | **19.06** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.15 | 12.16 | **12.16** |
| open_options_mean | 1.35 | 1.32 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.70 | 72.97 | **73.84** |
| passes_completed_tracked | 133.3 | 136 | **134.7** |
| release_pass_completed_pct | 77.90 | 69.84 | **73.87** |
| releases_per_10min | 15.32 | 13.99 | **14.66** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 5.66 | 3.00 | **4.33** |
| ticks_with_le1_option_pct | 55.52 | 58.00 | **56.76** |
| width_m | 16.25 | 14.96 | **15.60** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.89 | 11.05 | **10.97** |
| accel_gt10_pct | 50.44 | 51.24 | **50.84** |
| accel_mean_mps2 | 10.87 | 11.03 | **10.95** |
| class_time_pct.0 | 12.60 | 12.30 | **12.45** |
| class_time_pct.1 | 7.03 | 7.37 | **7.20** |
| class_time_pct.2 | 65.53 | 65.84 | **65.68** |
| class_time_pct.3 | 14.84 | 14.49 | **14.66** |
| dspeed_max_mps_per_tick | 4.26 | 4.01 | **4.14** |
| heading_change_p95_deg_per_tick_gt3mps | 3.39 | 3.39 | **3.39** |
| heading_change_pct.0_10 | 99.42 | 99.48 | **99.45** |
| heading_change_pct.10_45 | 0.56 | 0.50 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.19 | 18.06 | **17.62** |
| lateral_accel_mean_mps2 | 8.01 | 8.18 | **8.09** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 109.2 | 116.2 | **112.7** |
| side_flips_by_class.0_share_pct | 38.07 | 37.36 | **37.71** |
| side_flips_by_class.1_per_player_min | 49.05 | 49.91 | **49.48** |
| side_flips_by_class.1_share_pct | 9.53 | 9.61 | **9.57** |
| side_flips_by_class.2_per_player_min | 24.02 | 25.30 | **24.66** |
| side_flips_by_class.2_share_pct | 43.49 | 43.51 | **43.50** |
| side_flips_by_class.3_per_player_min | 21.61 | 25.16 | **23.39** |
| side_flips_by_class.3_share_pct | 8.91 | 9.52 | **9.21** |
| side_flips_cause.desired_per_player_min | 15.05 | 15.45 | **15.25** |
| side_flips_cause.filter_per_player_min | 17.69 | 18.96 | **18.32** |
| side_flips_cause.limiter_per_player_min | 1.94 | 1.95 | **1.95** |
| side_flips_cause.sampler_per_player_min | 1.50 | 1.92 | **1.71** |
| side_flips_per_player_min | 36.18 | 38.28 | **37.23** |
| side_flips_schmitt_per_player_min | 39.90 | 41.62 | **40.76** |
| side_flips_speed_ge3_per_player_min | 46.99 | 50.18 | **48.58** |
| side_flips_speed_lt3_per_player_min | 11.76 | 11.30 | **11.53** |
| speed_oscillation_pct | 4.45 | 4.46 | **4.46** |
| turn_rate_mean_deg_per_s | 98.73 | 98.87 | **98.80** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.03 | 2.03 | **2.03** |
| any.stuck_mean_ticks | 19.48 | 19.48 | **19.48** |
| any.stuck_pairs | 8.67 | 8.67 | **8.67** |
| any.ticks_gt1cm_per_min | 7.43 | 7.43 | **7.43** |
| any.ticks_per_min | 21.92 | 21.92 | **21.92** |
| correction_vel_corrected_p50_mps | 0.70 | 0.70 | **0.70** |
| correction_vel_corrected_p99_mps | 9.93 | 9.56 | **9.75** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.15 | 11.86 | **12.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.03 | 2.03 | **2.03** |
| opponent.stuck_mean_ticks | 19.48 | 19.48 | **19.48** |
| opponent.stuck_pairs | 8.67 | 8.67 | **8.67** |
| opponent.ticks_gt1cm_per_min | 7.43 | 7.43 | **7.43** |
| opponent.ticks_per_min | 21.92 | 21.92 | **21.92** |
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
| depth.carrier_episode_mean_ticks | 8.36 | 8.36 | **8.36** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 782.3 | 782.3 | **782.3** |
| depth.max_cm | 1.79 | 1.79 | **1.79** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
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
| cruise_over72_pct | 37.92 | 37.73 | **37.83** |
| dual_chaser_pct_of_loose | 18.01 | 17.86 | **17.93** |
| dual_chaser_ticks_per_min | 400.5 | 397.5 | **399.0** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.57 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.71 | 0.53 | **0.62** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 6.33 | **8.33** |
| headers_clear | 1.33 | 1.33 | **1.33** |
| headers_pass | 6 | 2.67 | **4.33** |
| headers_shot | 3 | 2.33 | **2.67** |
| jumps_gk | 16.33 | 17.33 | **16.83** |
| jumps_outfield | 25 | 22 | **23.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.23 | 18.74 | 31-46 |
| width_m | 16.38 | 17.10 | 35-48 |
| stretch_m | 9.08 | 9.44 | 7-16 |
| nearest_mate_mean_m | 10.05 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.57 | 3.75 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 12 / 6 | 12 / 7 | 7 / 6 |
| aerial.headers_clear | 1 / 1 | 0 / 1 | 3 / 2 |
| aerial.headers_pass | 8 / 3 | 8 / 4 | 2 / 1 |
| aerial.headers_shot | 3 / 2 | 4 / 2 | 2 / 3 |
| aerial.jumps_gk | 14 / 17 | 18 / 15 | 17 / 20 |
| aerial.jumps_outfield | 27 / 25 | 30 / 18 | 18 / 23 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 1.50 / 1.50 | 2.20 / 2.20 | 2.40 / 2.40 |
| collision.any.stuck_mean_ticks | 19 / 19 | 22.44 / 22.44 | 17 / 17 |
| collision.any.stuck_pairs | 7 / 7 | 9 / 9 | 10 / 10 |
| collision.any.ticks_gt1cm_per_min | 4.00 / 4.00 | 10.40 / 10.40 | 7.90 / 7.90 |
| collision.any.ticks_per_min | 17.08 / 17.08 | 25.50 / 25.50 | 23.19 / 23.19 |
| collision.correction_vel_corrected_p50_mps | 0.92 / 0.92 | 0.70 / 0.68 | 0.48 / 0.50 |
| collision.correction_vel_corrected_p99_mps | 4.38 / 4.54 | 13.14 / 12.27 | 12.27 / 11.88 |
| collision.correction_vel_corrected_pct | 0.07 / 0.07 | 0.10 / 0.09 | 0.08 / 0.08 |
| collision.correction_vel_max_mps | 9.64 / 10.16 | 13.17 / 12.65 | 13.63 / 12.78 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.05 / 0.05 | 0.08 / 0.07 | 0.06 / 0.06 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 1.50 / 1.50 | 2.20 / 2.20 | 2.40 / 2.40 |
| collision.opponent.stuck_mean_ticks | 19 / 19 | 22.44 / 22.44 | 17 / 17 |
| collision.opponent.stuck_pairs | 7 / 7 | 9 / 9 | 10 / 10 |
| collision.opponent.ticks_gt1cm_per_min | 4.00 / 4.00 | 10.40 / 10.40 | 7.90 / 7.90 |
| collision.opponent.ticks_per_min | 17.08 / 17.08 | 25.50 / 25.50 | 23.19 / 23.19 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 8.50 / 8.50 | 6.38 / 6.38 | 10.20 / 10.20 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 634.3 / 634.3 | 887 / 887 | 825.7 / 825.7 |
| collisions.depth.max_cm | 1.78 / 1.78 | 1.80 / 1.80 | 1.80 / 1.80 |
| collisions.depth.mean_cm | 0.61 / 0.61 | 0.81 / 0.81 | 0.69 / 0.69 |
| collisions.depth.onset_closing_speed_mean_mps | 0.97 / 0.97 | 2.31 / 2.31 | 0.93 / 0.93 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 0.97 / 0.97 | 2.31 / 2.31 | 0.93 / 0.93 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 39.12 / 37.46 | 38.07 / 37.61 | 36.57 / 38.14 |
| coord.dual_chaser_pct_of_loose | 18.36 / 20.40 | 17.36 / 16.64 | 18.29 / 16.55 |
| coord.dual_chaser_ticks_per_min | 412.2 / 457.8 | 379.9 / 364 | 409.5 / 370.5 |
| coord.engagers3_pct_of_carrier_ticks | 0.25 / 0 | 0 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 1.70 / 0 | 0 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.94 / 0.52 | 0.12 / 0.40 | 1.06 / 0.66 |
| coord.max_simultaneous_chasers | 4 / 5 | 4 / 4 | 4 / 5 |
| gk.catches | 2 / 3 | 2 / 2 | 3 / 2 |
| gk.claims_non_save | 1 / 1 | 1 / 1 | 5 / 2 |
| gk.dive.count | 17 / 17 | 18 / 17 | 17 / 21 |
| gk.dive.down_max_ticks | 31 / 39 | 49 / 47 | 41 / 40 |
| gk.dive.down_mean_ticks | 27.76 / 29.18 | 30.06 / 29 | 30.47 / 28.14 |
| gk.dive.duration_max_ticks | 39 / 55 | 74 / 72 | 57 / 56 |
| gk.dive.duration_mean_ticks | 34.35 / 37.18 | 39.94 / 37.06 | 38.47 / 36.14 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 11.76 / 17.65 | 5.56 / 11.76 | 0 / 4.76 |
| gk.dive.per_10min | 16.98 / 16.98 | 18 / 17 | 16.99 / 20.99 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 70.35 / 75.29 | 79 / 74.06 | 74.41 / 72.05 |
| gk.excursion_mean_s | 0.80 / 0.53 | 0.47 / 0.88 | 0.33 / 0 |
| gk.excursions_gt1s_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.gathers | 3 / 4 | 3 / 3 | 8 / 4 |
| gk.goals_conceded | 3 / 3 | 6 / 2 | 1 / 2 |
| gk.goals_conceded_gk_gt3m_off_line | 2 / 1 | 5 / 1 | 1 / 2 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 3.37 / 2.86 | 3.17 / 2.78 | 3.51 / 3.54 |
| gk.line_dist_max_m | 5.51 / 7.79 | 6.16 / 7.93 | 5.90 / 5.32 |
| gk.line_dist_mean_m | 2.98 / 2.98 | 3.02 / 3.02 | 2.96 / 2.99 |
| gk.parries | 19 / 14 | 18 / 12 | 17 / 20 |
| gk.pct_outside_6yd | 0.13 / 0.17 | 0.08 / 0.15 | 0.06 / 0 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 1 / 1 | 1 / 1 | 1 / 0 |
| gk.rush_per_10min | 1.00 / 1.00 | 1 / 1 | 1.00 / 0 |
| gk.saves | 21 / 17 | 20 / 14 | 20 / 22 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 3 / 3 | 2 / 6 | 2 / 1 |
| match.offsides | 1 / 1 | 3 / 1 | 3 / 1 |
| match.passes_completed_pct | 88.08 / 84.48 | 87.78 / 88.64 | 84.57 / 85.13 |
| match.possession_pct | 50.59 / 49.41 | 48.34 / 51.66 | 50.14 / 49.86 |
| match.shots | 25 / 26 | 22 / 27 | 30 / 26 |
| match.shots_on_target | 19 / 23 | 16 / 24 | 25 / 20 |
| move.accel_from_pos_mean_mps2 | 10.84 / 10.88 | 10.76 / 11.11 | 11.06 / 11.18 |
| move.accel_gt10_pct | 50.12 / 50.05 | 49.45 / 51.71 | 51.73 / 51.97 |
| move.accel_mean_mps2 | 10.84 / 10.87 | 10.73 / 11.08 | 11.04 / 11.14 |
| move.class_time_pct.0 | 12.75 / 12.43 | 12.59 / 12.25 | 12.46 / 12.23 |
| move.class_time_pct.1 | 6.82 / 7.28 | 7.18 / 7.29 | 7.09 / 7.55 |
| move.class_time_pct.2 | 66.77 / 65.28 | 64.60 / 65.46 | 65.23 / 66.77 |
| move.class_time_pct.3 | 13.66 / 15.01 | 15.64 / 15.00 | 15.21 / 13.45 |
| move.dspeed_max_mps_per_tick | 3.71 / 3.62 | 3.89 / 3.55 | 5.19 / 4.87 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.38 / 3.35 | 3.38 / 3.38 | 3.42 / 3.44 |
| move.heading_change_pct.0_10 | 99.46 / 99.46 | 99.41 / 99.56 | 99.39 / 99.40 |
| move.heading_change_pct.10_45 | 0.52 / 0.53 | 0.56 / 0.42 | 0.58 / 0.57 |
| move.heading_change_pct.45_90 | 0.02 / 0.01 | 0.02 / 0.02 | 0.03 / 0.03 |
| move.heading_change_pct.gt90 | 0 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 17.26 / 17.30 | 17.02 / 17.08 | 17.29 / 19.79 |
| move.lateral_accel_mean_mps2 | 7.96 / 7.96 | 7.88 / 8.29 | 8.18 / 8.29 |
| move.reversals_per_player_min | 0 / 0.04 | 0.02 / 0.02 | 0.02 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 111.4 / 114.1 | 110.8 / 118.1 | 105.5 / 116.4 |
| move.side_flips_by_class.0_share_pct | 38.50 / 37.16 | 39.69 / 38.58 | 36.02 / 36.33 |
| move.side_flips_by_class.1_per_player_min | 47.20 / 52.72 | 44.36 / 45.34 | 55.58 / 51.68 |
| move.side_flips_by_class.1_share_pct | 8.73 / 10.06 | 9.05 / 8.80 | 10.80 / 9.96 |
| move.side_flips_by_class.2_per_player_min | 25.01 / 24.97 | 22.41 / 24.62 | 24.64 / 26.32 |
| move.side_flips_by_class.2_share_pct | 45.28 / 42.71 | 41.17 / 42.96 | 44.02 / 44.86 |
| move.side_flips_by_class.3_per_player_min | 20.21 / 25.58 | 22.66 / 24.15 | 21.97 / 25.75 |
| move.side_flips_by_class.3_share_pct | 7.48 / 10.06 | 10.08 / 9.66 | 9.16 / 8.84 |
| move.side_flips_cause.desired_per_player_min | 15.98 / 15.72 | 14.89 / 14.89 | 14.27 / 15.73 |
| move.side_flips_cause.filter_per_player_min | 17.68 / 18.72 | 16.76 / 18.94 | 18.63 / 19.21 |
| move.side_flips_cause.limiter_per_player_min | 1.82 / 1.64 | 2.02 / 1.76 | 1.98 / 2.46 |
| move.side_flips_cause.sampler_per_player_min | 1.40 / 2.08 | 1.48 / 1.92 | 1.62 / 1.76 |
| move.side_flips_per_player_min | 36.88 / 38.16 | 35.15 / 37.51 | 36.50 / 39.17 |
| move.side_flips_schmitt_per_player_min | 40.68 / 42.44 | 39.92 / 41.12 | 39.11 / 41.31 |
| move.side_flips_speed_ge3_per_player_min | 47.48 / 49.95 | 45.58 / 49.56 | 47.90 / 51.03 |
| move.side_flips_speed_lt3_per_player_min | 11.99 / 11.88 | 11.56 / 9.84 | 11.75 / 12.19 |
| move.speed_oscillation_pct | 4.48 / 4.59 | 4.30 / 4.31 | 4.57 / 4.49 |
| move.turn_rate_mean_deg_per_s | 97.05 / 96.01 | 97.29 / 98.09 | 101.9 / 102.5 |
| shape.attacking.anchor_dist_m.defender | 9.35 / 8.51 | 7.31 / 8.50 | 8.87 / 11.00 |
| shape.attacking.anchor_dist_m.forward | 16.10 / 16.63 | 15.94 / 15.83 | 16.16 / 16.03 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.22 / 1.27 | 1.16 / 1.22 | 1.30 / 1.24 |
| shape.attacking.anchor_dist_m.midfielder | 17.42 / 17.60 | 12.38 / 15.22 | 17.10 / 18.95 |
| shape.attacking.anchor_dist_shape_m.defender | 8.01 / 8.22 | 6.84 / 7.98 | 8.16 / 9.05 |
| shape.attacking.anchor_dist_shape_m.forward | 11.14 / 10.95 | 10.53 / 10.84 | 10.48 / 11.11 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.68 / 11.41 | 7.32 / 10.16 | 11.62 / 13.04 |
| shape.attacking.bbox_area_m2 | 314.2 / 331.9 | 345.5 / 329.3 | 342.5 / 267.1 |
| shape.attacking.bbox_depth_m | 17.69 / 19.32 | 18.18 / 18.70 | 18.94 / 16.52 |
| shape.attacking.bbox_width_m | 16.60 / 15.81 | 17.84 / 16.65 | 16.54 / 14.85 |
| shape.attacking.length_m | 17.69 / 19.32 | 18.18 / 18.70 | 18.94 / 16.52 |
| shape.attacking.nearest_mate_mean_m | 10.02 / 10.19 | 10.59 / 10.14 | 10.29 / 9.04 |
| shape.attacking.nearest_mate_p10_m | 3.71 / 3.42 | 4.15 / 3.68 | 3.39 / 3.10 |
| shape.attacking.pct_of_open_play | 52.08 / 47.92 | 51.62 / 48.38 | 49.55 / 50.45 |
| shape.attacking.stretch_m | 9.01 / 9.25 | 9.38 / 9.28 | 9.31 / 8.23 |
| shape.attacking.width_m | 16.60 / 15.81 | 17.84 / 16.65 | 16.54 / 14.85 |
| shape.defending.anchor_dist_m.defender | 8.56 / 8.00 | 8.06 / 8.32 | 7.76 / 9.47 |
| shape.defending.anchor_dist_m.forward | 16.36 / 15.57 | 15.53 / 13.65 | 15.48 / 15.52 |
| shape.defending.anchor_dist_m.goalkeeper | 1.42 / 1.43 | 1.36 / 1.31 | 1.43 / 1.38 |
| shape.defending.anchor_dist_m.midfielder | 17.31 / 15.93 | 12.69 / 13.20 | 14.87 / 18.28 |
| shape.defending.anchor_dist_shape_m.defender | 9.12 / 9.20 | 9.00 / 8.90 | 9.37 / 9.52 |
| shape.defending.anchor_dist_shape_m.forward | 9.76 / 10.67 | 10.22 / 9.67 | 9.41 / 10.11 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.60 / 11.19 | 7.34 / 8.80 | 9.96 / 13.31 |
| shape.defending.bbox_area_m2 | 321.8 / 338.1 | 329.1 / 354.9 | 351.6 / 327.4 |
| shape.defending.bbox_depth_m | 18.38 / 19.21 | 18.22 / 18.59 | 19.88 / 18.15 |
| shape.defending.bbox_width_m | 16.83 / 16.71 | 17.45 / 18.10 | 16.97 / 16.55 |
| shape.defending.length_m | 18.38 / 19.21 | 18.22 / 18.59 | 19.88 / 18.15 |
| shape.defending.line_x_std_m | 6.08 / 6.36 | 6.21 / 5.91 | 6.04 / 5.53 |
| shape.defending.line_x_variance_m2 | 58.56 / 66.26 | 61.02 / 54.71 | 59.54 / 52.12 |
| shape.defending.nearest_mate_mean_m | 10.27 / 10.29 | 10.39 / 10.73 | 10.69 / 10.19 |
| shape.defending.nearest_mate_p10_m | 4.00 / 3.57 | 3.53 / 4.00 | 3.65 / 3.76 |
| shape.defending.pct_of_open_play | 47.92 / 52.08 | 48.38 / 51.62 | 50.45 / 49.55 |
| shape.defending.pct_outfield_behind_ball | 67.52 / 65.27 | 64.11 / 69.24 | 65.99 / 68.55 |
| shape.defending.stretch_m | 9.28 / 9.55 | 9.42 / 9.58 | 9.67 / 9.12 |
| shape.defending.swarm2_pct | 0.45 / 0.12 | 0.29 / 0.16 | 0 / 0.37 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 16.83 / 16.71 | 17.45 / 18.10 | 16.97 / 16.55 |
| support.carrier_pct_of_open_play | 18.63 / 17.81 | 18.13 / 19.45 | 17.94 / 18.21 |
| support.cluster_pct | 8.45 / 9.54 | 3.51 / 2.53 | 7.77 / 10.23 |
| support.depth_m | 18.82 / 19.92 | 18.64 / 19.14 | 20.07 / 17.79 |
| support.forward_options_mean | 0.26 / 0.19 | 0.26 / 0.18 | 0.21 / 0.30 |
| support.nearest_option_dist_m | 12.08 / 12.13 | 12.24 / 12.64 | 12.14 / 11.72 |
| support.open_options_mean | 1.34 / 1.33 | 1.39 / 1.25 | 1.31 / 1.38 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 74.65 / 79.84 | 78.03 / 69.57 | 71.43 / 69.50 |
| support.passes_completed_tracked | 142 / 129 | 132 / 138 | 126 / 141 |
| support.release_pass_completed_pct | 78.95 / 66.67 | 83.33 / 66.67 | 71.43 / 76.19 |
| support.releases_per_10min | 19.98 / 8.99 | 12 / 12 | 13.99 / 20.99 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 1.00 |
| support.runs_in_behind_per_10min | 4.99 / 2.00 | 7 / 3 | 5.00 / 4.00 |
| support.ticks_with_le1_option_pct | 55.51 / 58.17 | 51.67 / 59.82 | 59.38 / 56.00 |
| support.width_m | 16.02 / 15.00 | 17.01 / 15.93 | 15.70 / 13.96 |
| trans.count_per_10min | 19.98 / 14.98 | 20 / 27 | 25.99 / 28.99 |
| trans.counterpress_pct | 25 / 33.33 | 35 / 37.04 | 50 / 27.59 |
| trans.forward_recovery_speed_mps_0_5s | 6.55 / 6.48 | 6.37 / 6.47 | 6.48 / 6.04 |
| trans.forward_sprint_share_0_5s | 62.77 / 61.59 | 61.23 / 61.70 | 63.67 / 53.29 |
| trans.forward_sprint_share_0_5s_7mps | 48.20 / 44.22 | 42.64 / 46.35 | 47.00 / 36.63 |
| trans.forwards_staying_high_mean | 0.80 / 0.50 | 1 / 0.82 | 0.80 / 0.73 |
| trans.in_shape_at_turnover_pct | 57.89 / 57.14 | 50 / 62.50 | 68.18 / 82.14 |
| trans.mid_recovery_speed_mps_0_5s | 6.34 / 6.22 | 6.34 / 6.48 | 6.49 / 6.02 |
| trans.mid_sprint_share_0_5s | 62.16 / 61.32 | 61.27 / 62.52 | 64.27 / 55.47 |
| trans.mid_sprint_share_0_5s_7mps | 49.59 / 47.38 | 49.26 / 52.38 | 52.41 / 42.08 |
| trans.outfield_stamina_end_permille | 787.8 / 832.5 | 764.8 / 887.2 | 877.5 / 762.5 |
| trans.pct_outfield_behind_ball_at_3s | 62.50 / 71.15 | 64.47 / 64.29 | 57.89 / 77.63 |
| trans.pct_outfield_behind_ball_at_6s | 70 / 67.50 | 47.92 / 59.09 | 67.50 / 77.27 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 5 / 6.67 | 10 / 11.11 | 15.38 / 3.45 |
| trans.time_to_shape_s | 1.05 / 0.41 | 1.31 / 0.90 | 0.93 / 0.22 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 30 / 20 | 25 / 14.81 | 30.77 / 27.59 |
| trans.time_to_shape_static_s | 0.16 / 0.03 | 0.83 / 0.75 | 0.37 / 0.11 |

GK scenario field: not present in the public state.

## 5v5 normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b71234ef2d077ff2` | 4-2 |
| 2 | `75783831e4516e7d` | 5-4 |
| 3 | `b680948c98aa9ef0` | 1-3 |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 91.74, shots_total = 62, ticks_simulated = 39262

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 3.33 | 3 | **3.17** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 87.03 | 87.53 | **87.28** |
| possession_pct | 50.53 | 49.47 | **50** |
| shots | 31.33 | 30.67 | **31** |
| shots_on_target | 26.33 | 26 | **26.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.33 | 2.67 | **1.50** |
| dive.count | 22.33 | 21 | **21.67** |
| dive.down_max_ticks | 43.67 | 36.67 | **40.17** |
| dive.down_mean_ticks | 28.65 | 27.58 | **28.11** |
| dive.duration_max_ticks | 63.33 | 50 | **56.67** |
| dive.duration_mean_ticks | 36.88 | 35.32 | **36.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 12.16 | 9.53 | **10.85** |
| dive.per_10min | 22.33 | 21.00 | **21.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.92 | 71.28 | **73.10** |
| excursion_mean_s | 0 | 0.96 | **0.48** |
| excursions_gt1s_per_10min | 0 | 1.00 | **0.50** |
| gathers | 3 | 4.33 | **3.67** |
| goals_conceded | 3 | 3.33 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.33 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 2.71 | 2.87 | **2.79** |
| line_dist_max_m | 5.01 | 8.42 | **6.71** |
| line_dist_mean_m | 2.98 | 3.01 | **2.99** |
| parries | 20.67 | 21 | **20.83** |
| pct_outside_6yd | 0 | 0.22 | **0.11** |
| pct_outside_box | 0 | 0 | **0** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 23.33 | 22.67 | **23** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.76 | 8.33 | **8.55** |
| attacking.anchor_dist_m.forward | 16.58 | 17.05 | **16.82** |
| attacking.anchor_dist_m.goalkeeper | 1.26 | 1.33 | **1.30** |
| attacking.anchor_dist_m.midfielder | 19.35 | 17.86 | **18.61** |
| attacking.anchor_dist_shape_m.defender | 7.80 | 7.94 | **7.87** |
| attacking.anchor_dist_shape_m.forward | 11.06 | 11.14 | **11.10** |
| attacking.anchor_dist_shape_m.midfielder | 13.71 | 11.95 | **12.83** |
| attacking.bbox_area_m2 | 325.1 | 338.8 | **331.9** |
| attacking.bbox_depth_m | 18.64 | 18.80 | **18.72** |
| attacking.bbox_width_m | 16.54 | 16.89 | **16.71** |
| attacking.length_m | 18.64 | 18.80 | **18.72** |
| attacking.nearest_mate_mean_m | 10.11 | 10.22 | **10.16** |
| attacking.nearest_mate_p10_m | 3.46 | 3.49 | **3.47** |
| attacking.pct_of_open_play | 50.20 | 49.80 | **50** |
| attacking.stretch_m | 9.26 | 9.43 | **9.34** |
| attacking.width_m | 16.54 | 16.89 | **16.71** |
| defending.anchor_dist_m.defender | 7.93 | 8.32 | **8.13** |
| defending.anchor_dist_m.forward | 16.24 | 16.35 | **16.29** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.44 | **1.43** |
| defending.anchor_dist_m.midfielder | 18.03 | 16.41 | **17.22** |
| defending.anchor_dist_shape_m.defender | 9.17 | 9.35 | **9.26** |
| defending.anchor_dist_shape_m.forward | 10.00 | 10.09 | **10.04** |
| defending.anchor_dist_shape_m.midfielder | 12.74 | 11.07 | **11.90** |
| defending.bbox_area_m2 | 344.3 | 354.3 | **349.3** |
| defending.bbox_depth_m | 19.21 | 19.38 | **19.29** |
| defending.bbox_width_m | 16.95 | 17.22 | **17.08** |
| defending.length_m | 19.21 | 19.38 | **19.29** |
| defending.line_x_std_m | 6.06 | 6.26 | **6.16** |
| defending.line_x_variance_m2 | 63.12 | 65.64 | **64.38** |
| defending.nearest_mate_mean_m | 10.48 | 10.58 | **10.53** |
| defending.nearest_mate_p10_m | 3.93 | 3.90 | **3.92** |
| defending.pct_of_open_play | 49.80 | 50.20 | **50** |
| defending.pct_outfield_behind_ball | 66.57 | 64.44 | **65.51** |
| defending.stretch_m | 9.54 | 9.64 | **9.59** |
| defending.swarm2_pct | 1.07 | 0.59 | **0.83** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.95 | 17.22 | **17.08** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.99 | 21.99 | **21.99** |
| counterpress_pct | 30.45 | 40.28 | **35.37** |
| forward_recovery_speed_mps_0_5s | 6.58 | 6.67 | **6.63** |
| forward_sprint_share_0_5s | 63.90 | 65.35 | **64.63** |
| forward_sprint_share_0_5s_7mps | 49.39 | 51.12 | **50.25** |
| forwards_staying_high_mean | 0.85 | 0.82 | **0.83** |
| in_shape_at_turnover_pct | 53.46 | 72.12 | **62.79** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.44 | **6.36** |
| mid_sprint_share_0_5s | 58.68 | 63.07 | **60.88** |
| mid_sprint_share_0_5s_7mps | 47.52 | 52.41 | **49.97** |
| outfield_stamina_end_permille | 902 | 884.8 | **893.4** |
| pct_outfield_behind_ball_at_3s | 62.99 | 67.41 | **65.20** |
| pct_outfield_behind_ball_at_6s | 61.53 | 68.29 | **64.91** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.29 | 8.01 | **10.65** |
| time_to_shape_s | 1.35 | 0.69 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.93 | 27.03 | **28.98** |
| time_to_shape_static_s | 0.86 | 0.38 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.55 | 19.96 | **20.25** |
| cluster_pct | 7.71 | 3.89 | **5.80** |
| depth_m | 20.20 | 20.29 | **20.24** |
| forward_options_mean | 0.22 | 0.19 | **0.20** |
| nearest_option_dist_m | 12.29 | 12.29 | **12.29** |
| open_options_mean | 1.22 | 1.20 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.74 | 70.77 | **69.75** |
| passes_completed_tracked | 115.3 | 114.7 | **115** |
| release_pass_completed_pct | 75.56 | 73.52 | **74.54** |
| releases_per_10min | 11.66 | 9.33 | **10.50** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 4.33 | **4.33** |
| ticks_with_le1_option_pct | 58.19 | 58.76 | **58.47** |
| width_m | 16.13 | 16.32 | **16.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.60 | 10.75 | **10.68** |
| accel_gt10_pct | 49.09 | 49.71 | **49.40** |
| accel_mean_mps2 | 10.59 | 10.74 | **10.66** |
| class_time_pct.0 | 12.38 | 12.33 | **12.36** |
| class_time_pct.1 | 7.07 | 7.20 | **7.14** |
| class_time_pct.2 | 65.59 | 65.45 | **65.52** |
| class_time_pct.3 | 14.96 | 15.01 | **14.99** |
| dspeed_max_mps_per_tick | 3.91 | 3.64 | **3.77** |
| heading_change_p95_deg_per_tick_gt3mps | 3.35 | 3.39 | **3.37** |
| heading_change_pct.0_10 | 99.53 | 99.47 | **99.50** |
| heading_change_pct.10_45 | 0.46 | 0.51 | **0.48** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.03 | 17.10 | **16.57** |
| lateral_accel_mean_mps2 | 7.94 | 8.02 | **7.98** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.5 | 111.7 | **107.1** |
| side_flips_by_class.0_share_pct | 36.61 | 38.11 | **37.36** |
| side_flips_by_class.1_per_player_min | 41.95 | 45.42 | **43.68** |
| side_flips_by_class.1_share_pct | 8.57 | 9.05 | **8.81** |
| side_flips_by_class.2_per_player_min | 23.90 | 24.07 | **23.99** |
| side_flips_by_class.2_share_pct | 45.25 | 43.60 | **44.43** |
| side_flips_by_class.3_per_player_min | 22.17 | 22.21 | **22.19** |
| side_flips_by_class.3_share_pct | 9.56 | 9.24 | **9.40** |
| side_flips_cause.desired_per_player_min | 13.92 | 14.12 | **14.02** |
| side_flips_cause.filter_per_player_min | 17.05 | 17.99 | **17.52** |
| side_flips_cause.limiter_per_player_min | 2.00 | 2.22 | **2.11** |
| side_flips_cause.sampler_per_player_min | 1.69 | 1.83 | **1.76** |
| side_flips_per_player_min | 34.66 | 36.15 | **35.41** |
| side_flips_schmitt_per_player_min | 38.84 | 39.22 | **39.03** |
| side_flips_speed_ge3_per_player_min | 45.43 | 46.86 | **46.15** |
| side_flips_speed_lt3_per_player_min | 10.77 | 12.46 | **11.61** |
| speed_oscillation_pct | 4.33 | 4.45 | **4.39** |
| turn_rate_mean_deg_per_s | 96.58 | 98.18 | **97.38** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.93 | 1.93 | **1.93** |
| any.stuck_mean_ticks | 20.88 | 20.88 | **20.88** |
| any.stuck_pairs | 8 | 8 | **8** |
| any.ticks_gt1cm_per_min | 5.23 | 5.23 | **5.23** |
| any.ticks_per_min | 22.30 | 22.30 | **22.30** |
| correction_vel_corrected_p50_mps | 0.39 | 0.44 | **0.42** |
| correction_vel_corrected_p99_mps | 9.28 | 13.09 | **11.18** |
| correction_vel_corrected_pct | 0.07 | 0.08 | **0.08** |
| correction_vel_max_mps | 9.64 | 13.37 | **11.50** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.06 | **0.05** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.93 | 1.93 | **1.93** |
| opponent.stuck_mean_ticks | 20.88 | 20.88 | **20.88** |
| opponent.stuck_pairs | 8 | 8 | **8** |
| opponent.ticks_gt1cm_per_min | 5.23 | 5.23 | **5.23** |
| opponent.ticks_per_min | 22.30 | 22.30 | **22.30** |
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
| depth.carrier_episode_mean_ticks | 10.50 | 10.50 | **10.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 813.2 | 813.2 | **813.2** |
| depth.max_cm | 1.52 | 1.52 | **1.52** |
| depth.mean_cm | 0.63 | 0.63 | **0.63** |
| depth.onset_closing_speed_mean_mps | 1.54 | 1.54 | **1.54** |
| depth.onset_closing_speed_shallow_mean_mps | 1.54 | 1.54 | **1.54** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.07 | 36.28 | **36.67** |
| dual_chaser_pct_of_loose | 17.78 | 18.44 | **18.11** |
| dual_chaser_ticks_per_min | 368.7 | 382.5 | **375.6** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.29 | **0.18** |
| engagers3_ticks_per_min | 0.50 | 2.23 | **1.37** |
| mark_steal_per_defender_min | 0.63 | 0.70 | **0.66** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 9.33 | **9.83** |
| headers_clear | 1.67 | 2.33 | **2** |
| headers_pass | 6 | 3.67 | **4.83** |
| headers_shot | 2.67 | 3.33 | **3** |
| jumps_gk | 19.67 | 19.33 | **19.50** |
| jumps_outfield | 21 | 20.67 | **20.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.72 | 19.29 | 31-46 |
| width_m | 16.71 | 17.08 | 35-48 |
| stretch_m | 9.34 | 9.59 | 7-16 |
| nearest_mate_mean_m | 10.16 | 10.53 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.47 | 3.92 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 10 / 12 | 11 / 10 | 10 / 6 |
| aerial.headers_clear | 1 / 2 | 2 / 4 | 2 / 1 |
| aerial.headers_pass | 7 / 6 | 7 / 3 | 4 / 2 |
| aerial.headers_shot | 2 / 4 | 2 / 3 | 4 / 3 |
| aerial.jumps_gk | 20 / 17 | 16 / 24 | 23 / 17 |
| aerial.jumps_outfield | 18 / 17 | 22 / 26 | 23 / 19 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.01 / 0.01 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.00 / 0.00 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 0.80 / 0.80 | 1.90 / 1.90 | 3.10 / 3.10 |
| collision.any.stuck_mean_ticks | 15.50 / 15.50 | 23.38 / 23.38 | 23.75 / 23.75 |
| collision.any.stuck_pairs | 4 / 4 | 8 / 8 | 12 / 12 |
| collision.any.ticks_gt1cm_per_min | 0 / 0 | 9.20 / 9.20 | 6.50 / 6.50 |
| collision.any.ticks_per_min | 7.79 / 7.79 | 25.20 / 25.20 | 33.90 / 33.90 |
| collision.correction_vel_corrected_p50_mps | 0.41 / 0.38 | 0.36 / 0.36 | 0.41 / 0.58 |
| collision.correction_vel_corrected_p99_mps | 13.37 / 13.78 | 3.10 / 12.30 | 11.38 / 13.18 |
| collision.correction_vel_corrected_pct | 0.04 / 0.04 | 0.10 / 0.10 | 0.08 / 0.10 |
| collision.correction_vel_max_mps | 13.37 / 13.78 | 3.42 / 12.50 | 12.12 / 13.81 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 / 0.03 | 0.07 / 0.07 | 0.05 / 0.08 |
| collision.opponent.depth_max_m | 0.01 / 0.01 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.00 / 0.00 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 0.80 / 0.80 | 1.90 / 1.90 | 3.10 / 3.10 |
| collision.opponent.stuck_mean_ticks | 15.50 / 15.50 | 23.38 / 23.38 | 23.75 / 23.75 |
| collision.opponent.stuck_pairs | 4 / 4 | 8 / 8 | 12 / 12 |
| collision.opponent.ticks_gt1cm_per_min | 0 / 0 | 9.20 / 9.20 | 6.50 / 6.50 |
| collision.opponent.ticks_per_min | 7.79 / 7.79 | 25.20 / 25.20 | 33.90 / 33.90 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 12 / 12 | 16.50 / 16.50 | 3 / 3 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 520.6 / 520.6 | 863 / 863 | 1056 / 1056 |
| collisions.depth.max_cm | 0.96 / 0.96 | 1.80 / 1.80 | 1.79 / 1.79 |
| collisions.depth.mean_cm | 0.50 / 0.50 | 0.72 / 0.72 | 0.66 / 0.66 |
| collisions.depth.onset_closing_speed_mean_mps | 1.93 / 1.93 | 1.37 / 1.37 | 1.34 / 1.34 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.93 / 1.93 | 1.37 / 1.37 | 1.34 / 1.34 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 37.69 / 35.33 | 34.02 / 33.67 | 39.49 / 39.82 |
| coord.dual_chaser_pct_of_loose | 17.54 / 19.53 | 15.97 / 17.65 | 19.84 / 18.15 |
| coord.dual_chaser_ticks_per_min | 361.6 / 402.6 | 334.6 / 369.8 | 410 / 375.1 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0.06 | 0 / 0.61 | 0.19 / 0.20 |
| coord.engagers3_ticks_per_min | 0 / 0.50 | 0 / 4.70 | 1.50 / 1.50 |
| coord.mark_steal_per_defender_min | 0.61 / 0.34 | 0.37 / 1.28 | 0.90 / 0.49 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 4 | 4 / 4 |
| gk.catches | 3 / 0 | 1 / 2 | 4 / 3 |
| gk.claims_non_save | 0 / 3 | 1 / 3 | 0 / 2 |
| gk.dive.count | 23 / 20 | 16 / 24 | 28 / 19 |
| gk.dive.down_max_ticks | 39 / 31 | 31 / 38 | 61 / 41 |
| gk.dive.down_mean_ticks | 28.96 / 27.20 | 27.12 / 27 | 29.86 / 28.53 |
| gk.dive.duration_max_ticks | 55 / 39 | 39 / 54 | 96 / 57 |
| gk.dive.duration_mean_ticks | 36.96 / 34 | 35.12 / 35 | 38.57 / 36.95 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 0 | 1 / 0 |
| gk.dive.in_goal_scored_pct | 4.35 / 15 | 25 / 8.33 | 7.14 / 5.26 |
| gk.dive.per_10min | 22.98 / 19.99 | 16 / 24 | 28 / 19 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 75.30 / 69.10 | 71.12 / 71.79 | 78.32 / 72.95 |
| gk.excursion_mean_s | 0 / 1.12 | 0 / 0 | 0 / 1.77 |
| gk.excursions_gt1s_per_10min | 0 / 2.00 | 0 / 0 | 0 / 1 |
| gk.gathers | 3 / 3 | 2 / 5 | 4 / 5 |
| gk.goals_conceded | 2 / 4 | 4 / 5 | 3 / 1 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 2 | 4 / 1 | 2 / 1 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 1.76 / 3.01 | 3.23 / 2.38 | 3.15 / 3.23 |
| gk.line_dist_max_m | 5.24 / 9.01 | 4.64 / 5.33 | 5.15 / 10.91 |
| gk.line_dist_mean_m | 2.98 / 3.07 | 3.03 / 2.96 | 2.92 / 3.00 |
| gk.parries | 23 / 20 | 14 / 26 | 25 / 17 |
| gk.pct_outside_6yd | 0 / 0.37 | 0 / 0 | 0 / 0.29 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 0 / 2 | 0 / 0 | 0 / 1 |
| gk.rush_per_10min | 0 / 2.00 | 0 / 0 | 0 / 1 |
| gk.saves | 26 / 20 | 15 / 28 | 29 / 20 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 4 / 2 | 5 / 4 | 1 / 3 |
| match.offsides | 0 / 1 | 2 / 2 | 1 / 0 |
| match.passes_completed_pct | 90.96 / 90.07 | 86.81 / 87.42 | 83.33 / 85.09 |
| match.possession_pct | 52.24 / 47.76 | 51.37 / 48.63 | 47.98 / 52.02 |
| match.shots | 30 / 32 | 38 / 25 | 26 / 35 |
| match.shots_on_target | 24 / 28 | 34 / 19 | 21 / 31 |
| move.accel_from_pos_mean_mps2 | 10.74 / 10.77 | 10.60 / 10.95 | 10.46 / 10.54 |
| move.accel_gt10_pct | 50.11 / 50.62 | 49.28 / 50.54 | 47.89 / 47.96 |
| move.accel_mean_mps2 | 10.71 / 10.76 | 10.60 / 10.94 | 10.45 / 10.51 |
| move.class_time_pct.0 | 12.41 / 12.05 | 12.29 / 12.51 | 12.43 / 12.44 |
| move.class_time_pct.1 | 6.94 / 7.37 | 7.00 / 7.05 | 7.29 / 7.18 |
| move.class_time_pct.2 | 65.45 / 65.11 | 65.21 / 64.81 | 66.12 / 66.44 |
| move.class_time_pct.3 | 15.20 / 15.47 | 15.50 / 15.62 | 14.17 / 13.95 |
| move.dspeed_max_mps_per_tick | 3.96 / 3.59 | 3.53 / 3.68 | 4.23 / 3.65 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.37 / 3.41 | 3.35 / 3.46 | 3.32 / 3.31 |
| move.heading_change_pct.0_10 | 99.53 / 99.51 | 99.53 / 99.49 | 99.52 / 99.41 |
| move.heading_change_pct.10_45 | 0.46 / 0.47 | 0.45 / 0.49 | 0.46 / 0.57 |
| move.heading_change_pct.45_90 | 0.01 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| move.heading_change_pct.gt90 | 0 / 0 | 0.00 / 0.00 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 15.86 / 17.70 | 16.50 / 16.76 | 15.74 / 16.84 |
| move.lateral_accel_mean_mps2 | 8.12 / 8.32 | 8.08 / 8.01 | 7.63 / 7.73 |
| move.reversals_per_player_min | 0 / 0 | 0.02 / 0.02 | 0 / 0.02 |
| move.side_flips_by_class.0_per_player_min | 109.6 / 113.9 | 99.51 / 110.9 | 98.45 / 110.4 |
| move.side_flips_by_class.0_share_pct | 38.16 / 37.32 | 36.90 / 38.69 | 34.78 / 38.32 |
| move.side_flips_by_class.1_per_player_min | 38.92 / 52.39 | 36.90 / 43.15 | 50.02 / 40.73 |
| move.side_flips_by_class.1_share_pct | 7.58 / 10.50 | 7.79 / 8.49 | 10.36 / 8.16 |
| move.side_flips_by_class.2_per_player_min | 23.87 / 23.99 | 23.27 / 23.69 | 24.56 / 24.53 |
| move.side_flips_by_class.2_share_pct | 43.83 / 42.49 | 45.77 / 42.83 | 46.16 / 45.47 |
| move.side_flips_by_class.3_per_player_min | 24.47 / 23.01 | 20.41 / 22.94 | 21.62 / 20.68 |
| move.side_flips_by_class.3_share_pct | 10.44 / 9.68 | 9.54 / 9.99 | 8.71 / 8.04 |
| move.side_flips_cause.desired_per_player_min | 15.76 / 14.12 | 12.21 / 13.94 | 13.78 / 14.32 |
| move.side_flips_cause.filter_per_player_min | 16.40 / 18.88 | 17.24 / 17.88 | 17.52 / 17.20 |
| move.side_flips_cause.limiter_per_player_min | 1.56 / 2.10 | 2.12 / 2.16 | 2.30 / 2.38 |
| move.side_flips_cause.sampler_per_player_min | 1.92 / 1.66 | 1.58 / 1.88 | 1.58 / 1.94 |
| move.side_flips_per_player_min | 35.64 / 36.76 | 33.16 / 35.86 | 35.18 / 35.84 |
| move.side_flips_schmitt_per_player_min | 39.66 / 39.98 | 38.16 / 40.16 | 38.69 / 37.52 |
| move.side_flips_speed_ge3_per_player_min | 46.89 / 47.82 | 44.15 / 46.79 | 45.27 / 45.97 |
| move.side_flips_speed_lt3_per_player_min | 10.39 / 12.08 | 10.25 / 12.55 | 11.67 / 12.75 |
| move.speed_oscillation_pct | 4.29 / 4.46 | 4.27 / 4.38 | 4.42 / 4.51 |
| move.turn_rate_mean_deg_per_s | 98.91 / 100.8 | 98.18 / 100.3 | 92.65 / 93.36 |
| shape.attacking.anchor_dist_m.defender | 7.77 / 7.73 | 9.39 / 6.84 | 9.13 / 10.43 |
| shape.attacking.anchor_dist_m.forward | 17.00 / 17.21 | 15.40 / 16.83 | 17.35 / 17.11 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.22 / 1.31 | 1.19 / 1.38 | 1.37 / 1.30 |
| shape.attacking.anchor_dist_m.midfielder | 18.86 / 19.50 | 19.81 / 14.92 | 19.39 / 19.15 |
| shape.attacking.anchor_dist_shape_m.defender | 7.52 / 7.58 | 8.15 / 7.27 | 7.74 / 8.97 |
| shape.attacking.anchor_dist_shape_m.forward | 10.75 / 11.14 | 11.08 / 10.44 | 11.35 / 11.85 |
| shape.attacking.anchor_dist_shape_m.midfielder | 13.31 / 14.22 | 14.03 / 8.88 | 13.79 / 12.73 |
| shape.attacking.bbox_area_m2 | 312.2 / 331.1 | 326.0 / 351.6 | 337.0 / 333.7 |
| shape.attacking.bbox_depth_m | 18.35 / 18.59 | 19.33 / 19.19 | 18.24 / 18.63 |
| shape.attacking.bbox_width_m | 16.01 / 16.97 | 16.07 / 17.21 | 17.53 / 16.50 |
| shape.attacking.length_m | 18.35 / 18.59 | 19.33 / 19.19 | 18.24 / 18.63 |
| shape.attacking.nearest_mate_mean_m | 9.96 / 10.22 | 10.21 / 10.55 | 10.17 / 9.88 |
| shape.attacking.nearest_mate_p10_m | 3.36 / 3.83 | 3.41 / 3.53 | 3.60 / 3.11 |
| shape.attacking.pct_of_open_play | 51.93 / 48.07 | 47.97 / 52.03 | 50.70 / 49.30 |
| shape.attacking.stretch_m | 9.01 / 9.39 | 9.34 / 9.58 | 9.42 / 9.31 |
| shape.attacking.width_m | 16.01 / 16.97 | 16.07 / 17.21 | 17.53 / 16.50 |
| shape.defending.anchor_dist_m.defender | 7.51 / 7.80 | 7.30 / 7.85 | 8.98 / 9.31 |
| shape.defending.anchor_dist_m.forward | 15.64 / 14.76 | 14.97 / 18.11 | 18.10 / 16.17 |
| shape.defending.anchor_dist_m.goalkeeper | 1.38 / 1.35 | 1.34 / 1.54 | 1.52 / 1.44 |
| shape.defending.anchor_dist_m.midfielder | 17.13 / 17.79 | 18.59 / 13.69 | 18.35 / 17.75 |
| shape.defending.anchor_dist_shape_m.defender | 9.11 / 8.66 | 8.60 / 9.62 | 9.80 / 9.77 |
| shape.defending.anchor_dist_shape_m.forward | 9.07 / 9.07 | 9.57 / 10.90 | 11.36 / 10.30 |
| shape.defending.anchor_dist_shape_m.midfielder | 12.11 / 13.40 | 13.65 / 7.67 | 12.45 / 12.12 |
| shape.defending.bbox_area_m2 | 360.6 / 368.3 | 352.2 / 331.5 | 320.0 / 363.2 |
| shape.defending.bbox_depth_m | 19.25 / 20.20 | 20.11 / 17.59 | 18.27 / 20.34 |
| shape.defending.bbox_width_m | 17.55 / 16.95 | 16.82 / 17.92 | 16.47 / 16.79 |
| shape.defending.length_m | 19.25 / 20.20 | 20.11 / 17.59 | 18.27 / 20.34 |
| shape.defending.line_x_std_m | 5.88 / 6.18 | 6.43 / 5.81 | 5.86 / 6.78 |
| shape.defending.line_x_variance_m2 | 59.42 / 62.83 | 69.29 / 58.96 | 60.65 / 75.14 |
| shape.defending.nearest_mate_mean_m | 10.84 / 10.81 | 10.79 / 10.39 | 9.80 / 10.53 |
| shape.defending.nearest_mate_p10_m | 4.35 / 4.20 | 4.51 / 3.94 | 2.94 / 3.57 |
| shape.defending.pct_of_open_play | 48.07 / 51.93 | 52.03 / 47.97 | 49.30 / 50.70 |
| shape.defending.pct_outfield_behind_ball | 65.16 / 67.45 | 72.67 / 61.42 | 61.87 / 64.46 |
| shape.defending.stretch_m | 9.61 / 9.78 | 9.76 / 9.30 | 9.24 / 9.85 |
| shape.defending.swarm2_pct | 0.64 / 0.39 | 0.48 / 0.56 | 2.11 / 0.82 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 17.55 / 16.95 | 16.82 / 17.92 | 16.47 / 16.79 |
| support.carrier_pct_of_open_play | 21.52 / 20.18 | 21.14 / 18.60 | 18.98 / 21.10 |
| support.cluster_pct | 9.18 / 2.06 | 7.90 / 3.20 | 6.04 / 6.41 |
| support.depth_m | 19.59 / 20.29 | 20.66 / 20.95 | 20.35 / 19.62 |
| support.forward_options_mean | 0.24 / 0.17 | 0.18 / 0.25 | 0.23 / 0.16 |
| support.nearest_option_dist_m | 12.38 / 11.92 | 12.61 / 12.54 | 11.89 / 12.40 |
| support.open_options_mean | 1.29 / 1.27 | 1.14 / 1.29 | 1.24 / 1.04 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 69.01 / 74.78 | 67 / 74.79 | 70.19 / 62.73 |
| support.passes_completed_tracked | 142 / 115 | 100 / 119 | 104 / 110 |
| support.release_pass_completed_pct | 86.67 / 55.56 | 50 / 75 | 90 / 90 |
| support.releases_per_10min | 14.99 / 8.99 | 10 / 8 | 10 / 11 |
| support.run_abandon_per_10min | 0 / 0 | 1 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 4.00 / 7.00 | 3 / 2 | 6 / 4 |
| support.ticks_with_le1_option_pct | 55.22 / 54.01 | 61.35 / 55.79 | 58.00 / 66.46 |
| support.width_m | 15.86 / 17.02 | 15.68 / 16.16 | 16.84 / 15.78 |
| trans.count_per_10min | 22.98 / 23.98 | 19 / 16 | 24 / 26 |
| trans.counterpress_pct | 34.78 / 33.33 | 31.58 / 37.50 | 25 / 50 |
| trans.forward_recovery_speed_mps_0_5s | 6.72 / 6.56 | 6.33 / 6.62 | 6.69 / 6.83 |
| trans.forward_sprint_share_0_5s | 66.58 / 65.41 | 59.58 / 65.38 | 65.56 / 65.25 |
| trans.forward_sprint_share_0_5s_7mps | 51.73 / 49.34 | 44.59 / 51.19 | 51.85 / 52.82 |
| trans.forwards_staying_high_mean | 0.64 / 0.69 | 1 / 1 | 0.90 / 0.78 |
| trans.in_shape_at_turnover_pct | 63.64 / 66.67 | 41.18 / 71.43 | 55.56 / 78.26 |
| trans.mid_recovery_speed_mps_0_5s | 6.38 / 6.24 | 6.11 / 6.69 | 6.36 / 6.37 |
| trans.mid_sprint_share_0_5s | 60.88 / 60.03 | 55.60 / 67.63 | 59.57 / 61.56 |
| trans.mid_sprint_share_0_5s_7mps | 50.51 / 50.24 | 45.62 / 56.10 | 46.44 / 50.90 |
| trans.outfield_stamina_end_permille | 922.8 / 858.2 | 943.8 / 934 | 839.5 / 862.2 |
| trans.pct_outfield_behind_ball_at_3s | 60.53 / 70 | 73.44 / 70.45 | 55.00 / 61.76 |
| trans.pct_outfield_behind_ball_at_6s | 81.82 / 71.15 | 52.78 / 64.29 | 50 / 69.44 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 4.35 / 0 | 10.53 / 12.50 | 25 / 11.54 |
| trans.time_to_shape_s | 1.01 / 0.73 | 1.15 / 0.75 | 1.89 / 0.58 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 21.74 / 16.67 | 21.05 / 37.50 | 50 / 26.92 |
| trans.time_to_shape_static_s | 0.66 / 0.32 | 0.92 / 0.28 | 1.00 / 0.54 |

GK scenario field: not present in the public state.

## 11v11 normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0c9f077c2e95b3e3` | 0-0 |
| 2 | `f13ded8a4869faf0` | 0-0 |
| 3 | `dbb7f32292ffa14d` | 0-0 |

Match meta (mean over seeds): goals_total = 0, open_play_minutes = 10, open_play_pct_of_ticks = 97.82, shots_total = 19, ticks_simulated = 36801.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 0 | 0 | **0** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 80.42 | 78.60 | **79.51** |
| possession_pct | 52.24 | 47.76 | **50** |
| shots | 10.33 | 8.67 | **9.50** |
| shots_on_target | 6 | 6.33 | **6.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 2 | 1.33 | **1.67** |
| dive.count | 5.67 | 4.67 | **5.17** |
| dive.down_max_ticks | 42.67 | 56.33 | **49.50** |
| dive.down_mean_ticks | 34.62 | 36.79 | **35.71** |
| dive.duration_max_ticks | 61.67 | 88 | **74.83** |
| dive.duration_mean_ticks | 45.96 | 50.36 | **48.16** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.per_10min | 5.67 | 4.67 | **5.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 90.13 | 97.43 | **93.78** |
| excursion_mean_s | 1.47 | 1.11 | **1.29** |
| excursions_gt1s_per_10min | 2 | 0.67 | **1.33** |
| gathers | 3.33 | 2.33 | **2.83** |
| goals_conceded | 0 | 0 | **0** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 0 | 0 | **0** |
| line_dist_max_m | 8.56 | 7.58 | **8.07** |
| line_dist_mean_m | 4.47 | 4.40 | **4.44** |
| parries | 5 | 5.33 | **5.17** |
| pct_outside_6yd | 0.51 | 0.28 | **0.39** |
| pct_outside_box | 0 | 0 | **0** |
| rush_count | 2 | 1.67 | **1.83** |
| rush_per_10min | 2 | 1.67 | **1.83** |
| saves | 6.33 | 6.33 | **6.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.03 | 23.55 | **21.79** |
| attacking.anchor_dist_m.forward | 24.97 | 24.83 | **24.90** |
| attacking.anchor_dist_m.goalkeeper | 2.29 | 2.28 | **2.29** |
| attacking.anchor_dist_m.midfielder | 19.98 | 18.55 | **19.27** |
| attacking.anchor_dist_shape_m.defender | 16.09 | 18.96 | **17.52** |
| attacking.anchor_dist_shape_m.forward | 18.76 | 19.22 | **18.99** |
| attacking.anchor_dist_shape_m.midfielder | 13.50 | 11.56 | **12.53** |
| attacking.bbox_area_m2 | 1909.9 | 1979.5 | **1944.7** |
| attacking.bbox_depth_m | 42.26 | 42.05 | **42.16** |
| attacking.bbox_width_m | 44.21 | 45.78 | **45.00** |
| attacking.length_m | 42.26 | 42.05 | **42.16** |
| attacking.nearest_mate_mean_m | 11.82 | 12.09 | **11.95** |
| attacking.nearest_mate_p10_m | 5.60 | 5.38 | **5.49** |
| attacking.pct_of_open_play | 49.96 | 50.04 | **50** |
| attacking.stretch_m | 19.45 | 19.51 | **19.48** |
| attacking.width_m | 44.21 | 45.78 | **45.00** |
| defending.anchor_dist_m.defender | 19.16 | 22.65 | **20.91** |
| defending.anchor_dist_m.forward | 27.91 | 27.34 | **27.63** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.55 | **2.56** |
| defending.anchor_dist_m.midfielder | 19.47 | 18.84 | **19.15** |
| defending.anchor_dist_shape_m.defender | 16.95 | 19.49 | **18.22** |
| defending.anchor_dist_shape_m.forward | 20.39 | 20.93 | **20.66** |
| defending.anchor_dist_shape_m.midfielder | 12.91 | 11.48 | **12.20** |
| defending.bbox_area_m2 | 1531.8 | 1508.6 | **1520.2** |
| defending.bbox_depth_m | 38.43 | 37.40 | **37.92** |
| defending.bbox_width_m | 38.24 | 38.36 | **38.30** |
| defending.length_m | 38.43 | 37.40 | **37.92** |
| defending.line_x_std_m | 6.05 | 6.00 | **6.02** |
| defending.line_x_variance_m2 | 66.51 | 63.42 | **64.97** |
| defending.nearest_mate_mean_m | 10.38 | 10.38 | **10.38** |
| defending.nearest_mate_p10_m | 5.01 | 4.87 | **4.94** |
| defending.pct_of_open_play | 50.04 | 49.96 | **50** |
| defending.pct_outfield_behind_ball | 72.69 | 70.60 | **71.64** |
| defending.stretch_m | 17.14 | 16.75 | **16.94** |
| defending.swarm2_pct | 0.13 | 0.12 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.24 | 38.36 | **38.30** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20 | 14.33 | **17.17** |
| counterpress_pct | 44.98 | 31.71 | **38.34** |
| forward_recovery_speed_mps_0_5s | 7.08 | 7.33 | **7.21** |
| forward_sprint_share_0_5s | 68.76 | 72.67 | **70.71** |
| forward_sprint_share_0_5s_7mps | 58.02 | 61.51 | **59.76** |
| forwards_staying_high_mean | 1.18 | 1.49 | **1.33** |
| in_shape_at_turnover_pct | 73.31 | 40.08 | **56.70** |
| mid_recovery_speed_mps_0_5s | 6.67 | 6.66 | **6.66** |
| mid_sprint_share_0_5s | 64.22 | 63.56 | **63.89** |
| mid_sprint_share_0_5s_7mps | 52.37 | 51.77 | **52.07** |
| outfield_stamina_end_permille | 896.4 | 893.7 | **895.0** |
| pct_outfield_behind_ball_at_3s | 67.23 | 66.14 | **66.69** |
| pct_outfield_behind_ball_at_6s | 82.95 | 75.18 | **79.07** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.32 | 15.06 | **13.19** |
| time_to_shape_s | 0.70 | 2.06 | **1.38** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.35 | 18.69 | **17.52** |
| time_to_shape_static_s | 0.55 | 1.80 | **1.17** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.70 | 14.29 | **14.99** |
| cluster_pct | 5.65 | 8.72 | **7.18** |
| depth_m | 41.41 | 41.04 | **41.23** |
| forward_options_mean | 0.70 | 0.64 | **0.67** |
| nearest_option_dist_m | 12.64 | 13.37 | **13.00** |
| open_options_mean | 3.45 | 3.28 | **3.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.73 | 72.16 | **72.44** |
| passes_completed_tracked | 102 | 99.33 | **100.7** |
| release_pass_completed_pct | 83.33 | 66.67 | **75** |
| releases_per_10min | 2.67 | 5.33 | **4** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 2.33 | 3 | **2.67** |
| ticks_with_le1_option_pct | 19.29 | 22.11 | **20.70** |
| width_m | 43.65 | 45.25 | **44.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.62 | 9.59 | **9.61** |
| accel_gt10_pct | 46.01 | 46.02 | **46.02** |
| accel_mean_mps2 | 9.61 | 9.59 | **9.60** |
| class_time_pct.0 | 6.21 | 6.06 | **6.14** |
| class_time_pct.1 | 2.67 | 2.81 | **2.74** |
| class_time_pct.2 | 71.07 | 72.07 | **71.57** |
| class_time_pct.3 | 20.05 | 19.05 | **19.55** |
| dspeed_max_mps_per_tick | 4.36 | 3.75 | **4.05** |
| heading_change_p95_deg_per_tick_gt3mps | 3.09 | 3.12 | **3.10** |
| heading_change_pct.0_10 | 99.71 | 99.73 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.26 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.11 | 9.66 | **9.39** |
| lateral_accel_mean_mps2 | 7.05 | 7.03 | **7.04** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 96.10 | 97.95 | **97.02** |
| side_flips_by_class.0_share_pct | 27.41 | 26.51 | **26.96** |
| side_flips_by_class.1_per_player_min | 46.66 | 47.46 | **47.06** |
| side_flips_by_class.1_share_pct | 5.69 | 5.98 | **5.84** |
| side_flips_by_class.2_per_player_min | 15.90 | 16.13 | **16.01** |
| side_flips_by_class.2_share_pct | 51.84 | 52.06 | **51.95** |
| side_flips_by_class.3_per_player_min | 16.38 | 18.11 | **17.24** |
| side_flips_by_class.3_share_pct | 15.06 | 15.45 | **15.25** |
| side_flips_cause.desired_per_player_min | 6.64 | 6.87 | **6.76** |
| side_flips_cause.filter_per_player_min | 13.26 | 13.26 | **13.26** |
| side_flips_cause.limiter_per_player_min | 1.08 | 1.30 | **1.19** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.92 | **0.86** |
| side_flips_per_player_min | 21.78 | 22.34 | **22.06** |
| side_flips_schmitt_per_player_min | 34.29 | 33.74 | **34.01** |
| side_flips_speed_ge3_per_player_min | 24.81 | 25.42 | **25.11** |
| side_flips_speed_lt3_per_player_min | 10.76 | 10.65 | **10.70** |
| speed_oscillation_pct | 3.16 | 3.18 | **3.17** |
| turn_rate_mean_deg_per_s | 82.34 | 81.69 | **82.02** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.70 | 2.70 | **2.70** |
| any.stuck_mean_ticks | 23.39 | 23.39 | **23.39** |
| any.stuck_pairs | 12 | 12 | **12** |
| any.ticks_gt1cm_per_min | 11.17 | 11.17 | **11.17** |
| any.ticks_per_min | 36.23 | 36.23 | **36.23** |
| correction_vel_corrected_p50_mps | 0.89 | 0.84 | **0.86** |
| correction_vel_corrected_p99_mps | 10.13 | 5.90 | **8.01** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.74 | 11.07 | **12.41** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.04 | **0.05** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.70 | 2.70 | **2.70** |
| opponent.stuck_mean_ticks | 23.39 | 23.39 | **23.39** |
| opponent.stuck_pairs | 12 | 12 | **12** |
| opponent.ticks_gt1cm_per_min | 11.17 | 11.17 | **11.17** |
| opponent.ticks_per_min | 36.23 | 36.23 | **36.23** |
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
| depth.carrier_episode_mean_ticks | 17.22 | 17.22 | **17.22** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1189 | 1189 | **1189** |
| depth.max_cm | 1.80 | 1.80 | **1.80** |
| depth.mean_cm | 0.67 | 0.67 | **0.67** |
| depth.onset_closing_speed_mean_mps | 1.42 | 1.42 | **1.42** |
| depth.onset_closing_speed_shallow_mean_mps | 1.42 | 1.42 | **1.42** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.92 | 43.07 | **42.49** |
| dual_chaser_pct_of_loose | 14.11 | 13.55 | **13.83** |
| dual_chaser_ticks_per_min | 351.0 | 337.0 | **344.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.21 | 0.20 | **0.20** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 14.33 | **14.67** |
| headers_clear | 0.67 | 2.33 | **1.50** |
| headers_pass | 12.33 | 11 | **11.67** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 5.33 | 4.33 | **4.83** |
| jumps_outfield | 37.33 | 42.33 | **39.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.16 | 37.92 | 31-46 |
| width_m | 45.00 | 38.30 | 35-48 |
| stretch_m | 19.48 (outside) | 16.94 (outside) | 7-16 |
| nearest_mate_mean_m | 11.95 | 10.38 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.49 | 4.94 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 15 / 14 | 12 / 12 | 18 / 17 |
| aerial.headers_clear | 0 / 2 | 0 / 2 | 2 / 3 |
| aerial.headers_pass | 14 / 12 | 10 / 9 | 13 / 12 |
| aerial.headers_shot | 1 / 0 | 2 / 1 | 3 / 2 |
| aerial.jumps_gk | 3 / 3 | 4 / 7 | 9 / 3 |
| aerial.jumps_outfield | 38 / 46 | 35 / 34 | 39 / 47 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 3.10 / 3.10 | 3.60 / 3.60 | 1.40 / 1.40 |
| collision.any.stuck_mean_ticks | 23.41 / 23.41 | 24.44 / 24.44 | 22.33 / 22.33 |
| collision.any.stuck_pairs | 17 / 17 | 16 / 16 | 3 / 3 |
| collision.any.ticks_gt1cm_per_min | 17.80 / 17.80 | 13.20 / 13.20 | 2.50 / 2.50 |
| collision.any.ticks_per_min | 47.40 / 47.40 | 49.80 / 49.80 | 11.50 / 11.50 |
| collision.correction_vel_corrected_p50_mps | 0.99 / 0.92 | 0.53 / 0.55 | 1.13 / 1.05 |
| collision.correction_vel_corrected_p99_mps | 5.48 / 6.89 | 12.46 / 5.26 | 12.45 / 5.55 |
| collision.correction_vel_corrected_pct | 0.08 / 0.07 | 0.07 / 0.06 | 0.04 / 0.04 |
| collision.correction_vel_max_mps | 14.09 / 13.76 | 13.47 / 6.16 | 13.68 / 13.28 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 / 0.06 | 0.05 / 0.05 | 0.04 / 0.03 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 3.10 / 3.10 | 3.60 / 3.60 | 1.40 / 1.40 |
| collision.opponent.stuck_mean_ticks | 23.41 / 23.41 | 24.44 / 24.44 | 22.33 / 22.33 |
| collision.opponent.stuck_pairs | 17 / 17 | 16 / 16 | 3 / 3 |
| collision.opponent.ticks_gt1cm_per_min | 17.80 / 17.80 | 13.20 / 13.20 | 2.50 / 2.50 |
| collision.opponent.ticks_per_min | 47.40 / 47.40 | 49.80 / 49.80 | 11.50 / 11.50 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 11.50 / 11.50 | 18.50 / 18.50 | 21.67 / 21.67 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 1370 / 1370 | 1601 / 1601 | 596 / 596 |
| collisions.depth.max_cm | 1.80 / 1.80 | 1.80 / 1.80 | 1.80 / 1.80 |
| collisions.depth.mean_cm | 0.77 / 0.77 | 0.67 / 0.67 | 0.58 / 0.58 |
| collisions.depth.onset_closing_speed_mean_mps | 0.85 / 0.85 | 1.79 / 1.79 | 1.64 / 1.64 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 0.85 / 0.85 | 1.79 / 1.79 | 1.64 / 1.64 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 42.64 / 43.18 | 41.07 / 42.52 | 42.04 / 43.51 |
| coord.dual_chaser_pct_of_loose | 11.69 / 12.59 | 15.83 / 14.60 | 14.83 / 13.46 |
| coord.dual_chaser_ticks_per_min | 290 / 312.5 | 394.3 / 363.8 | 368.6 / 334.6 |
| coord.engagers3_pct_of_carrier_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.engagers3_ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.mark_steal_per_defender_min | 0.20 / 0.18 | 0.28 / 0.36 | 0.13 / 0.07 |
| coord.max_simultaneous_chasers | 3 / 5 | 4 / 4 | 4 / 4 |
| gk.catches | 1 / 1 | 1 / 1 | 2 / 1 |
| gk.claims_non_save | 3 / 3 | 2 / 1 | 1 / 0 |
| gk.dive.count | 4 / 3 | 4 / 7 | 9 / 4 |
| gk.dive.down_max_ticks | 39 / 50 | 48 / 61 | 41 / 58 |
| gk.dive.down_mean_ticks | 32 / 37.33 | 39.75 / 36.29 | 32.11 / 36.75 |
| gk.dive.duration_max_ticks | 55 / 75 | 73 / 96 | 57 / 93 |
| gk.dive.duration_mean_ticks | 40 / 51 | 56 / 50.57 | 41.89 / 49.50 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 1 | 0 / 1 |
| gk.dive.in_goal_scored_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.per_10min | 4 / 3 | 4 / 7 | 9 / 4 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 80.50 / 99 | 108 / 94.29 | 81.89 / 99 |
| gk.excursion_mean_s | 1.58 / 0.81 | 1.65 / 0.85 | 1.17 / 1.68 |
| gk.excursions_gt1s_per_10min | 3 / 0 | 2 / 1 | 1 / 1 |
| gk.gathers | 4 / 4 | 3 / 2 | 3 / 1 |
| gk.goals_conceded | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_max_m | 9.16 / 6.91 | 9.45 / 8.95 | 7.06 / 6.90 |
| gk.line_dist_mean_m | 4.59 / 4.44 | 4.46 / 4.38 | 4.37 / 4.38 |
| gk.parries | 3 / 8 | 4 / 5 | 8 / 3 |
| gk.pct_outside_6yd | 0.79 / 0.27 | 0.55 / 0.28 | 0.19 / 0.28 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 3 / 2 | 2 / 2 | 1 / 1 |
| gk.rush_per_10min | 3 / 2 | 2 / 2 | 1 / 1 |
| gk.saves | 4 / 9 | 5 / 6 | 10 / 4 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 0 / 0 | 0 / 0 | 0 / 1 |
| match.goals | 0 / 0 | 0 / 0 | 0 / 0 |
| match.offsides | 0 / 2 | 0 / 0 | 0 / 0 |
| match.passes_completed_pct | 82.40 / 80.67 | 81.94 / 78.32 | 76.92 / 76.80 |
| match.possession_pct | 52.83 / 47.17 | 54.34 / 45.66 | 49.57 / 50.43 |
| match.shots | 13 / 5 | 11 / 6 | 7 / 15 |
| match.shots_on_target | 8 / 4 | 6 / 5 | 4 / 10 |
| move.accel_from_pos_mean_mps2 | 9.61 / 9.70 | 9.64 / 9.57 | 9.60 / 9.50 |
| move.accel_gt10_pct | 46.21 / 46.72 | 45.93 / 45.93 | 45.90 / 45.42 |
| move.accel_mean_mps2 | 9.60 / 9.69 | 9.63 / 9.57 | 9.59 / 9.50 |
| move.class_time_pct.0 | 6.06 / 5.95 | 6.27 / 6.10 | 6.30 / 6.13 |
| move.class_time_pct.1 | 2.73 / 2.83 | 2.63 / 2.86 | 2.65 / 2.74 |
| move.class_time_pct.2 | 71.88 / 72.08 | 70.07 / 72.01 | 71.26 / 72.13 |
| move.class_time_pct.3 | 19.32 / 19.13 | 21.03 / 19.03 | 19.80 / 19.00 |
| move.dspeed_max_mps_per_tick | 3.68 / 3.75 | 5.01 / 3.77 | 4.37 / 3.73 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.09 / 3.14 | 3.09 / 3.13 | 3.08 / 3.10 |
| move.heading_change_pct.0_10 | 99.74 / 99.72 | 99.71 / 99.74 | 99.69 / 99.72 |
| move.heading_change_pct.10_45 | 0.24 / 0.26 | 0.28 / 0.25 | 0.30 / 0.26 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0 | 0.00 / 0 | 0.00 / 0.00 |
| move.heading_sign_flips_per_player_min | 8.43 / 9.53 | 9.43 / 10.33 | 9.48 / 9.11 |
| move.lateral_accel_mean_mps2 | 7.12 / 7.12 | 7.03 / 7.03 | 7.01 / 6.95 |
| move.reversals_per_player_min | 0 / 0 | 0.01 / 0 | 0.01 / 0.01 |
| move.side_flips_by_class.0_per_player_min | 95.42 / 98.69 | 97.24 / 109.8 | 95.64 / 85.31 |
| move.side_flips_by_class.0_share_pct | 27.82 / 27.02 | 27.74 / 27.69 | 26.65 / 24.83 |
| move.side_flips_by_class.1_per_player_min | 37.58 / 43.99 | 55.00 / 49.28 | 47.41 / 49.12 |
| move.side_flips_by_class.1_share_pct | 4.94 / 5.73 | 6.58 / 5.82 | 5.56 / 6.39 |
| move.side_flips_by_class.2_per_player_min | 14.85 / 15.37 | 16.04 / 17.24 | 16.80 / 15.76 |
| move.side_flips_by_class.2_share_pct | 51.36 / 50.94 | 51.18 / 51.28 | 52.98 / 53.97 |
| move.side_flips_by_class.3_per_player_min | 17.09 / 18.54 | 15.14 / 19.36 | 16.91 / 16.42 |
| move.side_flips_by_class.3_share_pct | 15.88 / 16.31 | 14.49 / 15.21 | 14.81 / 14.81 |
| move.side_flips_cause.desired_per_player_min | 6.18 / 6.73 | 6.94 / 7.62 | 6.80 / 6.27 |
| move.side_flips_cause.filter_per_player_min | 12.68 / 12.80 | 13.00 / 14.20 | 14.10 / 12.77 |
| move.side_flips_cause.limiter_per_player_min | 1.18 / 1.36 | 1.24 / 1.34 | 0.82 / 1.20 |
| move.side_flips_cause.sampler_per_player_min | 0.75 / 0.86 | 0.79 / 1.06 | 0.88 / 0.83 |
| move.side_flips_per_player_min | 20.79 / 21.75 | 21.97 / 24.21 | 22.60 / 21.07 |
| move.side_flips_schmitt_per_player_min | 33.33 / 33.17 | 35.73 / 36.16 | 33.81 / 31.88 |
| move.side_flips_speed_ge3_per_player_min | 23.59 / 24.62 | 25.18 / 27.60 | 25.65 / 24.05 |
| move.side_flips_speed_lt3_per_player_min | 10.06 / 10.57 | 10.41 / 11.58 | 11.80 / 9.79 |
| move.speed_oscillation_pct | 3.12 / 3.16 | 3.19 / 3.22 | 3.18 / 3.16 |
| move.turn_rate_mean_deg_per_s | 82.37 / 82.90 | 82.66 / 81.75 | 81.99 / 80.42 |
| shape.attacking.anchor_dist_m.defender | 17.73 / 20.53 | 18.49 / 24.76 | 23.87 / 25.37 |
| shape.attacking.anchor_dist_m.forward | 20.53 / 19.82 | 26.34 / 27.77 | 28.03 / 26.90 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.27 / 2.27 | 2.37 / 2.31 | 2.23 / 2.27 |
| shape.attacking.anchor_dist_m.midfielder | 19.38 / 17.54 | 19.20 / 19.29 | 21.38 / 18.83 |
| shape.attacking.anchor_dist_shape_m.defender | 13.46 / 16.05 | 14.42 / 20.90 | 20.38 / 19.95 |
| shape.attacking.anchor_dist_shape_m.forward | 14.76 / 14.24 | 21.29 / 21.99 | 20.22 / 21.44 |
| shape.attacking.anchor_dist_shape_m.midfielder | 13.76 / 10.96 | 13.23 / 12.56 | 13.53 / 11.17 |
| shape.attacking.bbox_area_m2 | 1915.6 / 2024.9 | 1956.8 / 1922.7 | 1857.2 / 1990.8 |
| shape.attacking.bbox_depth_m | 42.12 / 42.67 | 43.08 / 41.68 | 41.58 / 41.81 |
| shape.attacking.bbox_width_m | 44.40 / 46.33 | 44.62 / 44.86 | 43.62 / 46.16 |
| shape.attacking.length_m | 42.12 / 42.67 | 43.08 / 41.68 | 41.58 / 41.81 |
| shape.attacking.nearest_mate_mean_m | 11.88 / 12.45 | 12.12 / 11.90 | 11.46 / 11.92 |
| shape.attacking.nearest_mate_p10_m | 5.99 / 5.65 | 5.84 / 5.28 | 4.98 / 5.20 |
| shape.attacking.pct_of_open_play | 49.21 / 50.79 | 49.61 / 50.39 | 51.06 / 48.94 |
| shape.attacking.stretch_m | 19.49 / 19.72 | 19.82 / 19.29 | 19.03 / 19.52 |
| shape.attacking.width_m | 44.40 / 46.33 | 44.62 / 44.86 | 43.62 / 46.16 |
| shape.defending.anchor_dist_m.defender | 16.53 / 19.30 | 19.26 / 23.99 | 21.69 / 24.67 |
| shape.defending.anchor_dist_m.forward | 23.78 / 22.98 | 30.55 / 28.46 | 29.40 / 30.59 |
| shape.defending.anchor_dist_m.goalkeeper | 2.52 / 2.55 | 2.57 / 2.56 | 2.59 / 2.55 |
| shape.defending.anchor_dist_m.midfielder | 18.83 / 18.00 | 19.42 / 19.08 | 20.15 / 19.44 |
| shape.defending.anchor_dist_shape_m.defender | 14.47 / 16.68 | 16.24 / 21.23 | 20.15 / 20.55 |
| shape.defending.anchor_dist_shape_m.forward | 16.26 / 15.91 | 24.15 / 23.04 | 20.77 / 23.83 |
| shape.defending.anchor_dist_shape_m.midfielder | 13.35 / 11.22 | 12.96 / 12.22 | 12.41 / 11.02 |
| shape.defending.bbox_area_m2 | 1499.1 / 1537.6 | 1555.7 / 1437.2 | 1540.6 / 1551.1 |
| shape.defending.bbox_depth_m | 38.09 / 37.57 | 38.74 / 36.72 | 38.46 / 37.92 |
| shape.defending.bbox_width_m | 37.81 / 38.87 | 38.49 / 37.29 | 38.44 / 38.91 |
| shape.defending.length_m | 38.09 / 37.57 | 38.74 / 36.72 | 38.46 / 37.92 |
| shape.defending.line_x_std_m | 5.32 / 5.40 | 6.23 / 6.05 | 6.59 / 6.54 |
| shape.defending.line_x_variance_m2 | 53.05 / 50.75 | 69.75 / 68.09 | 76.74 / 71.43 |
| shape.defending.nearest_mate_mean_m | 10.57 / 10.68 | 10.40 / 10.00 | 10.16 / 10.45 |
| shape.defending.nearest_mate_p10_m | 5.63 / 4.89 | 4.83 / 4.81 | 4.57 / 4.92 |
| shape.defending.pct_of_open_play | 50.79 / 49.21 | 50.39 / 49.61 | 48.94 / 51.06 |
| shape.defending.pct_outfield_behind_ball | 76.54 / 70.80 | 73.34 / 71.80 | 68.18 / 69.19 |
| shape.defending.stretch_m | 17.04 / 16.90 | 17.41 / 16.46 | 16.96 / 16.90 |
| shape.defending.swarm2_pct | 0.13 / 0.08 | 0 / 0.02 | 0.25 / 0.25 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 37.81 / 38.87 | 38.49 / 37.29 | 38.44 / 38.91 |
| support.carrier_pct_of_open_play | 15.89 / 14.14 | 16.36 / 13.57 | 14.84 / 15.14 |
| support.cluster_pct | 5.63 / 6.72 | 3.01 / 10.54 | 8.31 / 8.90 |
| support.depth_m | 40.90 / 41.78 | 43.28 / 40.10 | 40.05 / 41.24 |
| support.forward_options_mean | 0.66 / 0.74 | 0.70 / 0.58 | 0.75 / 0.59 |
| support.nearest_option_dist_m | 12.62 / 13.43 | 13.22 / 13.46 | 12.07 / 13.20 |
| support.open_options_mean | 3.48 / 3.41 | 3.35 / 3.22 | 3.51 / 3.21 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 75.28 / 80.36 | 71.05 / 64.71 | 71.84 / 71.43 |
| support.passes_completed_tracked | 89 / 112 | 114 / 102 | 103 / 84 |
| support.release_pass_completed_pct | 50 / 75 | 100 / 50 | 100 / 75 |
| support.releases_per_10min | 3 / 4 | 2 / 8 | 3 / 4 |
| support.run_abandon_per_10min | 1 / 1 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 3 / 4 | 2 / 1 | 2 / 4 |
| support.ticks_with_le1_option_pct | 22.67 / 18.54 | 14.74 / 24.84 | 20.45 / 22.95 |
| support.width_m | 43.14 / 45.23 | 44.43 / 45.12 | 43.37 / 45.41 |
| trans.count_per_10min | 19 / 17 | 22 / 11 | 19 / 15 |
| trans.counterpress_pct | 36.84 / 41.18 | 45.45 / 27.27 | 52.63 / 26.67 |
| trans.forward_recovery_speed_mps_0_5s | 7.04 / 7.39 | 7.24 / 7.26 | 6.95 / 7.36 |
| trans.forward_sprint_share_0_5s | 68.46 / 73.65 | 70.82 / 71.76 | 67.01 / 72.59 |
| trans.forward_sprint_share_0_5s_7mps | 58.23 / 63.66 | 60.03 / 58.53 | 55.81 / 62.33 |
| trans.forwards_staying_high_mean | 1.10 / 1.44 | 1 / 1.43 | 1.43 / 1.60 |
| trans.in_shape_at_turnover_pct | 83.33 / 41.67 | 77.78 / 50 | 58.82 / 28.57 |
| trans.mid_recovery_speed_mps_0_5s | 6.66 / 6.48 | 6.85 / 6.63 | 6.51 / 6.86 |
| trans.mid_sprint_share_0_5s | 63.36 / 59.88 | 68.61 / 64.76 | 60.70 / 66.03 |
| trans.mid_sprint_share_0_5s_7mps | 53.21 / 49.47 | 55.19 / 51.97 | 48.70 / 53.86 |
| trans.outfield_stamina_end_permille | 885.7 / 886.5 | 896.5 / 897.6 | 907 / 897 |
| trans.pct_outfield_behind_ball_at_3s | 74.38 / 70.00 | 64.38 / 62 | 62.94 / 66.43 |
| trans.pct_outfield_behind_ball_at_6s | 86 / 81.11 | 85.71 / 71.43 | 77.14 / 73 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 5.26 / 29.41 | 18.18 / 9.09 | 10.53 / 6.67 |
| trans.time_to_shape_s | 0.33 / 2.02 | 0.48 / 1.72 | 1.29 / 2.45 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 5.26 / 29.41 | 22.73 / 0 | 21.05 / 26.67 |
| trans.time_to_shape_static_s | 0.42 / 1.49 | 0.38 / 2.20 | 0.84 / 1.71 |

GK scenario field: not present in the public state.

## 5v5 autopilot-hard vs hard (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty hard --away-difficulty hard --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `c9c26f5cb5dbd92d` | 5-3 |
| 2 | `c261972103f937ad` | 6-5 |
| 3 | `26f6076913d9e63e` | 4-6 |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10, open_play_pct_of_ticks = 88.41, shots_total = 44.33, ticks_simulated = 40723

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0 | **0.33** |
| goals | 5 | 4.67 | **4.83** |
| offsides | 1 | 0.33 | **0.67** |
| passes_completed_pct | 75.51 | 80.33 | **77.92** |
| possession_pct | 62.59 | 37.41 | **50** |
| shots | 35.67 | 8.67 | **22.17** |
| shots_on_target | 26.33 | 7 | **16.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catches | 0 | 4.67 | **2.33** |
| claims_non_save | 19 | 2 | **10.50** |
| dive.count | 7.67 | 25.67 | **16.67** |
| dive.down_max_ticks | 39 | 49 | **44** |
| dive.down_mean_ticks | 27.95 | 29.22 | **28.59** |
| dive.duration_max_ticks | 55.33 | 74.33 | **64.83** |
| dive.duration_mean_ticks | 38.02 | 38.39 | **38.21** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 21.59 | 13.05 | **17.32** |
| dive.per_10min | 7.67 | 25.67 | **16.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.77 | 77.04 | **75.91** |
| excursion_mean_s | 1.04 | 0.54 | **0.79** |
| excursions_gt1s_per_10min | 4.33 | 0.33 | **2.33** |
| gathers | 19 | 6.67 | **12.83** |
| goals_conceded | 4.67 | 5 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 2.33 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 3.06 | 3.06 | **3.06** |
| line_dist_max_m | 10.60 | 7.37 | **8.98** |
| line_dist_mean_m | 3.12 | 2.96 | **3.04** |
| parries | 2.67 | 22 | **12.33** |
| pct_outside_6yd | 1.67 | 0.20 | **0.94** |
| pct_outside_box | 0.02 | 0 | **0.01** |
| rush_count | 9.33 | 1.33 | **5.33** |
| rush_per_10min | 9.33 | 1.33 | **5.33** |
| saves | 2.67 | 26.67 | **14.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.22 | 9.13 | **9.17** |
| attacking.anchor_dist_m.forward | 12.12 | 18.67 | **15.39** |
| attacking.anchor_dist_m.goalkeeper | 1.37 | 1.38 | **1.37** |
| attacking.anchor_dist_m.midfielder | 14.93 | 15.75 | **15.34** |
| attacking.anchor_dist_shape_m.defender | 7.71 | 8.64 | **8.18** |
| attacking.anchor_dist_shape_m.forward | 10.15 | 11.21 | **10.68** |
| attacking.anchor_dist_shape_m.midfielder | 11.45 | 10.39 | **10.92** |
| attacking.bbox_area_m2 | 441.2 | 274.1 | **357.6** |
| attacking.bbox_depth_m | 21.20 | 16.52 | **18.86** |
| attacking.bbox_width_m | 20.29 | 15.58 | **17.93** |
| attacking.length_m | 21.20 | 16.52 | **18.86** |
| attacking.nearest_mate_mean_m | 11.91 | 9.32 | **10.62** |
| attacking.nearest_mate_p10_m | 4.04 | 3.32 | **3.68** |
| attacking.pct_of_open_play | 60.18 | 39.82 | **50** |
| attacking.stretch_m | 10.89 | 8.47 | **9.68** |
| attacking.width_m | 20.29 | 15.58 | **17.93** |
| defending.anchor_dist_m.defender | 7.94 | 8.98 | **8.46** |
| defending.anchor_dist_m.forward | 12.77 | 15.19 | **13.98** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.46 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.75 | 12.69 | **13.72** |
| defending.anchor_dist_shape_m.defender | 8.14 | 9.08 | **8.61** |
| defending.anchor_dist_shape_m.forward | 9.75 | 10.96 | **10.35** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 9.39 | **9.64** |
| defending.bbox_area_m2 | 446.8 | 264.1 | **355.5** |
| defending.bbox_depth_m | 23.83 | 15.71 | **19.77** |
| defending.bbox_width_m | 18.38 | 16.47 | **17.43** |
| defending.length_m | 23.83 | 15.71 | **19.77** |
| defending.line_x_std_m | 8.11 | 4.26 | **6.18** |
| defending.line_x_variance_m2 | 91.17 | 28.51 | **59.84** |
| defending.nearest_mate_mean_m | 12.34 | 9.40 | **10.87** |
| defending.nearest_mate_p10_m | 5.20 | 3.59 | **4.40** |
| defending.pct_of_open_play | 39.82 | 60.18 | **50** |
| defending.pct_outfield_behind_ball | 72.43 | 70.74 | **71.59** |
| defending.stretch_m | 11.08 | 8.40 | **9.74** |
| defending.swarm2_pct | 1.78 | 0.85 | **1.32** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 18.38 | 16.47 | **17.43** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.33 | 59.67 | **48.50** |
| counterpress_pct | 71.18 | 39.93 | **55.55** |
| forward_recovery_speed_mps_0_5s | 6.67 | 6.17 | **6.42** |
| forward_sprint_share_0_5s | 65.16 | 55.75 | **60.45** |
| forward_sprint_share_0_5s_7mps | 51.44 | 40.87 | **46.16** |
| forwards_staying_high_mean | 0.53 | 0.63 | **0.58** |
| in_shape_at_turnover_pct | 74.62 | 47.98 | **61.30** |
| mid_recovery_speed_mps_0_5s | 6.68 | 6.25 | **6.46** |
| mid_sprint_share_0_5s | 65.83 | 57.86 | **61.85** |
| mid_sprint_share_0_5s_7mps | 54.47 | 44.60 | **49.54** |
| outfield_stamina_end_permille | 881.8 | 918.8 | **900.3** |
| pct_outfield_behind_ball_at_3s | 63.02 | 61.10 | **62.06** |
| pct_outfield_behind_ball_at_6s | 63.89 | 67.32 | **65.61** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 33.77 | 26.55 | **30.16** |
| time_to_shape_s | 0.23 | 0.75 | **0.49** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 35.36 | 42.01 | **38.68** |
| time_to_shape_static_s | 0.27 | 0.32 | **0.29** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.46 | 13.08 | **16.77** |
| cluster_pct | 6.43 | 10.64 | **8.54** |
| depth_m | 21.09 | 17.99 | **19.54** |
| forward_options_mean | 0.36 | 0.27 | **0.32** |
| nearest_option_dist_m | 12.66 | 12.46 | **12.56** |
| open_options_mean | 1.37 | 0.92 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.33 | 56.02 | **65.67** |
| passes_completed_tracked | 127 | 96 | **111.5** |
| release_pass_completed_pct | 83.33 | 21.67 | **52.50** |
| releases_per_10min | 2.33 | 4.33 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 7.33 | 2 | **4.67** |
| ticks_with_le1_option_pct | 51.56 | 67.50 | **59.53** |
| width_m | 17.81 | 14.58 | **16.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.31 | 11.94 | **12.13** |
| accel_gt10_pct | 52.28 | 55.06 | **53.67** |
| accel_mean_mps2 | 12.24 | 11.80 | **12.02** |
| class_time_pct.0 | 16.97 | 11.39 | **14.18** |
| class_time_pct.1 | 7.37 | 8.77 | **8.07** |
| class_time_pct.2 | 61.39 | 66.36 | **63.87** |
| class_time_pct.3 | 14.27 | 13.48 | **13.87** |
| dspeed_max_mps_per_tick | 4.36 | 6.22 | **5.29** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.46 | **3.60** |
| heading_change_pct.0_10 | 99.09 | 99.36 | **99.22** |
| heading_change_pct.10_45 | 0.88 | 0.61 | **0.75** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 30.08 | 18.28 | **24.18** |
| lateral_accel_mean_mps2 | 8.68 | 8.59 | **8.63** |
| reversals_per_player_min | 0.01 | 0.05 | **0.03** |
| side_flips_by_class.0_per_player_min | 291.7 | 115.1 | **203.4** |
| side_flips_by_class.0_share_pct | 65.19 | 34.11 | **49.65** |
| side_flips_by_class.1_per_player_min | 139.4 | 45.00 | **92.19** |
| side_flips_by_class.1_share_pct | 13.51 | 10.28 | **11.90** |
| side_flips_by_class.2_per_player_min | 20.75 | 26.30 | **23.53** |
| side_flips_by_class.2_share_pct | 16.78 | 45.41 | **31.10** |
| side_flips_by_class.3_per_player_min | 24.01 | 29.13 | **26.57** |
| side_flips_by_class.3_share_pct | 4.51 | 10.20 | **7.35** |
| side_flips_cause.desired_per_player_min | 59.80 | 13.96 | **36.88** |
| side_flips_cause.filter_per_player_min | 11.66 | 18.42 | **15.04** |
| side_flips_cause.limiter_per_player_min | 3.23 | 3.45 | **3.34** |
| side_flips_cause.sampler_per_player_min | 1.24 | 2.60 | **1.92** |
| side_flips_per_player_min | 75.93 | 38.43 | **57.18** |
| side_flips_schmitt_per_player_min | 38.11 | 39.46 | **38.79** |
| side_flips_speed_ge3_per_player_min | 104.2 | 48.24 | **76.23** |
| side_flips_speed_lt3_per_player_min | 13.08 | 15.52 | **14.30** |
| speed_oscillation_pct | 4.49 | 4.60 | **4.55** |
| turn_rate_mean_deg_per_s | 104.0 | 105.1 | **104.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 4.83 | 4.83 | **4.83** |
| any.stuck_mean_ticks | 28.07 | 28.07 | **28.07** |
| any.stuck_pairs | 16.33 | 16.33 | **16.33** |
| any.ticks_gt1cm_per_min | 21.43 | 21.43 | **21.43** |
| any.ticks_per_min | 57.03 | 57.03 | **57.03** |
| correction_vel_corrected_p50_mps | 1.16 | 0.43 | **0.80** |
| correction_vel_corrected_p99_mps | 11.89 | 12.55 | **12.22** |
| correction_vel_corrected_pct | 0.25 | 0.20 | **0.23** |
| correction_vel_max_mps | 13.51 | 13.59 | **13.55** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.19 | 0.16 | **0.18** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 4.80 | 4.80 | **4.80** |
| opponent.stuck_mean_ticks | 28.07 | 28.07 | **28.07** |
| opponent.stuck_pairs | 16.33 | 16.33 | **16.33** |
| opponent.ticks_gt1cm_per_min | 21.43 | 21.43 | **21.43** |
| opponent.ticks_per_min | 57.03 | 57.03 | **57.03** |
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
| depth.carrier_episode_mean_ticks | 15.03 | 15.03 | **15.03** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1896.3 | 1896.3 | **1896.3** |
| depth.max_cm | 1.79 | 1.79 | **1.79** |
| depth.mean_cm | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 1.05 | 1.05 | **1.05** |
| depth.onset_closing_speed_shallow_mean_mps | 1.05 | 1.05 | **1.05** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.99 | 37.42 | **36.70** |
| dual_chaser_pct_of_loose | 14.94 | 18.40 | **16.67** |
| dual_chaser_ticks_per_min | 336.4 | 414.2 | **375.3** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0.12 | **0.11** |
| engagers3_ticks_per_min | 0.57 | 0.97 | **0.77** |
| mark_steal_per_defender_min | 0.42 | 0.18 | **0.30** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.67 | 6 | **9.33** |
| headers_clear | 2.67 | 2 | **2.33** |
| headers_pass | 8 | 3.67 | **5.83** |
| headers_shot | 2 | 0.33 | **1.17** |
| jumps_gk | 7 | 22.33 | **14.67** |
| jumps_outfield | 35.33 | 17.67 | **26.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.86 | 19.77 | 31-46 |
| width_m | 17.93 | 17.43 | 35-48 |
| stretch_m | 9.68 | 9.74 | 7-16 |
| nearest_mate_mean_m | 10.62 | 10.87 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.68 | 4.40 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 13 / 6 | 10 / 5 | 15 / 7 |
| aerial.headers_clear | 0 / 1 | 3 / 1 | 5 / 4 |
| aerial.headers_pass | 10 / 5 | 6 / 3 | 8 / 3 |
| aerial.headers_shot | 3 / 0 | 1 / 1 | 2 / 0 |
| aerial.jumps_gk | 6 / 26 | 7 / 18 | 8 / 23 |
| aerial.jumps_outfield | 36 / 17 | 32 / 16 | 38 / 20 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 4.20 / 4.20 | 5.40 / 5.40 | 4.90 / 4.90 |
| collision.any.stuck_mean_ticks | 27.69 / 27.69 | 27.13 / 27.13 | 29.39 / 29.39 |
| collision.any.stuck_pairs | 16 / 16 | 15 / 15 | 18 / 18 |
| collision.any.ticks_gt1cm_per_min | 17.40 / 17.40 | 23.10 / 23.10 | 23.80 / 23.80 |
| collision.any.ticks_per_min | 54.20 / 54.20 | 54.80 / 54.80 | 62.10 / 62.10 |
| collision.correction_vel_corrected_p50_mps | 0.38 / 0.44 | 0.37 / 0.44 | 2.72 / 0.43 |
| collision.correction_vel_corrected_p99_mps | 12.30 / 11.93 | 12.35 / 12.88 | 11.01 / 12.83 |
| collision.correction_vel_corrected_pct | 0.16 / 0.17 | 0.20 / 0.21 | 0.38 / 0.22 |
| collision.correction_vel_max_mps | 13.41 / 13.07 | 13.34 / 13.43 | 13.77 / 14.27 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.11 / 0.13 | 0.14 / 0.18 | 0.31 / 0.18 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 4.20 / 4.20 | 5.40 / 5.40 | 4.80 / 4.80 |
| collision.opponent.stuck_mean_ticks | 27.69 / 27.69 | 27.13 / 27.13 | 29.39 / 29.39 |
| collision.opponent.stuck_pairs | 16 / 16 | 15 / 15 | 18 / 18 |
| collision.opponent.ticks_gt1cm_per_min | 17.40 / 17.40 | 23.10 / 23.10 | 23.80 / 23.80 |
| collision.opponent.ticks_per_min | 54.20 / 54.20 | 54.80 / 54.80 | 62.10 / 62.10 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0.00 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0.00 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0.10 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0.10 |
| collisions.depth.carrier_episode_mean_ticks | 11.60 / 11.60 | 12.21 / 12.21 | 21.27 / 21.27 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 1792 / 1792 | 2045 / 2045 | 1852 / 1852 |
| collisions.depth.max_cm | 1.80 / 1.80 | 1.78 / 1.78 | 1.79 / 1.79 |
| collisions.depth.mean_cm | 0.69 / 0.69 | 0.75 / 0.75 | 0.74 / 0.74 |
| collisions.depth.onset_closing_speed_mean_mps | 0.85 / 0.85 | 1.22 / 1.22 | 1.08 / 1.08 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 0.85 / 0.85 | 1.22 / 1.22 | 1.08 / 1.08 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 35.44 / 37.38 | 38.22 / 38.18 | 34.30 / 36.69 |
| coord.dual_chaser_pct_of_loose | 14.63 / 18.70 | 15.56 / 17.59 | 14.63 / 18.91 |
| coord.dual_chaser_ticks_per_min | 328.7 / 420 | 354 / 400.4 | 326.6 / 422.2 |
| coord.engagers3_pct_of_carrier_ticks | 0.34 / 0 | 0 / 0 | 0 / 0.35 |
| coord.engagers3_ticks_per_min | 1.70 / 0 | 0 / 0 | 0 / 2.90 |
| coord.mark_steal_per_defender_min | 0 / 0.21 | 0.75 / 0.21 | 0.51 / 0.11 |
| coord.max_simultaneous_chasers | 4 / 4 | 4 / 4 | 4 / 5 |
| gk.catches | 0 / 3 | 0 / 3 | 0 / 8 |
| gk.claims_non_save | 19 / 3 | 15 / 1 | 23 / 2 |
| gk.dive.count | 4 / 28 | 8 / 26 | 11 / 23 |
| gk.dive.down_max_ticks | 39 / 56 | 47 / 41 | 31 / 50 |
| gk.dive.down_mean_ticks | 27.25 / 30.46 | 30.25 / 28.38 | 26.36 / 28.83 |
| gk.dive.duration_max_ticks | 55 / 91 | 72 / 57 | 39 / 75 |
| gk.dive.duration_mean_ticks | 41.50 / 40.07 | 40.38 / 34.88 | 32.18 / 40.22 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 1 | 0 / 0 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 10.71 | 37.50 / 15.38 | 27.27 / 13.04 |
| gk.dive.per_10min | 4 / 28 | 8 / 26 | 11 / 23 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 73 / 79.50 | 83.12 / 70.85 | 68.18 / 80.78 |
| gk.excursion_mean_s | 1.30 / 0 | 0.84 / 0.60 | 0.98 / 1.02 |
| gk.excursions_gt1s_per_10min | 5 / 0 | 3 / 0 | 5 / 1 |
| gk.gathers | 19 / 6 | 15 / 4 | 23 / 10 |
| gk.goals_conceded | 3 / 5 | 5 / 6 | 6 / 4 |
| gk.goals_conceded_gk_gt3m_off_line | 0 / 2 | 4 / 2 | 2 / 3 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 2.68 / 2.99 | 3.51 / 2.56 | 3.01 / 3.62 |
| gk.line_dist_max_m | 11.68 / 5.47 | 10.09 / 6.52 | 10.03 / 10.11 |
| gk.line_dist_mean_m | 3.20 / 2.95 | 3.06 / 2.96 | 3.11 / 2.95 |
| gk.parries | 2 / 26 | 2 / 20 | 4 / 20 |
| gk.pct_outside_6yd | 2.38 / 0 | 0.84 / 0.10 | 1.79 / 0.51 |
| gk.pct_outside_box | 0.07 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 11 / 0 | 6 / 1 | 11 / 3 |
| gk.rush_per_10min | 11 / 0 | 6 / 1 | 11 / 3 |
| gk.saves | 2 / 29 | 2 / 23 | 4 / 28 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 1 / 0 | 1 / 0 | 0 / 0 |
| match.goals | 5 / 3 | 6 / 5 | 4 / 6 |
| match.offsides | 1 / 0 | 1 / 0 | 1 / 1 |
| match.passes_completed_pct | 77.50 / 82.72 | 74.40 / 78.53 | 74.63 / 79.75 |
| match.possession_pct | 62.95 / 37.05 | 63.76 / 36.24 | 61.06 / 38.94 |
| match.shots | 43 / 4 | 32 / 10 | 32 / 12 |
| match.shots_on_target | 29 / 4 | 27 / 7 | 23 / 10 |
| move.accel_from_pos_mean_mps2 | 12.27 / 12.11 | 12.42 / 11.86 | 12.23 / 11.86 |
| move.accel_gt10_pct | 52.45 / 56.33 | 52.78 / 54.57 | 51.61 / 54.27 |
| move.accel_mean_mps2 | 12.23 / 11.97 | 12.34 / 11.71 | 12.14 / 11.71 |
| move.class_time_pct.0 | 16.97 / 11.49 | 17.12 / 11.39 | 16.81 / 11.30 |
| move.class_time_pct.1 | 7.25 / 8.91 | 6.79 / 8.84 | 8.08 / 8.57 |
| move.class_time_pct.2 | 61.61 / 66.96 | 62.25 / 66.20 | 60.31 / 65.91 |
| move.class_time_pct.3 | 14.17 / 12.65 | 13.84 / 13.57 | 14.80 / 14.22 |
| move.dspeed_max_mps_per_tick | 5.21 / 6.06 | 4.06 / 6.37 | 3.80 / 6.22 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.77 / 3.47 | 3.73 / 3.44 | 3.74 / 3.47 |
| move.heading_change_pct.0_10 | 99.11 / 99.40 | 99.08 / 99.34 | 99.08 / 99.33 |
| move.heading_change_pct.10_45 | 0.87 / 0.57 | 0.89 / 0.63 | 0.89 / 0.64 |
| move.heading_change_pct.45_90 | 0.02 / 0.03 | 0.03 / 0.03 | 0.03 / 0.03 |
| move.heading_change_pct.gt90 | 0.00 / 0.00 | 0.00 / 0.00 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 28.68 / 18.28 | 30.10 / 18.43 | 31.46 / 18.12 |
| move.lateral_accel_mean_mps2 | 8.81 / 8.74 | 8.78 / 8.53 | 8.45 / 8.50 |
| move.reversals_per_player_min | 0.02 / 0.04 | 0.02 / 0.06 | 0 / 0.04 |
| move.side_flips_by_class.0_per_player_min | 291.6 / 110.2 | 285.1 / 113.7 | 298.5 / 121.3 |
| move.side_flips_by_class.0_share_pct | 65.52 / 32.61 | 65.16 / 33.63 | 64.91 / 36.09 |
| move.side_flips_by_class.1_per_player_min | 142.3 / 48.33 | 139.8 / 45.32 | 136.0 / 41.35 |
| move.side_flips_by_class.1_share_pct | 13.65 / 11.09 | 12.67 / 10.40 | 14.22 / 9.34 |
| move.side_flips_by_class.2_per_player_min | 20.35 / 26.77 | 21.04 / 26.78 | 20.85 / 25.37 |
| move.side_flips_by_class.2_share_pct | 16.59 / 46.18 | 17.49 / 46.00 | 16.27 / 44.06 |
| move.side_flips_by_class.3_per_player_min | 22.61 / 31.03 | 25.32 / 28.34 | 24.09 / 28.03 |
| move.side_flips_by_class.3_share_pct | 4.24 / 10.11 | 4.68 / 9.98 | 4.61 / 10.50 |
| move.side_flips_cause.desired_per_player_min | 59.16 / 14.00 | 58.33 / 13.64 | 61.92 / 14.24 |
| move.side_flips_cause.filter_per_player_min | 12.08 / 19.44 | 11.72 / 18.27 | 11.19 / 17.56 |
| move.side_flips_cause.limiter_per_player_min | 3.10 / 3.04 | 3.47 / 3.89 | 3.12 / 3.42 |
| move.side_flips_cause.sampler_per_player_min | 1.22 / 2.32 | 1.40 / 2.74 | 1.08 / 2.72 |
| move.side_flips_per_player_min | 75.56 / 38.81 | 74.91 / 38.54 | 77.32 / 37.95 |
| move.side_flips_schmitt_per_player_min | 38.81 / 40.39 | 37.64 / 39.16 | 37.89 / 38.83 |
| move.side_flips_speed_ge3_per_player_min | 104.2 / 48.64 | 102.3 / 48.26 | 106.1 / 47.82 |
| move.side_flips_speed_lt3_per_player_min | 11.81 / 15.15 | 14.12 / 15.70 | 13.30 / 15.70 |
| move.speed_oscillation_pct | 4.38 / 4.63 | 4.52 / 4.66 | 4.59 / 4.50 |
| move.turn_rate_mean_deg_per_s | 104.2 / 106.4 | 104.8 / 104.6 | 103.1 / 104.4 |
| shape.attacking.anchor_dist_m.defender | 9.66 / 8.17 | 9.38 / 10.16 | 8.63 / 9.05 |
| shape.attacking.anchor_dist_m.forward | 11.42 / 18.80 | 12.69 / 18.58 | 12.23 / 18.63 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.38 / 1.35 | 1.31 / 1.35 | 1.42 / 1.43 |
| shape.attacking.anchor_dist_m.midfielder | 14.32 / 15.67 | 14.33 / 15.28 | 16.13 / 16.32 |
| shape.attacking.anchor_dist_shape_m.defender | 7.63 / 8.23 | 7.97 / 9.29 | 7.53 / 8.41 |
| shape.attacking.anchor_dist_shape_m.forward | 10.09 / 11.16 | 10.77 / 11.71 | 9.59 / 10.76 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.51 / 11.04 | 10.76 / 9.61 | 13.07 / 10.53 |
| shape.attacking.bbox_area_m2 | 427.1 / 268.7 | 421.5 / 258.6 | 475.0 / 295.0 |
| shape.attacking.bbox_depth_m | 20.79 / 16.42 | 21.14 / 15.68 | 21.67 / 17.45 |
| shape.attacking.bbox_width_m | 20.08 / 15.55 | 19.59 / 15.31 | 21.21 / 15.87 |
| shape.attacking.length_m | 20.79 / 16.42 | 21.14 / 15.68 | 21.67 / 17.45 |
| shape.attacking.nearest_mate_mean_m | 11.69 / 9.32 | 11.64 / 9.03 | 12.40 / 9.62 |
| shape.attacking.nearest_mate_p10_m | 3.87 / 3.41 | 3.75 / 3.35 | 4.51 / 3.22 |
| shape.attacking.pct_of_open_play | 59.89 / 40.11 | 61.18 / 38.82 | 59.48 / 40.52 |
| shape.attacking.stretch_m | 10.76 / 8.39 | 10.69 / 8.22 | 11.23 / 8.80 |
| shape.attacking.width_m | 20.08 / 15.55 | 19.59 / 15.31 | 21.21 / 15.87 |
| shape.defending.anchor_dist_m.defender | 7.53 / 8.20 | 8.88 / 9.42 | 7.42 / 9.30 |
| shape.defending.anchor_dist_m.forward | 11.86 / 16.26 | 13.54 / 15.03 | 12.90 / 14.27 |
| shape.defending.anchor_dist_m.goalkeeper | 1.25 / 1.47 | 1.37 / 1.44 | 1.30 / 1.46 |
| shape.defending.anchor_dist_m.midfielder | 14.14 / 13.24 | 14.05 / 12.59 | 16.07 / 12.22 |
| shape.defending.anchor_dist_shape_m.defender | 7.89 / 8.90 | 8.96 / 9.38 | 7.56 / 8.95 |
| shape.defending.anchor_dist_shape_m.forward | 9.53 / 11.51 | 10.57 / 10.95 | 9.16 / 10.41 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.24 / 10.02 | 9.14 / 9.14 | 11.27 / 9.01 |
| shape.defending.bbox_area_m2 | 437.3 / 247.5 | 422.5 / 265.9 | 480.7 / 278.9 |
| shape.defending.bbox_depth_m | 23.72 / 14.93 | 22.77 / 15.67 | 25.00 / 16.52 |
| shape.defending.bbox_width_m | 17.97 / 16.43 | 18.60 / 16.39 | 18.59 / 16.60 |
| shape.defending.length_m | 23.72 / 14.93 | 22.77 / 15.67 | 25.00 / 16.52 |
| shape.defending.line_x_std_m | 8.48 / 4.37 | 7.89 / 4.36 | 7.96 / 4.04 |
| shape.defending.line_x_variance_m2 | 97.39 / 28.64 | 88.08 / 30.31 | 88.05 / 26.56 |
| shape.defending.nearest_mate_mean_m | 12.26 / 9.16 | 12.04 / 9.36 | 12.73 / 9.67 |
| shape.defending.nearest_mate_p10_m | 5.21 / 3.50 | 4.98 / 3.57 | 5.42 / 3.71 |
| shape.defending.pct_of_open_play | 40.11 / 59.89 | 38.82 / 61.18 | 40.52 / 59.48 |
| shape.defending.pct_outfield_behind_ball | 73.83 / 70.81 | 70.65 / 71.07 | 72.83 / 70.34 |
| shape.defending.stretch_m | 10.90 / 8.19 | 10.87 / 8.39 | 11.48 / 8.61 |
| shape.defending.swarm2_pct | 1.97 / 0.45 | 1.63 / 0.43 | 1.75 / 1.69 |
| shape.defending.swarm3_pct | 0.06 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 17.97 / 16.43 | 18.60 / 16.39 | 18.59 / 16.60 |
| support.carrier_pct_of_open_play | 21.50 / 13.32 | 20.90 / 12.81 | 18.98 / 13.09 |
| support.cluster_pct | 6.25 / 8.76 | 7.54 / 12.27 | 5.50 / 10.91 |
| support.depth_m | 20.87 / 18.08 | 21.21 / 17.07 | 21.18 / 18.82 |
| support.forward_options_mean | 0.31 / 0.30 | 0.35 / 0.23 | 0.41 / 0.30 |
| support.nearest_option_dist_m | 12.56 / 12.12 | 12.49 / 12.66 | 12.92 / 12.61 |
| support.open_options_mean | 1.30 / 0.99 | 1.40 / 0.79 | 1.40 / 0.97 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 74.05 / 60.58 | 70.90 / 51.69 | 81.03 / 55.79 |
| support.passes_completed_tracked | 131 / 104 | 134 / 89 | 116 / 95 |
| support.release_pass_completed_pct | 100 / 40 | 100 / 0 | 50 / 25 |
| support.releases_per_10min | 3 / 6 | 2 / 3 | 2 / 4 |
| support.run_abandon_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 5 / 3 | 12 / 0 | 5 / 3 |
| support.ticks_with_le1_option_pct | 55.19 / 65.15 | 49.32 / 72.90 | 50.17 / 64.46 |
| support.width_m | 17.96 / 14.53 | 17.82 / 14.52 | 17.63 / 14.70 |
| trans.count_per_10min | 31 / 55 | 39 / 63 | 42 / 61 |
| trans.counterpress_pct | 67.74 / 32.73 | 74.36 / 44.44 | 71.43 / 42.62 |
| trans.forward_recovery_speed_mps_0_5s | 7.04 / 6.41 | 6.41 / 6.03 | 6.57 / 6.08 |
| trans.forward_sprint_share_0_5s | 71.85 / 60.55 | 60.15 / 52.82 | 63.48 / 53.88 |
| trans.forward_sprint_share_0_5s_7mps | 55.96 / 44.65 | 47.62 / 39.03 | 50.75 / 38.95 |
| trans.forwards_staying_high_mean | 0.33 / 0.62 | 0.75 / 0.69 | 0.50 / 0.57 |
| trans.in_shape_at_turnover_pct | 61.90 / 37.78 | 73.08 / 57.45 | 88.89 / 48.72 |
| trans.mid_recovery_speed_mps_0_5s | 6.78 / 6.22 | 6.82 / 6.17 | 6.43 / 6.37 |
| trans.mid_sprint_share_0_5s | 67.53 / 57.56 | 68.92 / 56.12 | 61.05 / 59.91 |
| trans.mid_sprint_share_0_5s_7mps | 56.61 / 43.85 | 56.63 / 43.22 | 50.18 / 46.74 |
| trans.outfield_stamina_end_permille | 865.5 / 899.2 | 861.5 / 954.8 | 918.2 / 902.5 |
| trans.pct_outfield_behind_ball_at_3s | 67.19 / 63.57 | 62.50 / 56.82 | 59.38 / 62.90 |
| trans.pct_outfield_behind_ball_at_6s | 66.67 / 66.67 | 56.25 / 69.23 | 68.75 / 66.07 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 32.26 / 18.18 | 33.33 / 25.40 | 35.71 / 36.07 |
| trans.time_to_shape_s | 0.28 / 1.03 | 0.33 / 0.52 | 0.08 / 0.68 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 32.26 / 41.82 | 33.33 / 31.75 | 40.48 / 52.46 |
| trans.time_to_shape_static_s | 0.38 / 0.35 | 0.28 / 0.18 | 0.13 / 0.42 |

GK scenario field: not present in the public state.

## 11v11 autopilot-normal vs normal (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty normal --away-difficulty normal --home-controller autopilot`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b681bd32d85b1705` | 3-1 |
| 2 | `b824809f3c1b6e51` | 4-0 |
| 3 | `33de8125db0325ee` | 4-1 |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10, open_play_pct_of_ticks = 93.78, shots_total = 33.33, ticks_simulated = 38387.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0 | **0.50** |
| goals | 3.67 | 0.67 | **2.17** |
| offsides | 0.67 | 0 | **0.33** |
| passes_completed_pct | 75.29 | 76.32 | **75.81** |
| possession_pct | 61.67 | 38.33 | **50** |
| shots | 30 | 3.33 | **16.67** |
| shots_on_target | 22 | 1.67 | **11.83** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catches | 0.67 | 3.33 | **2** |
| claims_non_save | 4.33 | 1.67 | **3** |
| dive.count | 2.33 | 19.67 | **11** |
| dive.down_max_ticks | 29.33 | 51 | **40.17** |
| dive.down_mean_ticks | 35 | 33.41 | **34.20** |
| dive.duration_max_ticks | 43 | 76.33 | **59.67** |
| dive.duration_mean_ticks | 48.05 | 44.02 | **46.03** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 7.22 | **3.61** |
| dive.per_10min | 2.33 | 19.67 | **11** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 94.85 | 87.98 | **91.42** |
| excursion_mean_s | 1.41 | 1.29 | **1.35** |
| excursions_gt1s_per_10min | 3 | 5.67 | **4.33** |
| gathers | 5 | 5 | **5** |
| goals_conceded | 0.67 | 3.67 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 2.33 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| line_dist_at_conceded_shot_mean_m | 2.36 | 3.70 | **3.03** |
| line_dist_max_m | 11.53 | 7.86 | **9.69** |
| line_dist_mean_m | 4.61 | 4.29 | **4.45** |
| parries | 0.33 | 16.67 | **8.50** |
| pct_outside_6yd | 1.01 | 1.97 | **1.49** |
| pct_outside_box | 0 | 0 | **0** |
| rush_count | 4 | 9 | **6.50** |
| rush_per_10min | 4 | 9 | **6.50** |
| saves | 1 | 20 | **10.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.39 | 18.51 | **19.95** |
| attacking.anchor_dist_m.forward | 21.41 | 26.15 | **23.78** |
| attacking.anchor_dist_m.goalkeeper | 2.32 | 2.32 | **2.32** |
| attacking.anchor_dist_m.midfielder | 19.06 | 18.72 | **18.89** |
| attacking.anchor_dist_shape_m.defender | 15.70 | 17.40 | **16.55** |
| attacking.anchor_dist_shape_m.forward | 17.80 | 18.65 | **18.22** |
| attacking.anchor_dist_shape_m.midfielder | 12.69 | 11.45 | **12.07** |
| attacking.bbox_area_m2 | 2125.0 | 1811.1 | **1968.0** |
| attacking.bbox_depth_m | 46.34 | 40.40 | **43.37** |
| attacking.bbox_width_m | 45.25 | 43.30 | **44.27** |
| attacking.length_m | 46.34 | 40.40 | **43.37** |
| attacking.nearest_mate_mean_m | 12.46 | 11.42 | **11.94** |
| attacking.nearest_mate_p10_m | 6.16 | 4.89 | **5.53** |
| attacking.pct_of_open_play | 58.62 | 41.38 | **50** |
| attacking.stretch_m | 20.54 | 18.53 | **19.54** |
| attacking.width_m | 45.25 | 43.30 | **44.27** |
| defending.anchor_dist_m.defender | 20.92 | 19.68 | **20.30** |
| defending.anchor_dist_m.forward | 21.92 | 27.19 | **24.56** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.60 | **2.53** |
| defending.anchor_dist_m.midfielder | 18.31 | 18.78 | **18.55** |
| defending.anchor_dist_shape_m.defender | 15.87 | 18.44 | **17.16** |
| defending.anchor_dist_shape_m.forward | 17.71 | 20.83 | **19.27** |
| defending.anchor_dist_shape_m.midfielder | 12.03 | 12.03 | **12.03** |
| defending.bbox_area_m2 | 1805.0 | 1426.0 | **1615.5** |
| defending.bbox_depth_m | 43.99 | 36.30 | **40.15** |
| defending.bbox_width_m | 39.93 | 37.77 | **38.85** |
| defending.length_m | 43.99 | 36.30 | **40.15** |
| defending.line_x_std_m | 7.36 | 5.03 | **6.20** |
| defending.line_x_variance_m2 | 86.67 | 43.44 | **65.05** |
| defending.nearest_mate_mean_m | 11.40 | 10.04 | **10.72** |
| defending.nearest_mate_p10_m | 5.85 | 4.40 | **5.13** |
| defending.pct_of_open_play | 41.38 | 58.62 | **50** |
| defending.pct_outfield_behind_ball | 78.73 | 65.04 | **71.89** |
| defending.stretch_m | 18.90 | 16.02 | **17.46** |
| defending.swarm2_pct | 0.68 | 0.30 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.93 | 37.77 | **38.85** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.67 | 38 | **32.33** |
| counterpress_pct | 74.87 | 54.27 | **64.57** |
| forward_recovery_speed_mps_0_5s | 7.31 | 6.93 | **7.12** |
| forward_sprint_share_0_5s | 72.94 | 66.83 | **69.89** |
| forward_sprint_share_0_5s_7mps | 61.64 | 55.31 | **58.47** |
| forwards_staying_high_mean | 1.50 | 1.56 | **1.53** |
| in_shape_at_turnover_pct | 74.13 | 47.38 | **60.75** |
| mid_recovery_speed_mps_0_5s | 6.74 | 6.42 | **6.58** |
| mid_sprint_share_0_5s | 65.25 | 60.17 | **62.71** |
| mid_sprint_share_0_5s_7mps | 53.14 | 46.54 | **49.84** |
| outfield_stamina_end_permille | 891.6 | 863.0 | **877.3** |
| pct_outfield_behind_ball_at_3s | 70.36 | 64.00 | **67.18** |
| pct_outfield_behind_ball_at_6s | 80.56 | 66.22 | **73.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.23 | 27.23 | **22.73** |
| time_to_shape_s | 0.63 | 1.49 | **1.06** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.52 | 46.53 | **33.02** |
| time_to_shape_static_s | 0.59 | 1.00 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.94 | 11.62 | **15.78** |
| cluster_pct | 5.15 | 9.25 | **7.20** |
| depth_m | 44.06 | 39.25 | **41.66** |
| forward_options_mean | 0.59 | 0.65 | **0.62** |
| nearest_option_dist_m | 13.51 | 11.61 | **12.56** |
| open_options_mean | 2.66 | 2.52 | **2.59** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.29 | 52.10 | **61.69** |
| passes_completed_tracked | 103.3 | 85.33 | **94.33** |
| release_pass_completed_pct | 100 | 0 | **50** |
| releases_per_10min | 0.33 | 0.33 | **0.33** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.67 | 1 | **2.33** |
| ticks_with_le1_option_pct | 33.55 | 45.30 | **39.42** |
| width_m | 43.45 | 43.45 | **43.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.19 | 10.39 | **10.29** |
| accel_gt10_pct | 48.06 | 51.03 | **49.54** |
| accel_mean_mps2 | 10.18 | 10.35 | **10.27** |
| class_time_pct.0 | 7.81 | 5.52 | **6.67** |
| class_time_pct.1 | 3.07 | 3.55 | **3.31** |
| class_time_pct.2 | 68.73 | 77.04 | **72.88** |
| class_time_pct.3 | 20.39 | 13.89 | **17.14** |
| dspeed_max_mps_per_tick | 4.19 | 6.12 | **5.15** |
| heading_change_p95_deg_per_tick_gt3mps | 3.22 | 3.16 | **3.19** |
| heading_change_pct.0_10 | 99.66 | 99.69 | **99.67** |
| heading_change_pct.10_45 | 0.33 | 0.30 | **0.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.00 | 10.64 | **13.32** |
| lateral_accel_mean_mps2 | 7.55 | 7.71 | **7.63** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 295.3 | 99.43 | **197.3** |
| side_flips_by_class.0_share_pct | 56.49 | 22.44 | **39.47** |
| side_flips_by_class.1_per_player_min | 122.9 | 46.67 | **84.76** |
| side_flips_by_class.1_share_pct | 9.22 | 6.65 | **7.94** |
| side_flips_by_class.2_per_player_min | 15.05 | 18.15 | **16.60** |
| side_flips_by_class.2_share_pct | 25.35 | 57.23 | **41.29** |
| side_flips_by_class.3_per_player_min | 17.91 | 24.03 | **20.97** |
| side_flips_by_class.3_share_pct | 8.94 | 13.68 | **11.31** |
| side_flips_cause.desired_per_player_min | 27.73 | 6.55 | **17.14** |
| side_flips_cause.filter_per_player_min | 10.69 | 15.23 | **12.96** |
| side_flips_cause.limiter_per_player_min | 1.58 | 1.43 | **1.51** |
| side_flips_cause.sampler_per_player_min | 0.81 | 1.23 | **1.02** |
| side_flips_per_player_min | 40.81 | 24.44 | **32.63** |
| side_flips_schmitt_per_player_min | 32.57 | 35.46 | **34.01** |
| side_flips_speed_ge3_per_player_min | 48.90 | 26.90 | **37.90** |
| side_flips_speed_lt3_per_player_min | 11.40 | 14.14 | **12.77** |
| speed_oscillation_pct | 3.18 | 3.36 | **3.27** |
| turn_rate_mean_deg_per_s | 85.37 | 88.48 | **86.93** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 4.17 | 4.17 | **4.17** |
| any.stuck_mean_ticks | 27.57 | 27.57 | **27.57** |
| any.stuck_pairs | 20 | 20 | **20** |
| any.ticks_gt1cm_per_min | 25.03 | 25.03 | **25.03** |
| any.ticks_per_min | 64.27 | 64.27 | **64.27** |
| correction_vel_corrected_p50_mps | 0.52 | 0.57 | **0.54** |
| correction_vel_corrected_p99_mps | 8.26 | 10.90 | **9.58** |
| correction_vel_corrected_pct | 0.09 | 0.11 | **0.10** |
| correction_vel_max_mps | 13.06 | 13.19 | **13.12** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.09 | **0.08** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 4.17 | 4.17 | **4.17** |
| opponent.stuck_mean_ticks | 27.57 | 27.57 | **27.57** |
| opponent.stuck_pairs | 20 | 20 | **20** |
| opponent.ticks_gt1cm_per_min | 25.03 | 25.03 | **25.03** |
| opponent.ticks_per_min | 64.27 | 64.27 | **64.27** |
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
| depth.carrier_episode_mean_ticks | 20.52 | 20.52 | **20.52** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1878.3 | 1878.3 | **1878.3** |
| depth.max_cm | 1.79 | 1.79 | **1.79** |
| depth.mean_cm | 0.77 | 0.77 | **0.77** |
| depth.onset_closing_speed_mean_mps | 1.49 | 1.49 | **1.49** |
| depth.onset_closing_speed_shallow_mean_mps | 1.49 | 1.49 | **1.49** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.58 | 45.24 | **44.91** |
| dual_chaser_pct_of_loose | 13.47 | 17.33 | **15.40** |
| dual_chaser_ticks_per_min | 321.8 | 415.2 | **368.5** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.27 | **0.17** |
| engagers3_ticks_per_min | 0.30 | 1.87 | **1.08** |
| mark_steal_per_defender_min | 0.08 | 0.31 | **0.19** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19.33 | 12.33 | **15.83** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 14.67 | 10 | **12.33** |
| headers_shot | 3.67 | 0.67 | **2.17** |
| jumps_gk | 2.33 | 17 | **9.67** |
| jumps_outfield | 43.33 | 31.33 | **37.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 43.37 | 40.15 | 31-46 |
| width_m | 44.27 | 38.85 | 35-48 |
| stretch_m | 19.54 (outside) | 17.46 (outside) | 7-16 |
| nearest_mate_mean_m | 11.94 | 10.72 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.53 | 5.13 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

### Per seed (home / away)

| metric | seed 1 | seed 2 | seed 3 |
|---|---:|---:|---:|
| aerial.headers | 17 / 11 | 22 / 15 | 19 / 11 |
| aerial.headers_clear | 0 / 0 | 2 / 3 | 1 / 2 |
| aerial.headers_pass | 15 / 9 | 13 / 12 | 16 / 9 |
| aerial.headers_shot | 2 / 2 | 7 / 0 | 2 / 0 |
| aerial.jumps_gk | 5 / 17 | 0 / 24 | 2 / 10 |
| aerial.jumps_outfield | 41 / 30 | 44 / 32 | 45 / 32 |
| aerial.max_airborne_outfield | 1 / 1 | 1 / 1 | 1 / 1 |
| collision.any.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.any.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.any.events_per_min | 4.60 / 4.60 | 4.40 / 4.40 | 3.50 / 3.50 |
| collision.any.stuck_mean_ticks | 31.47 / 31.47 | 24.84 / 24.84 | 26.39 / 26.39 |
| collision.any.stuck_pairs | 17 / 17 | 25 / 25 | 18 / 18 |
| collision.any.ticks_gt1cm_per_min | 25.60 / 25.60 | 27.90 / 27.90 | 21.60 / 21.60 |
| collision.any.ticks_per_min | 66.20 / 66.20 | 71.10 / 71.10 | 55.50 / 55.50 |
| collision.correction_vel_corrected_p50_mps | 0.49 / 0.54 | 0.63 / 0.65 | 0.43 / 0.52 |
| collision.correction_vel_corrected_p99_mps | 7.22 / 10.05 | 6.39 / 11.02 | 11.17 / 11.64 |
| collision.correction_vel_corrected_pct | 0.10 / 0.11 | 0.11 / 0.12 | 0.07 / 0.09 |
| collision.correction_vel_max_mps | 13.72 / 13.13 | 11.81 / 13.34 | 13.65 / 13.08 |
| collision.correction_vel_p50_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p95_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_p99_mps | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 / 0.09 | 0.09 / 0.10 | 0.05 / 0.07 |
| collision.opponent.depth_max_m | 0.02 / 0.02 | 0.02 / 0.02 | 0.02 / 0.02 |
| collision.opponent.depth_mean_m | 0.01 / 0.01 | 0.01 / 0.01 | 0.01 / 0.01 |
| collision.opponent.events_per_min | 4.60 / 4.60 | 4.40 / 4.40 | 3.50 / 3.50 |
| collision.opponent.stuck_mean_ticks | 31.47 / 31.47 | 24.84 / 24.84 | 26.39 / 26.39 |
| collision.opponent.stuck_pairs | 17 / 17 | 25 / 25 | 18 / 18 |
| collision.opponent.ticks_gt1cm_per_min | 25.60 / 25.60 | 27.90 / 27.90 | 21.60 / 21.60 |
| collision.opponent.ticks_per_min | 66.20 / 66.20 | 71.10 / 71.10 | 55.50 / 55.50 |
| collision.teammate.depth_max_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.depth_mean_m | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.events_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_mean_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.stuck_pairs | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_gt1cm_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collision.teammate.ticks_per_min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_episode_mean_ticks | 24 / 24 | 19.25 / 19.25 | 18.31 / 18.31 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 1728 / 1728 | 1959 / 1959 | 1948 / 1948 |
| collisions.depth.max_cm | 1.80 / 1.80 | 1.79 / 1.79 | 1.79 / 1.79 |
| collisions.depth.mean_cm | 0.78 / 0.78 | 0.79 / 0.79 | 0.75 / 0.75 |
| collisions.depth.onset_closing_speed_mean_mps | 1.82 / 1.82 | 1.56 / 1.56 | 1.09 / 1.09 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.82 / 1.82 | 1.56 / 1.56 | 1.09 / 1.09 |
| collisions.depth.restart_onset_episodes_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt10cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| collisions.depth.ticks_gt5cm_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| coord.cruise_over72_pct | 44.49 / 44.70 | 44.76 / 45.53 | 44.49 / 45.49 |
| coord.dual_chaser_pct_of_loose | 13.71 / 16.49 | 12.44 / 20.87 | 14.24 / 14.63 |
| coord.dual_chaser_ticks_per_min | 336.6 / 404.8 | 299.5 / 502.4 | 329.3 / 338.3 |
| coord.engagers3_pct_of_carrier_ticks | 0.18 / 0.73 | 0 / 0 | 0 / 0.09 |
| coord.engagers3_ticks_per_min | 0.90 / 4.80 | 0 / 0 | 0 / 0.80 |
| coord.mark_steal_per_defender_min | 0.07 / 0.11 | 0 / 0.40 | 0.17 / 0.42 |
| coord.max_simultaneous_chasers | 4 / 5 | 4 / 4 | 3 / 4 |
| gk.catches | 2 / 2 | 0 / 7 | 0 / 1 |
| gk.claims_non_save | 8 / 1 | 0 / 1 | 5 / 3 |
| gk.dive.count | 5 / 17 | 0 / 25 | 2 / 17 |
| gk.dive.down_max_ticks | 41 / 41 | 0 / 61 | 47 / 51 |
| gk.dive.down_mean_ticks | 31 / 31.41 | NaN / 35.52 | 39 / 33.29 |
| gk.dive.duration_max_ticks | 57 / 57 | 0 / 96 | 72 / 76 |
| gk.dive.duration_mean_ticks | 40.60 / 41.29 | NaN / 48.88 | 55.50 / 41.88 |
| gk.dive.frozen_ticks | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.frozen_ticks_per_10min | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.gt90_count | 0 / 0 | 0 / 1 | 0 / 0 |
| gk.dive.in_goal_scored_pct | 0 / 0 | 0 / 4 | 0 / 17.65 |
| gk.dive.per_10min | 5 / 17 | 0 / 25 | 2 / 17 |
| gk.dive.reset_by_kickoff_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.dive.to_normal_mean_ticks | 80.20 / 80.47 | NaN / 97.12 | 109.5 / 86.35 |
| gk.excursion_mean_s | 1.48 / 1.18 | 1.02 / 1.27 | 1.72 / 1.44 |
| gk.excursions_gt1s_per_10min | 5 / 4 | 1 / 6 | 3 / 7 |
| gk.gathers | 10 / 3 | 0 / 8 | 5 / 4 |
| gk.goals_conceded | 1 / 3 | 0 / 4 | 1 / 4 |
| gk.goals_conceded_gk_gt3m_off_line | 1 / 1 | 0 / 2 | 1 / 4 |
| gk.goals_conceded_no_shot_found | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.line_dist_at_conceded_shot_mean_m | 3.56 / 2.29 | 0 / 3.81 | 3.52 / 5.00 |
| gk.line_dist_max_m | 13.64 / 6.16 | 6.66 / 7.46 | 14.27 / 9.96 |
| gk.line_dist_mean_m | 4.47 / 4.38 | 4.69 / 4.04 | 4.68 / 4.46 |
| gk.parries | 1 / 14 | 0 / 21 | 0 / 15 |
| gk.pct_outside_6yd | 1.73 / 1.18 | 0.17 / 2.32 | 1.14 / 2.40 |
| gk.pct_outside_box | 0 / 0 | 0 / 0 | 0 / 0 |
| gk.rush_count | 7 / 6 | 1 / 11 | 4 / 10 |
| gk.rush_per_10min | 7 / 6 | 1 / 11 | 4 / 10 |
| gk.saves | 3 / 16 | 0 / 28 | 0 / 16 |
| gk.tips_over | 0 / 0 | 0 / 0 | 0 / 0 |
| match.fouls | 3 / 0 | 0 / 0 | 0 / 0 |
| match.goals | 3 / 1 | 4 / 0 | 4 / 1 |
| match.offsides | 0 / 0 | 0 / 0 | 2 / 0 |
| match.passes_completed_pct | 77.33 / 77.56 | 74.29 / 78.53 | 74.25 / 72.88 |
| match.possession_pct | 57.45 / 42.55 | 60.49 / 39.51 | 67.06 / 32.94 |
| match.shots | 25 / 6 | 38 / 1 | 27 / 3 |
| match.shots_on_target | 18 / 4 | 29 / 0 | 19 / 1 |
| move.accel_from_pos_mean_mps2 | 10.29 / 10.36 | 10.10 / 10.52 | 10.19 / 10.28 |
| move.accel_gt10_pct | 48.28 / 50.67 | 47.39 / 51.36 | 48.52 / 51.05 |
| move.accel_mean_mps2 | 10.28 / 10.33 | 10.10 / 10.49 | 10.17 / 10.25 |
| move.class_time_pct.0 | 7.74 / 5.46 | 7.78 / 6.04 | 7.92 / 5.06 |
| move.class_time_pct.1 | 3.32 / 3.52 | 2.96 / 3.09 | 2.93 / 4.04 |
| move.class_time_pct.2 | 69.48 / 75.74 | 69.15 / 77.63 | 67.55 / 77.75 |
| move.class_time_pct.3 | 19.46 / 15.28 | 20.11 / 13.24 | 21.60 / 13.15 |
| move.dspeed_max_mps_per_tick | 4.05 / 6.36 | 3.91 / 5.76 | 4.60 / 6.24 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.18 / 3.17 | 3.24 / 3.16 | 3.23 / 3.15 |
| move.heading_change_pct.0_10 | 99.63 / 99.71 | 99.67 / 99.67 | 99.67 / 99.69 |
| move.heading_change_pct.10_45 | 0.36 / 0.28 | 0.31 / 0.32 | 0.31 / 0.30 |
| move.heading_change_pct.45_90 | 0.01 / 0.01 | 0.01 / 0.02 | 0.01 / 0.01 |
| move.heading_change_pct.gt90 | 0 / 0 | 0 / 0.00 | 0 / 0.00 |
| move.heading_sign_flips_per_player_min | 15.70 / 10.74 | 16.48 / 11.05 | 15.83 / 10.14 |
| move.lateral_accel_mean_mps2 | 7.48 / 7.71 | 7.57 / 7.62 | 7.59 / 7.80 |
| move.reversals_per_player_min | 0 / 0 | 0 / 0.01 | 0 / 0.01 |
| move.side_flips_by_class.0_per_player_min | 294.1 / 102.8 | 310.8 / 99.11 | 280.9 / 96.38 |
| move.side_flips_by_class.0_share_pct | 56.74 / 23.47 | 57.68 / 23.33 | 55.04 / 20.54 |
| move.side_flips_by_class.1_per_player_min | 114.3 / 42.64 | 125.6 / 58.00 | 128.7 / 39.38 |
| move.side_flips_by_class.1_share_pct | 9.45 / 6.28 | 8.88 / 6.98 | 9.32 / 6.70 |
| move.side_flips_by_class.2_per_player_min | 14.68 / 17.48 | 14.72 / 19.07 | 15.75 / 17.91 |
| move.side_flips_by_class.2_share_pct | 25.41 / 55.34 | 24.30 / 57.67 | 26.34 / 58.66 |
| move.side_flips_by_class.3_per_player_min | 17.30 / 23.34 | 19.05 / 23.30 | 17.39 / 25.46 |
| move.side_flips_by_class.3_share_pct | 8.39 / 14.91 | 9.14 / 12.02 | 9.30 / 14.10 |
| move.side_flips_cause.desired_per_player_min | 27.71 / 6.41 | 28.56 / 7.22 | 26.92 / 6.03 |
| move.side_flips_cause.filter_per_player_min | 10.25 / 14.93 | 10.92 / 15.59 | 10.90 / 15.16 |
| move.side_flips_cause.limiter_per_player_min | 1.34 / 1.46 | 1.73 / 1.57 | 1.67 / 1.27 |
| move.side_flips_cause.sampler_per_player_min | 0.84 / 1.13 | 0.69 / 1.29 | 0.91 / 1.27 |
| move.side_flips_per_player_min | 40.14 / 23.92 | 41.90 / 25.67 | 40.40 / 23.74 |
| move.side_flips_schmitt_per_player_min | 32.02 / 35.01 | 32.93 / 36.22 | 32.75 / 35.15 |
| move.side_flips_speed_ge3_per_player_min | 47.67 / 26.66 | 50.73 / 28.41 | 48.31 / 25.64 |
| move.side_flips_speed_lt3_per_player_min | 11.99 / 12.64 | 11.05 / 14.25 | 11.15 / 15.52 |
| move.speed_oscillation_pct | 3.15 / 3.27 | 3.16 / 3.43 | 3.23 / 3.38 |
| move.turn_rate_mean_deg_per_s | 84.51 / 88.37 | 85.67 / 87.89 | 85.94 / 89.19 |
| shape.attacking.anchor_dist_m.defender | 20.31 / 20.29 | 22.97 / 16.62 | 20.91 / 18.62 |
| shape.attacking.anchor_dist_m.forward | 24.33 / 22.99 | 21.62 / 24.16 | 18.29 / 31.31 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.32 / 2.25 | 2.27 / 2.25 | 2.37 / 2.44 |
| shape.attacking.anchor_dist_m.midfielder | 16.57 / 19.23 | 20.56 / 19.10 | 20.04 / 17.84 |
| shape.attacking.anchor_dist_shape_m.defender | 16.70 / 17.56 | 14.37 / 16.71 | 16.01 / 17.93 |
| shape.attacking.anchor_dist_shape_m.forward | 19.82 / 17.01 | 18.29 / 15.16 | 15.30 / 23.77 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.04 / 12.58 | 12.94 / 10.94 | 15.08 / 10.83 |
| shape.attacking.bbox_area_m2 | 2067.3 / 1941.8 | 2132.5 / 1976.5 | 2175.1 / 1514.8 |
| shape.attacking.bbox_depth_m | 44.80 / 42.18 | 47.90 / 43.00 | 46.31 / 36.01 |
| shape.attacking.bbox_width_m | 45.36 / 44.88 | 44.18 / 44.04 | 46.20 / 40.96 |
| shape.attacking.length_m | 44.80 / 42.18 | 47.90 / 43.00 | 46.31 / 36.01 |
| shape.attacking.nearest_mate_mean_m | 12.41 / 11.84 | 12.29 / 11.95 | 12.70 / 10.48 |
| shape.attacking.nearest_mate_p10_m | 6.14 / 5.02 | 6.09 / 4.91 | 6.26 / 4.74 |
| shape.attacking.pct_of_open_play | 57.24 / 42.76 | 55.24 / 44.76 | 63.39 / 36.61 |
| shape.attacking.stretch_m | 20.16 / 19.35 | 20.64 / 19.38 | 20.83 / 16.86 |
| shape.attacking.width_m | 45.36 / 44.88 | 44.18 / 44.04 | 46.20 / 40.96 |
| shape.defending.anchor_dist_m.defender | 19.13 / 21.89 | 20.41 / 17.89 | 23.22 / 19.24 |
| shape.defending.anchor_dist_m.forward | 23.30 / 24.09 | 20.95 / 29.08 | 21.52 / 28.39 |
| shape.defending.anchor_dist_m.goalkeeper | 2.53 / 2.55 | 2.43 / 2.66 | 2.42 / 2.60 |
| shape.defending.anchor_dist_m.midfielder | 17.04 / 18.68 | 17.37 / 20.35 | 20.52 / 17.31 |
| shape.defending.anchor_dist_shape_m.defender | 15.67 / 18.81 | 13.99 / 18.38 | 17.96 / 18.14 |
| shape.defending.anchor_dist_shape_m.forward | 18.73 / 19.81 | 17.67 / 19.09 | 16.71 / 23.59 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.87 / 12.61 | 10.57 / 11.92 | 14.65 / 11.57 |
| shape.defending.bbox_area_m2 | 1695.9 / 1494.1 | 1916.3 / 1442.5 | 1802.7 / 1341.3 |
| shape.defending.bbox_depth_m | 42.42 / 37.04 | 47.28 / 36.38 | 42.29 / 35.49 |
| shape.defending.bbox_width_m | 38.90 / 38.77 | 39.46 / 37.80 | 41.45 / 36.73 |
| shape.defending.length_m | 42.42 / 37.04 | 47.28 / 36.38 | 42.29 / 35.49 |
| shape.defending.line_x_std_m | 6.47 / 5.47 | 7.10 / 4.78 | 8.51 / 4.86 |
| shape.defending.line_x_variance_m2 | 69.79 / 48.92 | 87.60 / 41.14 | 102.6 / 40.27 |
| shape.defending.nearest_mate_mean_m | 10.92 / 10.39 | 11.83 / 9.94 | 11.45 / 9.79 |
| shape.defending.nearest_mate_p10_m | 5.34 / 4.60 | 6.25 / 4.05 | 5.96 / 4.56 |
| shape.defending.pct_of_open_play | 42.76 / 57.24 | 44.76 / 55.24 | 36.61 / 63.39 |
| shape.defending.pct_outfield_behind_ball | 75.79 / 68.53 | 84.99 / 56.15 | 75.40 / 70.45 |
| shape.defending.stretch_m | 18.32 / 16.30 | 19.46 / 16.31 | 18.93 / 15.46 |
| shape.defending.swarm2_pct | 1.60 / 0.90 | 0 / 0 | 0.45 / 0 |
| shape.defending.swarm3_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| shape.defending.width_m | 38.90 / 38.77 | 39.46 / 37.80 | 41.45 / 36.73 |
| support.carrier_pct_of_open_play | 16.93 / 12.75 | 20.04 / 10.90 | 22.84 / 11.20 |
| support.cluster_pct | 6.65 / 15.14 | 2.13 / 6.93 | 6.68 / 5.68 |
| support.depth_m | 42.69 / 40.70 | 46.42 / 41.54 | 43.07 / 35.52 |
| support.forward_options_mean | 0.69 / 0.56 | 0.46 / 0.87 | 0.61 / 0.52 |
| support.nearest_option_dist_m | 12.92 / 12.40 | 13.81 / 11.48 | 13.79 / 10.93 |
| support.open_options_mean | 2.79 / 2.34 | 2.54 / 3.00 | 2.65 / 2.23 |
| support.open_options_p10 | 0 / 0 | 0 / 0 | 0 / 0 |
| support.pass_target_open_pct | 78.64 / 52.63 | 67.37 / 60 | 67.86 / 43.66 |
| support.passes_completed_tracked | 103 / 95 | 95 / 90 | 112 / 71 |
| support.release_pass_completed_pct | NaN / 0 | NaN / NaN | 100 / NaN |
| support.releases_per_10min | 0 / 1 | 0 / 0 | 1 / 0 |
| support.run_abandon_per_10min | 0 / 1 | 0 / 0 | 0 / 0 |
| support.runs_in_behind_per_10min | 4 / 3 | 5 / 0 | 2 / 0 |
| support.ticks_with_le1_option_pct | 32.80 / 45.57 | 34.23 / 35.98 | 33.61 / 54.35 |
| support.width_m | 43.42 / 45.32 | 43.01 / 43.84 | 43.91 / 41.19 |
| trans.count_per_10min | 26 / 36 | 22 / 38 | 32 / 40 |
| trans.counterpress_pct | 61.54 / 58.33 | 81.82 / 39.47 | 81.25 / 65 |
| trans.forward_recovery_speed_mps_0_5s | 7.26 / 6.99 | 7.27 / 7.12 | 7.41 / 6.68 |
| trans.forward_sprint_share_0_5s | 71.32 / 67.72 | 72.34 / 70.15 | 75.17 / 62.62 |
| trans.forward_sprint_share_0_5s_7mps | 59.42 / 57.15 | 62.36 / 58.65 | 63.14 / 50.12 |
| trans.forwards_staying_high_mean | 1.50 / 1.44 | 1 / 1.93 | 2 / 1.30 |
| trans.in_shape_at_turnover_pct | 72 / 39.29 | 76.47 / 43.48 | 73.91 / 59.38 |
| trans.mid_recovery_speed_mps_0_5s | 6.86 / 6.26 | 6.79 / 6.57 | 6.57 / 6.44 |
| trans.mid_sprint_share_0_5s | 67.32 / 58.01 | 66.91 / 63.16 | 61.53 / 59.33 |
| trans.mid_sprint_share_0_5s_7mps | 54.97 / 44.72 | 54.13 / 48.97 | 50.32 / 45.93 |
| trans.outfield_stamina_end_permille | 890.7 / 863.9 | 885.3 / 857.5 | 898.8 / 867.5 |
| trans.pct_outfield_behind_ball_at_3s | 66.92 / 67.37 | 75 / 62.50 | 69.17 / 62.14 |
| trans.pct_outfield_behind_ball_at_6s | 75 / 62.22 | 90 / 61.43 | 76.67 / 75.00 |
| trans.time_to_shape_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_excluded_pct | 3.85 / 22.22 | 22.73 / 39.47 | 28.12 / 20 |
| trans.time_to_shape_s | 0.81 / 1.70 | 0.60 / 1.55 | 0.48 / 1.23 |
| trans.time_to_shape_static_capped_pct | 0 / 0 | 0 / 0 | 0 / 0 |
| trans.time_to_shape_static_excluded_pct | 15.38 / 44.44 | 18.18 / 52.63 | 25 / 42.50 |
| trans.time_to_shape_static_s | 0.35 / 1.16 | 0.85 / 1.59 | 0.58 / 0.26 |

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
- **gk.catches / gk.parries / gk.tips_over**: MatchEventType::Save events for this side classified by detail text: 'catches' -> catch, 'tips' -> tip over, anything else -> parry.
- **gk.claims_non_save**: gk.gathers - gk.catches (possession gains that were not a shot catch: crosses, loose balls, back passes; approximate).
- **gk.dive.down_mean_ticks / down_max_ticks**: Diving ticks with z <= 40 mm (on the turf; before round 5 this was the sim's dive-exit gate, since round 5 the dive runs its kind's table length and lands at its ground-contact edge), per dive; mean and match maximum.
- **gk.dive.duration_mean_ticks / duration_max_ticks**: Dive duration = ticks from the first Diving tick to the first following tick that is not Diving (Cooldown, Normal after the kickoff reset, ...): the time the keeper is committed to the dive. Mean over the side's dives and match maximum. Dives still Diving at full time are closed at the final tick.
- **gk.dive.frozen_ticks / frozen_ticks_per_10min**: Ticks on which a diving player (between his dive start and his return to Normal) is in Diving, GettingUp or Cooldown while the phase is MatchPhase::GoalScored AND his action state is identical to the previous sampled GoalScored tick (the counter did not advance). Before round 5 tick() returned early in that phase so every such tick counted; since round 5 the lifecycle keeps counting down, so this is the frozen-keeper time proper. Per match, and per 10 open-play minutes.
- **gk.dive.gt90_count**: Dives whose duration (as in duration_mean_ticks) exceeds 90 ticks, per match. Before round 5 that was the GoalScored celebration length, so it flagged dives frozen by the celebration; since round 5 a full-extension dive is 96 ticks by design (DIVE_TOTAL_TICKS[3]), so this now counts those and the frozen signals are frozen_ticks and reset_by_kickoff_pct.
- **gk.dive.in_goal_scored_pct**: % of dives with at least one Diving tick sampled while the phase is GoalScored (the dive runs into the goal celebration).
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
- **gk.pct_outside_6yd**: % of open-play ticks where the GK (slot 0) is outside the goal area: depth from own goal line > 5.5 m OR |y| > goal_width/2 + 5.5 m. Same FIFA goal-area geometry for 5v5 and 11v11 (MatchFormat has no goal-area field).
- **gk.pct_outside_box**: % of open-play ticks where the GK is outside the penalty area: depth > penalty_box_depth OR |y| > penalty_box_width/2 (from MatchFormat).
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


