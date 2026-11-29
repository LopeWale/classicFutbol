# Match analytics: FIFA calibration of the keeper and the controlled player (PR #28, second pass)

Before = the first PR #28 pass (`docs/match-analytics-round5-fix.json`: 20-tick scramble, blanket human exemption); after = commit `aa1226f`, which replaces both with the behaviour in `reports/FIFA keeper recovery contact and flow.md`. Same procedure as every round (`psfc-replay analyze --preset baseline --seeds 3 --seed-base 1 --minutes 10 --per-seed`), cells `before → after`, teams mean over 3 seeds. Machine-readable after run: `docs/match-analytics-fifa-calibration.json`.

## What changed

- **Keeper** (`docs/goalkeeper-dive-lifecycle.md`, "Live-ball branch"; report recommendations 1-6): a shot at or below 9 m/s is always caught and up to the torso limit (6.0 + 0.2 x goalkeeping m/s) it is a deterministic roll, halved at full extension and reduced with an attacker within 1.2 m; FIFA 10-14 keepers "would catch most balls they touched". A grounded keeper without the ball gathers a ball within arm reach (12-24 ticks), chains one reflex re-dive at a follow-up shot, or scrambles up in 22 ticks facing the ball; the dead-ball budget applies only when he holds the ball or the ball is dead or far. Parries and body blocks are steered toward a touchline and never into the 6 m central channel.
- **Controlled player** (`docs/body-contact-and-jostling.md`, "Human-controlled player"; recommendations 13-16): contact may displace, slow and force a touch on him, as a FIFA 12-17 carrier, but his commanded heading is kept (forward at or above 90% of the stick, lateral at most 30%, never reversed, projected the way `human_adjust` projects avoidance); no jostle lock, radius tightening or friction on any pair with him; a contact stumble keeps his stick live at 0.6-0.8 speed for 18-60 ticks; falls only from tackles and fouls. The shielding mass bonus goes only to the body doing the shielding, on both sides.

## Keeper

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| gk.catch_share_pct | n/a → 56.78 | n/a → 55.85 | n/a → 71.19 | n/a → 65.38 | n/a → 67.83 |
| gk.catches | 3 → 11.67 | 3.50 → 11.50 | 0.83 → 4.67 | 2.17 → 12.67 | 2.17 → 7.33 |
| gk.parries | 16.17 → 8.83 | 19.67 → 9 | 8.50 → 2.17 | 15.67 → 7.50 | 8.50 → 2.17 |
| gk.saves | 19.17 → 20.50 | 23.17 → 20.50 | 9.33 → 6.83 | 17.83 → 20.17 | 10.67 → 9.50 |
| gk.rebound_goals_conceded | 0 → 0.17 | 0.50 → 0 | 0 → 0 | 0.33 → 0.50 | 0.33 → 0 |
| gk.goals_conceded | 2 → 1.83 | 2.83 → 1.33 | 0.50 → 0.50 | 3.50 → 3.17 | 2.17 → 1.33 |
| gk.parry_central_rest_pct | n/a → 3.33 | n/a → 3.18 | n/a → 0 | n/a → 0 | n/a → 0 |
| gk.dive.live_ball_down_ticks_per_10min | 389.83 → 284.61 | 447.50 → 278.16 | 154.33 → 88.47 | 343.17 → 265.32 | 175.81 → 82.44 |
| gk.dive.to_normal_mean_ticks | 56.25 → 61.17 | 51.15 → 61.21 | 73.66 → 92.19 | 55.07 → 68.70 | 69.34 → 78.45 |
| gk.dive.count | 19 → 18.33 | 20.67 → 18 | 7.17 → 6.67 | 17.83 → 19.33 | 10.50 → 8.50 |
| gk.dive.frozen_ticks | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |

