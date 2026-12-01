# Loose-ball orbit: a chaser that never takes the ball

## What was seen

In two of 120 same-level CPU-v-CPU matches (seeds 1-12, all five levels, both formats, 10 minutes,
on the ladder-fix build), the ball lay loose for minutes while two players ran round it:

| match | loose from | loose for | who circled the ball |
|---|---|---|---|
| 5v5 Legendary v Legendary, seed 2 | tick 16,892 | 337 s, to the final whistle | both sides' elected chasers: at the end home #4 at 1.30 m and 6.1 m/s, away #3 at 1.26 m and 5.9 m/s |
| 11v11 Professional v Professional, seed 9 | tick 19,671 | 292 s, to the final whistle | one player, away #8, at 1.27-1.44 m and about 6 m/s; the home side's controlled player stood 8.1 m off |

Every other match of the sweep had no loose stretch longer than 6.6 s. The same signature, a match
with a fraction of the usual passes, shows in earlier runs: 5v5 Semi-Pro v Amateur seed 11 and the
5v5 auto-pilot Professional config seed 16 (`docs/shot-volume-fix.md`, "A defect found on the way").

The traces (`loosediag` with `TRACE=t0,t1,every`) show the pattern:
- **5v5 Legendary seed 2:** the ball is played across and rolls to a stop at (-20.2, -3.3) m. Both
  sides' elected chasers go for it; both are their side's controlled player, steered by the CPU's
  virtual stick and sprinting. From then on each stays 1.2-1.9 m from the ball at 5-7 m/s.
- **11v11 Professional seed 9:** a clearance rolls to a stop at (7.46, -0.34) m. From tick 20,020
  one player, away #8 (his side's elected chaser and controlled player), circles it alone at
  1.27-1.44 m and about 6 m/s, with nobody else within 3 m. The home side stays off it, presumably
  because its chaser election rates the away player clearly first to the ball.

In both, the chaser's velocity stays tangential and he never comes inside control reach
(0.5-0.7 m).

## Why

Above the free-turn speed (4.5 m/s, `avoidance::TURN_FREE_BELOW_MM_S`) a body's heading turns at
most `grip / v` per second (`ai::limit_turn_rate`, grip `17.6 + 0.128 x Agility` m/s^2). So at speed
`v` its turning circle has radius `v^2 / grip`: 1.35 m at 6 m/s for Agility 70. A target inside
that circle, on the side the body is turning to, cannot be reached at that speed.

