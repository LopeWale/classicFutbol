# Match analytics, round-5 regression fix (keeper scramble, human contact exemption)

Before = the merged round-5 head on `main` (`1a3a214`, with only the two new analytics keys added); after = commit `0079fdb`. Same procedure as every round: `psfc-replay analyze --preset baseline --seeds 3 --seed-base 1 --minutes 10 --per-seed`, cells are `before → after`, teams mean over 3 seeds. Machine-readable: `docs/match-analytics-round5-fix.json` (after) and the before run is reproducible from `1a3a214` with this analytics build.

## What the fix changes

- A grounded keeper who does not have the ball, with the ball in open play within 4 m, cuts the slide to 2 ticks and gets up in 20 ticks (`scramble_for_live_ball`, `docs/goalkeeper-dive-lifecycle.md`). The dead-ball get-up budget (54-90 ticks) still applies when he holds the ball or the ball is dead or far.
- The renderer only plays the gather-to-chest arm pose when the sim says the keeper owns the ball; otherwise the top arm reaches toward the ball, so a loose rebound never reads as a catch.
- The human-controlled player never opens a jostle lock, is pinned while carrying (no displacement, as before round 5), and never takes a contact stumble (`Body::human`, `docs/body-contact-and-jostling.md`). The baseline presets are CPU vs CPU except the two autopilot ones, so most rows below are unchanged by this part on purpose.

## Keeper

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| gk.rebound_goals_conceded | 0.83 → 0 | 0.33 → 0.50 | 0 → 0 | 0.50 → 0.33 | 0.50 → 0.33 |
| gk.goals_conceded | 2.83 → 2 | 3.17 → 2.83 | 0 → 0.50 | 4.83 → 3.50 | 2.17 → 2.17 |
| gk.dive.live_ball_down_ticks_per_10min | 407.30 → 389.83 | 519.55 → 447.50 | 94.67 → 154.33 | 329.50 → 343.17 | 210.67 → 175.81 |
| gk.dive.to_normal_mean_ticks | 74.19 → 56.25 | 73.10 → 51.15 | 93.78 → 73.66 | 75.91 → 55.07 | 91.42 → 69.34 |
| gk.dive.duration_mean_ticks | 37.19 → 29.04 | 36.10 → 25.65 | 48.16 → 41.82 | 38.21 → 26.96 | 46.03 → 36.32 |
| gk.dive.count | 17.83 → 19 | 21.67 → 20.67 | 5.17 → 7.17 | 16.67 → 17.83 | 11 → 10.50 |
| gk.saves | 19 → 19.17 | 23 → 23.17 | 6.33 → 9.33 | 14.67 → 17.83 | 10.50 → 10.67 |
| gk.parries | 16.67 → 16.17 | 20.83 → 19.67 | 5.17 → 8.50 | 12.33 → 15.67 | 8.50 → 8.50 |
| gk.catches | 2.33 → 3 | 2.17 → 3.50 | 1.17 → 0.83 | 2.33 → 2.17 | 2 → 2.17 |
| gk.dive.frozen_ticks | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |

`gk.rebound_goals_conceded` counts goals within 2 s of the keeper's own parry; `gk.dive.live_ball_down_ticks` counts grounded ticks with a live ball within 4 m. The dive itself (launch to ground contact, 24-66 ticks) cannot be cut while the body is in the air, so the live-ball down time only falls by the slide and get-up share.

## Contact

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| collisions.depth.max_cm | 1.79 → 3.58 | 1.52 → 2.12 | 1.80 → 3.22 | 1.79 → 8.01 | 1.79 → 1.93 |
| collisions.depth.ticks_gt5cm_per_10min | 0 → 0.33 | 0 → 0 | 0 → 0.33 | 0 → 0.33 | 0 → 0 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 782.33 → 667.33 | 813.21 → 930 | 1189 → 1236.33 | 1896.33 → 294.33 | 1878.33 → 614.24 |
| collision.correction_vel_p99_mps | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 |

## Play

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| match.goals | 2.83 → 2 | 3.17 → 2.83 | 0 → 0.50 | 4.83 → 3.50 | 2.17 → 2.17 |
| match.shots | 26 → 26.33 | 31 → 27.83 | 9.50 → 12.67 | 22.17 → 23.50 | 16.67 → 17.33 |
| match.shots_on_target | 21.17 → 21 | 26.17 → 25.50 | 6.17 → 10.33 | 16.67 → 18 | 11.83 → 11.50 |
| match.passes_completed_pct | 86.45 → 86.44 | 87.28 → 86.35 | 79.51 → 79.02 | 77.92 → 78.43 | 75.81 → 75.42 |
| move.side_flips_per_player_min | 37.23 → 35.71 | 35.41 → 35.24 | 22.06 → 21.48 | 57.18 → 58.62 | 32.63 → 32.96 |
| coord.dual_chaser_ticks_per_min | 399.00 → 353.52 | 375.63 → 390.20 | 343.97 → 351.63 | 375.32 → 384.58 | 368.48 → 360.14 |