Catch share lands in the report's 55-70% band in four presets and at 71% in 11v11 normal. Time down with a live ball falls by a quarter to a half; what remains is almost entirely the airborne part of the dive, which is never cut. `to_normal_mean_ticks` rises because a caught ball now gets the full dead-ball get-up instead of the scramble.

## Controlled player in contact (autopilot presets are the human-controlled sides)

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| human.contact.ticks_per_10min | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 1311.92 | n/a → 787.04 |
| human.contact.heading_dev_mean_deg | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 2.97 | n/a → 3.79 |
| human.contact.heading_dev_p95_deg | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 18.43 | n/a → 18.43 |
| human.contact.forward_kept_mean | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 0.98 | n/a → 0.97 |
| human.contact.reversal_ticks | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 0 | n/a → 0 |
| human.stumbles_per_10min | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 0 | n/a → 0 |
| human.contact_stumbles_per_10min | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 0 | n/a → 0 |
| human.stumble_mean_ticks | n/a → n/a | n/a → n/a | n/a → n/a | n/a → 0 | n/a → 0 |

Driven-input measurement (`tests/round5_regressions.rs::human_contact_measure`, seeds 11-13, 10 minutes each): heading change from contact mean 5.9-7.8 degrees, p95 18.4 degrees (the lateral bound), 0 reversals, 0 stumbles.

## Contact

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| collisions.depth.max_cm | 3.58 → 1.51 | 2.12 → 1.78 | 3.22 → 1.76 | 8.01 → 11.41 | 1.93 → 7.80 |
| collisions.depth.ticks_gt5cm_per_10min | 0.33 → 0 | 0 → 0 | 0.33 → 0 | 0.33 → 2.00 | 0 → 0.33 |
| collisions.depth.ticks_gt10cm_per_10min | 0 → 0 | 0 → 0 | 0 → 0 | 0.33 → 1 | 0 → 0.33 |
| collisions.depth.jostle_pair_ticks_per_10min | 667.33 → 733.88 | 930 → 1050.32 | 1236.33 → 913.08 | 294.33 → 277.99 | 614.24 → 599.35 |
| collision.correction_vel_p99_mps | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 | 0.00 → 0.00 |

The human carrier is no longer pinned, so the push-out is shared again; in the two autopilot presets that shows as one or two ticks per 10 minutes deeper than 5 cm with a worst single tick of 8-11 cm. The hard 0.50 m torso core still holds (no `collision.correction_vel` events), so this is shell overlap at the legs, not interpenetrating torsos, but it is the one number in this pass that moved the wrong way and is tracked as a follow-up.

## Play

| metric | 5v5 hard vs hard | 5v5 normal vs normal | 11v11 normal vs normal | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|---:|---:|---:|
| match.goals | 2 → 1.83 | 2.83 → 1.33 | 0.50 → 0.50 | 3.50 → 3.17 | 2.17 → 1.33 |
| match.shots | 26.33 → 25.50 | 27.83 → 27.17 | 12.67 → 11.33 | 23.50 → 25.17 | 17.33 → 14.17 |
| match.shots_on_target | 21 → 21.33 | 25.50 → 21.50 | 10.33 → 7.33 | 18 → 19.33 | 11.50 → 10 |
| match.passes_completed_pct | 86.44 → 90.06 | 86.35 → 89.04 | 79.02 → 83.55 | 78.43 → 78.48 | 75.42 → 77.99 |
| move.side_flips_per_player_min | 35.71 → 36.08 | 35.24 → 34.28 | 21.48 → 21.69 | 58.62 → 56.45 | 32.96 → 31.88 |
| coord.dual_chaser_ticks_per_min | 353.52 → 333.15 | 390.20 → 356.65 | 351.63 → 313.68 | 384.58 → 352.32 | 360.14 → 333.34 |

Goals move inside 3-seed noise except 5v5 normal, where the catch-dominant keeper takes a goal per team off the match. Shots and shots on target are flat to slightly down; the on-target share (about 80%) and the keeper's save rate are the next round's work (report recommendations 21-24).