The chase logic did not look at that. On a loose ball the controlled player's virtual stick
(`cpu_engage_move`) and an AI teammate's chase (`chase_intent`) both held sprint and full stick
toward the ball, wherever it lay relative to the runner's turn. That is pure seek. Reynolds
describes the failure: seek "will pass through the target, and then turn back for another try",
and arrival is the fix, slowing down near the target ("Steering Behaviors For Autonomous
Characters", GDC 1999). Usually a chaser that overshoots comes back on a wider loop and collects
the ball. Sometimes he settles instead into a steady orbit at about his turning radius: one
chaser alone in the 11v11 match, two in the 5v5 one. Nothing in the chase ever slowed him, so he
never broke out of it.

The avoidance stage is not involved. Both chasers are priority class 0. The controlled player's
movement comes from his stick, not from the avoidance sampler. Exempting the two contestants from
avoiding each other changed nothing: on 5v5 Legendary seeds 1-3 every match ended on the same tick
with the same loose stretches.

## The fix: arrival on a loose ball

`ai::loose_ball_inside_turn(me, target)` is true when the body moves faster than the free-turn
speed and the target lies inside its turning circle on the target's side. When the ball is loose,
the chaser is in the chase's near zone, and that holds, the chaser:
- drops sprint;
- puts 40% stick toward the ball (`ARRIVE_BRAKE_THROTTLE_PM`), a desired speed of about 2.9 m/s
  at pace 70.

The near zone is the one where the chase already targets the ball itself rather than an
intercept point: within 1.5 m of the ball (kept to 1.9 m once in) and the ball no higher than
0.9 m. The locomotion step brakes at the braking cap, so he is under 4.5 m/s within a few ticks,
turns freely onto the ball and takes it. Once the ball is outside the circle again he sprints as
before.

- **One rule for every chaser:** the controlled player's virtual stick (CPU side or auto-pilot)
  and the AI teammates' chase. A person's own stick is not touched.
- **Format-free and level-free:** the radius comes from the body's speed and Agility. No format
  branch, no `LevelProfile` value.

### Why only in the near zone

A first version braked whenever the chase target was inside the turning circle. On a pass in
flight that target is an intercept point further along the ball's path, so a sprinting chaser
braked and turned across the pitch while the ball was still 4-11 m away. Opponents running at the
same ball met him off the ball, and the referee called impeding with contact on him. Every foul
by player, 11v11 World Class v World Class, seeds 1-12 (`loosediag` with `FOULS=1`):

| build | impeding with contact | charge | tackle | push | all fouls |
|---|---:|---:|---:|---:|---:|
| before the fix | 14 | 16 | 7 | 3 | 40 |
| arrival on any chase target | 34 | 19 | 6 | 1 | 60 |
| arrival in the near zone (kept) | 14 | 11 | 12 | 3 | 40 |

In every version all the impeding fouls were by the controlled player chasing a loose ball. The
orbits only ever formed within 1.5 m of the ball, so the near zone is enough for them: the two
stuck matches see the ball taken within 4.4 s and 4.1 s.

## Before and after

### Loose-ball stretches, same-level matches, seeds 1-12 (`loosediag`, 120 matches)

| | matches with a loose stretch >= 10 s | longest loose stretch |
|---|---:|---:|
| before | 2 (337 s, 292 s) | 337 s |
| after | 0 | 5.9 s |

In every analytics run on the fix (807 matches: levels, ladder seeds 1-24, parity seeds 1-24 and
baseline), the longest loose stretch (`loose.longest_s`) is 6.2 s and none reaches 10 s.

### Same-level matches, seeds 1-12 pooled (levels preset, 12 matches a level)

Before: `match-analytics-ladder-fix-levels` and `-levels-seeds4-12`. After:
`match-analytics-loose-levels` and `-levels-seeds4-12`. Per team, per 10-minute match:

| format | level | shots | on target | goals | fouls | impeding | passes | side flips / player-min |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 10.8 → 11.5 | 34% → 36% | 1.04 → 1.38 | 0.33 → 0.37 | 0.08 → 0.00 | 163 → 168 | 26.6 → 26.2 |
| 5v5 | Semi-Pro | 11.5 → 12.0 | 52% → 46% | 2.62 → 2.50 | 0.42 → 0.58 | 0.04 → 0.17 | 176 → 181 | 29.0 → 29.3 |
| 5v5 | Professional | 11.8 → 13.6 | 56% → 54% | 3.08 → 3.29 | 0.29 → 0.37 | 0.00 → 0.04 | 199 → 198 | 31.7 → 31.3 |
| 5v5 | World Class | 9.0 → 7.6 | 52% → 54% | 1.67 → 1.75 | 1.17 → 0.83 | 0.21 → 0.04 | 214 → 214 | 36.2 → 35.8 |
| 5v5 | Legendary | 7.5 → 6.7 | 66% → 63% | 2.62 → 2.25 | 1.58 → 2.17 | 0.04 → 0.21 | 210 → 219 | 36.1 → 37.6 |
| 11v11 | Amateur | 5.7 → 6.6 | 31% → 28% | 0.67 → 0.71 | 0.92 → 0.75 | 0.33 → 0.37 | 135 → 140 | 12.9 → 13.5 |
| 11v11 | Semi-Pro | 5.1 → 5.5 | 40% → 47% | 1.17 → 1.62 | 1.46 → 1.33 | 0.54 → 0.54 | 136 → 146 | 13.9 → 14.5 |
| 11v11 | Professional | 5.0 → 6.3 | 39% → 54% | 1.25 → 1.88 | 1.42 → 1.21 | 0.62 → 0.42 | 157 → 156 | 15.2 → 15.0 |
| 11v11 | World Class | 3.5 → 4.3 | 46% → 60% | 0.75 → 1.17 | 1.67 → 1.67 | 0.58 → 0.58 | 173 → 167 | 16.8 → 16.4 |
| 11v11 | Legendary | 3.1 → 2.9 | 57% → 53% | 0.50 → 0.83 | 2.38 → 2.00 | 0.67 → 0.79 | 182 → 182 | 17.5 → 17.3 |

- **The stuck match is gone from 5v5 Legendary.** Its passes and side flips return to the level's
  usual values.
- **Shot and on-target values inside FIFA's bands:** 9 of 20, against 8.
- **Fouls inside the 0.3-2.0 band:** 9 of 10 levels, against 8; 11v11 Legendary is down to 2.00.
  5v5 Legendary rose to 2.17.
- **Movement:**
  - Overlap depth: the largest per-match maximum is 0.23 m before and 0.24 m after. 27 of the
    120 matches have one over 0.15 m, against 33.
  - Three-engager ticks are 0.22% of carrier ticks in 5v5 World Class (was 0.13%) and at most
    0.13% elsewhere.
  - Two-chaser share of loose ticks is unchanged (14-21%).

### Ladder (both orientations, 24 matches a cell)

Before: `match-analytics-ladder-fix-ladder-seeds1-12` and `-seeds13-24`. After:
`match-analytics-loose-ladder-seeds1-12` and `-seeds13-24`. W-D-L and goal difference per match for
the higher level:

| format | step | seeds 1-12 | held-out seeds 13-24 | seeds 1-24 pooled |
|---|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 15-3-6, +0.79 → 15-5-4, +0.92 | 16-7-1, +1.08 → 12-6-6, +0.42 | 31-10-7, +0.94 → 27-11-10, +0.67 |
| 11v11 | Professional v Semi-Pro | 8-9-7, +0.25 → 12-4-8, +0.71 | 13-5-6, +0.38 → 10-7-7, +0.25 | 21-14-13, +0.32 → 22-11-15, +0.48 |
| 11v11 | World Class v Professional | 16-5-3, +1.00 → 14-4-6, +0.71 | 15-6-3, +0.96 → 11-10-3, +0.54 | 31-11-6, +0.98 → 25-14-9, +0.62 |
| 11v11 | Legendary v World Class | 12-11-1, +0.75 → 14-9-1, +0.67 | 12-9-3, +0.58 → 11-10-3, +0.33 | 24-20-4, +0.66 → 25-19-4, +0.50 |
| 11v11 | Legendary v Amateur | 19-4-1, +1.92 → 18-5-1, +1.67 | 19-4-1, +1.83 → 21-3-0, +1.67 | 38-8-2, +1.88 → 39-8-1, +1.67 |
| 5v5 | Semi-Pro v Amateur | 18-2-4, +1.75 → 21-1-2, +1.58 | 15-5-4, +1.21 → 20-2-2, +2.42 | 33-7-8, +1.48 → 41-3-4, +2.00 |
| 5v5 | Professional v Semi-Pro | 19-4-1, +2.04 → 16-3-5, +1.08 | 17-5-2, +1.62 → 16-3-5, +1.46 | 36-9-3, +1.83 → 32-6-10, +1.27 |
| 5v5 | World Class v Professional | 17-4-3, +1.92 → 16-6-2, +1.54 | 17-2-5, +2.00 → 16-3-5, +1.38 | 34-6-8, +1.96 → 32-9-7, +1.46 |
| 5v5 | Legendary v World Class | 13-3-8, +1.12 → 13-4-7, +0.67 | 11-3-10, +0.17 → 16-2-6, +1.33 | 24-6-18, +0.65 → 29-6-13, +1.00 |
| 5v5 | Legendary v Amateur | 24-0-0, +5.33 → 24-0-0, +5.71 | 23-0-1, +5.25 → 22-1-1, +4.54 | 47-0-1, +5.29 → 46-1-1, +5.12 |

- **Every adjacent step stays ahead (wins above losses) on both seed sets.**
- **11v11 Professional v Semi-Pro**, the step short of the +0.5 target, is +0.71 on seeds 1-12.
- **5v5 Legendary v World Class**, thin on the held-out seeds, is now +1.33 on them.
- **The other 11v11 steps are thinner on seeds 13-24:** World Class v Professional +0.96 → +0.54,
  Legendary v World Class +0.58 → +0.33. Pooled over seeds 1-24 they move by 0.16-0.36 goals. With
  a standard error of about 0.22 goals for a 48-match mean, the difference between two such means
  has one of about 0.31, so these shifts are within about 1.2 standard errors. One possible cause is
  that the lower levels now collect loose balls their chasers used to overshoot.

### Parity (auto-piloted human path / CPU)

Pooled over seeds 1-24, both orientations. Before: `match-analytics-shots-parity` and its
`-seeds4-6`, `-seeds7-12` and `-seeds13-24` files. After: `match-analytics-loose-parity` and
`-seeds4-24`.

| format, level | shots | on target | goals | xG | tackles won |
|---|---|---|---|---|---|
| 11v11 Professional | 1.21 → 1.05 | 1.21 → 1.06 | 1.15 → 1.03 | 1.15 → 1.06 | 1.09 → 0.94 |
| 11v11 World Class | 1.02 → 0.89 | 1.11 → 0.85 | 1.29 → 0.64 | 0.97 → 0.70 | 1.01 → 1.06 |
| 5v5 Professional | 1.07 → 1.06 | 1.09 → 0.93 | 1.13 → 0.75 | 1.00 → 0.93 | 0.99 → 1.01 |
| 5v5 World Class | 1.08 → 0.97 | 0.92 → 0.79 | 0.62 → 0.54 | 0.95 → 0.94 | 0.91 → 1.02 |

- **Professional, the parity reference:** every 11v11 ratio is now within 6% of parity.
- **11v11 World Class** dropped on these seeds (xG 0.70). Both sides run the same chase code
  through the same virtual stick, so I reran that pairing on 24 fresh seeds (25-48, 48 matches),
  before and after (`match-analytics-loose-parity-wc-seeds25-48-{before,after}-human-{home,away}`). xG went from 0.97 to 1.10 and shots from 0.96 to 1.12, so the 0.70 is seed
  noise.
- **Goals at World Class:** well under one a side, and the ratio is noisy in both builds (0.54
  before, 0.68 after on seeds 25-48).

### Baseline preset

`match-analytics-loose-baseline` against `match-analytics-shots-baseline`:
- **Loose ball:** the longest stretch is 5.6 s.
- **Overlap depth:** 4 of the 15 matches have a per-match maximum of 0.22 m, against 5 before.
  Three of them are now in the 5v5 auto-pilot World Class config, where before they were spread
  across the configs.


## Tests

- `tests/loose_ball.rs::loose_ball_is_taken_not_orbited` replays the two stuck matches. It fails
  if either holds a loose ball for 15 s or more; before the fix they held it for 337 s and 292 s.
- `ai.rs` `arrive_rule_turning_circle` checks the turning circle: 1.35 m at 6 m/s and Agility 70,
  a ball 1 m to the side is inside, one 3 m ahead is not, nothing is inside below 4.5 m/s.
- `psfc-replay analyze` reports `loose.longest_s` and `loose.stretches_over_10s` per match, so a
  chaser deadlock shows in every before/after table.
