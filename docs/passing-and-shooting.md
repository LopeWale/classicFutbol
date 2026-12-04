# Passing and shooting: receivers who take the ball, and a CPU that shoots

## What was reported

After the loose-ball fix (PR #33), watching CPU v CPU at every level: "the legendary is not even
good; in all modes, passes are still bad, now they don't shoot, they try and walk the ball into
the goal."

Three complaints, each measured on main before any change:

- **Passes are bad.** Every open-play pass was logged (`passdiag`, below): how it was played, how
  it ended, and how fast the receiver and the ball were moving when they met.
- **They don't shoot.** Shots per team (`psfc-replay analyze --preset levels`, seeds 1-12): 11v11
  World Class 4.2 and Legendary 2.9, 5v5 World Class 7.6 and Legendary 6.7. Those were the
  lowest two in each format; the top levels shot least.
- **They walk the ball in.** Per possession (`shotdiag` with `POSS_OUT`): the closest the carrier
  came to goal with the ball, and whether the possession had a shot. On main, 26-53% of the
  possessions that got the ball inside 9 m of goal ended without a shot.

## Passing: what went wrong

**Receivers sprinted onto the ball.** All three paths that move an intended receiver
(`compute_outfield_ai_intent` step 1 for an AI teammate, `cpu_engage_move` for the CPU's controlled
player, the run path in `outfield_shape_intent`) sent him at full sprint to the ball's earliest
reachable point. He arrived at a median 6.4-7.8 m/s, and ball and receiver met at a median
15-17 m/s relative (a tenth of touches above 20-26 m/s). The first touch (`soft_trap_limit` in
`sim.rs`, about 11 m/s plus Dribbling, facing and team pass bonus) failed above that, and the ball
popped 2.5-5.6 m off him. On main that ended 32-38% of Amateur's passes and 20-24% of 11v11 World
Class and Legendary's (table below). Now the median meeting speed is 9-11 m/s.

FIFA's answer is the receiver, not the pass: FIFA 10's "Improved Trapping Intelligence: Players
now have a better awareness of where the easiest, most natural trapping position is"
(`research_notes/Football laws and FIFA engine design/fifa_controls_and_difficulty.md`). A real
receiver who is not contested steps onto the line of the ball and takes it nearly standing; he only
attacks the ball when an opponent can get there.

**Driven passes by default.** World Class and Legendary played every pass of 11 m or more driven
(about 18 m/s on average over the flight), the hardest ball to control, whether or not the pass
needed the pace.

**Lofted switches into pressure.** When no ground pass was safe the CPU looked for a lofted switch
to the far side. Nothing checked that the receiver would still be free when the ball came down, so
in 11v11 these became a large share of the passes and few arrived. FIFA 14's Legendary slider sets
list "Less Linear attack - ex. lobbed through ball over the top" among their goals
(`research_notes/FIFA keeper recovery contact and flow/match_flow_and_shot_selection.md`).

## Passing: the changes

1. **The receive rule** (`ai::receive_point`, `ai::receive_move`). For our pass in flight to him,
   the receiver takes the point of the ball's path (below 2.25 m) closest to him that he reaches
   `RECEIVE_SETTLE_TICKS` (12 ticks, 0.2 s) before the ball. The pass is contested if an opponent
   reaches the ball's path before the ball, up to that point, or reaches the point itself within
   `RECEIVE_CONTEST_TICKS` (8) of it. Contested, or with no such point, he attacks the ball at its
   earliest reachable point as before. Uncontested, he moves to the point at a speed proportional
   to the distance inside 2.5 m, stands within 0.25 m, and sprints only from beyond 6 m. The same
   rule runs in all three receiver paths, so an AI teammate, the CPU's controlled player and the
   auto-pilot receive the same way. The run path no longer forces a sprint on an uncontested
   receiver.
2. **Driven only when the pass needs it.** The interception race runs at normal pace first. A pass
   is driven only if it is 18 m or longer (`DRIVEN_PASS_MIN_MM`), normal pace leaves it short of
   the safety margin, and driven pace clears it. (Superseded: the CPU now plays no driven ground
   pass at all, see "FIFA 10-12 passing" below.)
3. **A lofted switch only to a free receiver.** The receiver must reach the landing point within
   the ball's flight time (at 13 m/s, `LOB_FLIGHT_MM_S`), and every opponent's time to it must be
   more than the flight time plus `LOB_FREE_TICKS` (12).

## Shooting: what went wrong

The CPU's shot decision (`virtual_user_frame`) has a gate (`shot_min_quality_pm`, the least
chance quality worth a shot) and a sure chance (`shot_sure_quality_pm`, always taken). Between the
two, the chance was taken with a probability rising from `shot_take_at_gate_pm` (200-250) at the
gate to certain at the sure chance. A declined chance armed patience: for the next 16 decision
beats only a sure chance was taken.

- **The sure chance was a near-certain one.** At Professional, World Class and Legendary it was
  280-320 permille: an open chance from inside about 8.5 m. An open chance from 12-13 m (about
  200) was taken about two times in three at World Class, and once one was declined, nothing short
  of point-blank range was taken for the next 16 decision beats. The carrier carried the ball on
  toward goal until he was tackled.
- **Legendary had the strictest gate** (100, against 90 at World Class): it waited longest.
- **Blockers stopped the shot.** A level that reads blockers (Semi-Pro up) never shot into a
  screened corridor. It carried the ball on to find a clear one, which in a crowded 11v11 box meant
  walking it in or losing it. A real player shoots through a crowd and accepts that some shots are
  blocked.
- **Pressure kept chances below the gate.** At the top levels defenders close to 1-3 m, and
  pressure cuts a chance's quality (x 0.55 inside 1 m, x 0.75 inside 2 m, x 0.9 inside 3 m). In
  11v11 Legendary the carrier spent 83% of his time in range below the gate, with nothing to do but
  carry on.
- **No long shots.** Below the gate nothing was ever shot.

This is the known FIFA failure: in FIFA 14 "the CPU flat out refuses to shoot unless the
conditions are all met and the shot is perfection", and in FIFA 10 "the cpu doesn't take long
shots" (`docs/07-fifa-keeper-recovery-contact-and-flow.md`). The community's FIFA 14 Legendary
slider sets aimed for "More shot decisions by CPU versus finding perfect pass/through ball", and
FIFA's Chance Creation: Shooting "Normal" is "a variety of long shots and short shots depending on
the situation". Real teams take 31-48% of their shots from outside the box
(`research_notes/FIFA keeper recovery contact and flow/match_flow_and_shot_selection.md`).

## Shooting: the changes

1. **A good chance, not a certain one, is always taken.** `shot_sure_quality_pm` is now 200 /
   190 / 180 at Professional / World Class / Legendary (an open chance from about 12-13 m), so the
   top level is the most decisive. Semi-Pro and Amateur keep 300.
2. **A flat take rate.** Between the gate and the good chance the chance is taken with
   `shot_take_at_gate_pm`, flat, not rising.
3. **Legendary: World Class's gate, cleaner finishing.** Legendary's gate is 90 (was 100) and its
   shot error 400 (was 600). With every level receiving passes cleanly, Legendary v World Class in
   11v11 had become 7-13-4 (+0.21 a match) on seeds 1-12. Of two candidates, the stricter gate
   (100) gave 11-5-8 (+0.25) and the lower shot error 11-8-5 (+0.62): a Legendary CPU is clinical
   ("when the CPU does shoot they are highly likely to score", FIFA 14). Letting Legendary pass
   less safely (`pass_safety_weight` 278 → 230) made it worse (7-11-6, +0.08) and was dropped.
4. **Use it or lose it.** Below the gate within 15 m because a defender is within 2.5 m, a chance of
   at least 60 (`PRESSED_SHOT_MIN_Q`) is kept in hand. So is a declined chance at least halfway to a
   good one. If no pass is played and an opponent is within 2.5 m, the carrier shoots it rather than
   dribble into the tackle.
5. **Through traffic.** With both corners screened, a level that reads blockers still shoots a good
   chance (the blockers already cut its quality, x 0.79 each).
6. **Long shots.** Below the gate from 16-22 m, at least 2.5 m from the nearest opponent and facing
   goal, a shooter tries his luck with a chance set by his Shooting: 2 permille per point above 55,
   at most 100, rolled once per half-second window so the level's decision cadence does not change
   it.
7. **A quick release under pressure.** A CPU or auto-pilot shot with an opponent within 2.5 m is
   struck with at most 4 charge units (about 0.16 s, `PRESSED_SHOT_CHARGE_UNITS` in `sim.rs`). The
   full 11-unit wind-up (0.45 s) was tackled before the ball left his foot. The ball leaves about
   1.4 m/s slower than at 7 units.

None of these branch on format: the pitch, the head count and the rule book differ, the player does
not (`tests/one_model.rs`).

## Before and after

### Passes

Every open-play pass in same-level CPU v CPU matches, seeds 1-3, 10 minutes (`passdiag`), main →
now. "Bounced off the receiver" is the intended receiver's side touching the ball without taking
control; "kept 2 s later" is the passing side still on the ball two seconds after the pass.

| format | level | passes (main → now) | completed | intercepted | bounced off the receiver | kept 2 s later | receiver speed at the touch, m/s | lofted share | lofted completed |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 1075 → 928 | 57% → 78% | 10% → 11% | 32% → 11% | 45% → 61% | 7.2 → 4.5 | 3% → 5% | 38% → 56% |
| 5v5 | Professional | 1244 → 1013 | 87% → 85% | 11% → 14% | 1% → 0% | 63% → 62% | 6.9 → 4.8 | 4% → 3% | 46% → 36% |
| 5v5 | World Class | 1378 → 1140 | 81% → 85% | 10% → 14% | 6% → 1% | 57% → 59% | 6.5 → 4.8 | 3% → 3% | 36% → 39% |
| 5v5 | Legendary | 1376 → 1157 | 81% → 85% | 10% → 14% | 7% → 0% | 56% → 58% | 6.6 → 4.8 | 3% → 2% | 21% → 42% |
| 11v11 | Amateur | 883 → 916 | 47% → 76% | 14% → 14% | 38% → 10% | 38% → 62% | 7.8 → 4.6 | 16% → 3% | 18% → 34% |
| 11v11 | Professional | 956 → 974 | 71% → 85% | 18% → 14% | 10% → 0% | 54% → 67% | 6.6 → 4.6 | 24% → 4% | 9% → 14% |
| 11v11 | World Class | 1035 → 1053 | 57% → 87% | 16% → 12% | 24% → 1% | 43% → 69% | 6.4 → 4.6 | 24% → 5% | 12% → 18% |
| 11v11 | Legendary | 1145 → 1098 | 60% → 87% | 18% → 11% | 20% → 1% | 47% → 70% | 6.7 → 4.5 | 23% → 5% | 9% → 11% |

Passes now complete at 75-87% at every level and format; on main 11v11 completed 47-71% and the
ball bounced off the receiver on up to 38% of passes. The receiver meets the ball at about 4.6 m/s,
against 6.4-7.8 m/s. Lofted switches fell from about a quarter of 11v11 passes to 3-5%. Amateur
still loses 10-11% off the first touch (its first touch is 7 m/s worse, `touch_adj_mm_s`), which is
what a low level is for. In 5v5 the share intercepted rose by 3-4 points at Professional and above
and completion fell 2 points at Professional; the cause is not yet traced.

### Walking the ball in

Per possession, seeds 1-6 (`shotdiag`, `min_dist`): possessions in which the carrier got the ball
inside 9 m of goal, how many of them had no shot, and how many of those ended with the ball lost to
the opponent.

| format | level | build | shots/team | goals/team | possessions inside 9 m | of them no shot | lost inside 9 m without a shot, per team |
|---|---|---|---:|---:|---:|---:|---:|
| 5v5 | amateur | main | 11.0 | 1.42 | 61 | 51% | 2.58 |
| 5v5 | amateur | now | 14.8 | 1.83 | 59 | 39% | 1.83 |
| 5v5 | professional | main | 13.9 | 3.75 | 92 | 47% | 3.50 |
| 5v5 | professional | now | 19.7 | 2.58 | 33 | 15% | 0.33 |
| 5v5 | world_class | main | 7.7 | 1.67 | 51 | 45% | 1.75 |
| 5v5 | world_class | now | 13.0 | 1.58 | 35 | 20% | 0.42 |
| 5v5 | legendary | main | 6.6 | 2.08 | 48 | 38% | 1.17 |
| 5v5 | legendary | now | 10.5 | 2.00 | 22 | 18% | 0.33 |
| 11v11 | amateur | main | 6.4 | 1.00 | 29 | 48% | 0.92 |
| 11v11 | amateur | now | 5.3 | 0.33 | 19 | 32% | 0.50 |
| 11v11 | professional | main | 6.2 | 1.75 | 49 | 29% | 1.17 |
| 11v11 | professional | now | 6.8 | 1.17 | 15 | 7% | 0.08 |
| 11v11 | world_class | main | 4.8 | 1.25 | 27 | 26% | 0.58 |
| 11v11 | world_class | now | 5.2 | 0.83 | 15 | 13% | 0.17 |
| 11v11 | legendary | main | 2.9 | 0.58 | 17 | 53% | 0.75 |
| 11v11 | legendary | now | 3.8 | 0.92 | 6 | 17% | 0.08 |

At Professional and above the possessions lost inside 9 m without a shot fell from 0.6-3.5 to
0.1-0.4 per team per match. The top levels also get inside 9 m less often: they shoot earlier.

### Same-level matches

`psfc-replay analyze --preset levels`, seeds 1-12, per team, main → now
(`docs/match-analytics-passing-shooting-levels-seeds1-12.{json,md}`; main is
`match-analytics-loose-levels` seeds 1-3 with `-levels-seeds4-12`).

| format | level | shots | on target | goals | pass completion | intercepted |
|---|---|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 11.5 → 14.0 | 36% → 35% | 1.38 → 1.58 | 87% → 86% | 10.6% → 11.5% |
| 5v5 | Semi-Pro | 12.0 → 12.4 | 45% → 48% | 2.50 → 2.12 | 87% → 86% | 11.1% → 11.8% |
| 5v5 | Professional | 13.6 → 19.9 | 53% → 49% | 3.29 → 2.79 | 87% → 85% | 11.0% → 12.7% |
| 5v5 | World Class | 7.6 → 13.6 | 54% → 63% | 1.75 → 1.88 | 87% → 86% | 9.4% → 11.6% |
| 5v5 | Legendary | 6.7 → 11.2 | 60% → 70% | 2.25 → 2.12 | 88% → 86% | 8.6% → 10.9% |
| 11v11 | Amateur | 6.6 → 5.8 | 27% → 42% | 0.71 → 0.50 | 79% → 84% | 18.1% → 14.3% |
| 11v11 | Semi-Pro | 5.5 → 5.8 | 45% → 52% | 1.62 → 1.25 | 77% → 83% | 19.2% → 14.6% |
| 11v11 | Professional | 6.2 → 6.8 | 55% → 53% | 1.88 → 1.08 | 76% → 86% | 20.9% → 13.2% |
| 11v11 | World Class | 4.2 → 4.5 | 57% → 58% | 1.17 → 0.50 | 77% → 88% | 18.6% → 10.5% |
| 11v11 | Legendary | 2.9 → 3.8 | 59% → 61% | 0.83 → 0.75 | 78% → 89% | 17.6% → 9.7% |

Shots rose most at the top levels (5v5 World Class 7.6 → 13.6 and Legendary 6.7 → 11.2; 11v11
Legendary 2.9 → 3.8). Pass completion in 11v11 rose from 76-79% to 83-89%, and interceptions fell
from 18-21% to 10-15%, best at Legendary.

### The ladder

`--preset ladder`, both orientations pooled (24 matches a step), the higher level's view.
Seeds 1-12 (`docs/match-analytics-passing-shooting-ladder-seeds1-12.{json,md}`):

| format | higher v lower | main: W-D-L, goal difference a match | now |
|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 15-5-4, +0.92 | 19-4-1, +1.29 |
| 11v11 | Professional v Semi-Pro | 12-4-8, +0.71 | 12-8-4, +0.50 |
| 11v11 | World Class v Professional | 14-4-6, +0.71 | 10-7-7, +0.12 |
| 11v11 | Legendary v World Class | 14-9-1, +0.67 | 11-8-5, +0.62 |
| 11v11 | Legendary v Amateur | 18-5-1, +1.67 | 22-1-1, +1.79 |
| 5v5 | Semi-Pro v Amateur | 21-1-2, +1.58 | 15-4-5, +1.04 |
| 5v5 | Professional v Semi-Pro | 16-3-5, +1.08 | 18-3-3, +1.38 |
| 5v5 | World Class v Professional | 16-6-2, +1.54 | 21-2-1, +1.88 |
| 5v5 | Legendary v World Class | 13-4-7, +0.67 | 13-6-5, +1.08 |
| 5v5 | Legendary v Amateur | 24-0-0, +5.71 | 21-1-2, +4.00 |

Held-out seeds 13-24 (`-ladder-seeds13-24`):

| format | higher v lower | main: W-D-L, goal difference a match | now |
|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 12-6-6, +0.42 | 21-1-2, +1.33 |
| 11v11 | Professional v Semi-Pro | 10-7-7, +0.25 | 12-4-8, +0.50 |
| 11v11 | World Class v Professional | 11-10-3, +0.54 | 10-8-6, +0.17 |
| 11v11 | Legendary v World Class | 11-10-3, +0.33 | 11-7-6, +0.33 |
| 11v11 | Legendary v Amateur | 21-3-0, +1.67 | 20-2-2, +1.54 |
| 5v5 | Semi-Pro v Amateur | 20-2-2, +2.42 | 11-9-4, +0.92 |
| 5v5 | Professional v Semi-Pro | 16-3-5, +1.46 | 13-5-6, +0.71 |
| 5v5 | World Class v Professional | 16-3-5, +1.38 | 19-2-3, +1.79 |
| 5v5 | Legendary v World Class | 16-2-6, +1.33 | 12-3-9, +0.21 |
| 5v5 | Legendary v Amateur | 22-1-1, +4.54 | 23-0-1, +4.12 |

Every step is ahead on both seed sets. Pooled over the 48 matches, Legendary leads World Class by
+0.48 a match in 11v11 (main +0.50) and +0.65 in 5v5 (main +1.00), and beats Amateur by 1.7 (11v11)
and 4.1 (5v5) goals a match.
11v11 Semi-Pro over Amateur is stronger than on main (+1.31 against +0.67).

Parity (`--preset parity`, auto-pilot side over CPU side at the same level, seeds 1-12,
`-parity-seeds1-12`): shots, xG and possession within 14% of 1 in 5v5 Professional, 5v5 World
Class and 11v11 World Class. 11v11 Professional read 1.45 for shots and 1.54 for xG on seeds 1-12;
on seeds 13-24 it is 1.09 and 0.99 (main 1.04 and 1.10), so seeds 1-12 are a draw of the seeds, not
a split between the two paths, which share every rule changed here
(`-parity-11v11-professional-seeds13-24-human-{home,away}.json`).

## FIFA 10-12 passing

A second pass over the same code, this time against what FIFA 10-12 actually did
(`research_notes/FIFA 10-12 passing shooting and difficulty/passing_receiving_first_touch.md`).
Three things in the sim were not in those games.

**What FIFA 10-12 do.**

- **No driven ground pass.** The ground pass, the through ball and the lob take their pace from the
  power bar and the passer's Short and Long Passing. The Driven Ground Pass input first appears in
  FIFA 16's control list; FIFA 11 added driven *lobs*, not driven ground passes.
- **The receiver takes it in his stride.** FIFA 10 rewrote trapping from "earliest" to "easiest":
  when no defender threatens the ball the receiver goes where it is easiest to control, and may
  "back off" along its line; when one does, he goes to the earliest point. FIFA 11 reviewers
  describe receivers who "take the ball into their stride", and EA's later tip is "Never Sprint
  'Into' The Ball ... Sprinting onto the ball is fine though" (FIFA 13).
- **No level-dependent trap error.** "There was no downside last year to controlling the ball. There
  were no errors" (EA's McHardy, selling FIFA 13's first touch against FIFA 12). A ball got away
  only when it was over-hit, in the air to a poor controller, met by a receiver sprinting into it,
  contested at the moment of arrival, or played first time. The First Touch Control Error slider
  first appears in FIFA 13.

**The changes.**

1. **The CPU plays no driven ground pass** at any level (it was World Class and Legendary's for
   passes of 18 m or more). The pass buttons are ground pass, through ball and lob; the cutback is a
   ground pass. The kick itself is unchanged: an ordinary ground pass arrives at 5.2-10 m/s, so it
   travels at about 8-14 m/s averaged over its length (`ground_pass_launch_speed` in `sim.rs`).
2. **A running receiver takes the ball in his stride** (`ai::receive_point`, `Receive::Stride`). If
   he is already moving at 3 m/s or more within 60 degrees of the ball's direction (a ball played
   into his run), he keeps running and meets the ball where it catches him up: the first point of
   its path (below the low-ball height) that is at least as far ahead of him as he would run at his
   current speed by the time the ball gets there, and that he can reach in that time.
   `ai::receive_move` keeps him on that line at a throttle that brings him there with the ball,
   never faster than he is already running and never below 35% of his pace. A ball whose earliest
   reachable point is more than 1.5 m ahead of him the way it travels (`RUN_ON_MIN_MM`, a ball into
   space) he runs on to and takes moving at that point, standing start or not (`Receive::RunOn`).
   Contested, he attacks the ball as before.
3. **A standing receiver settles on the ball's line, not on a sample of it.** The settle point was
   the nearest of the ball's path samples taken every 4 ticks. As the ball rolled, the samples
   shifted every tick and the point jumped up and down the line, so the receiver drifted away from
   the ball and then ran back at it. It is now the closest point on the continuous path, and a
   receiver already within 0.5 m of the line (`RECEIVE_ON_LINE_MM`) holds where he is.
4. **The human side's controlled receiver uses the same rule.** The move assist on a controlled
   player with our pass in flight to him steered him to the pass's target point and, inside 4.2 m of
   the ball, to a point between the ball and that target (off the line he had settled on, then
   head-on into the ball); once there it turned him to face the ball every tick. It now uses `receive_point` and `receive_move`, as AI teammates
   and the CPU do. The facing snap is gone: it made a settled receiver twitch 21 degrees a tick
   (idle twitch in `tests/team_shape.rs` 1.01% → 0.04%, bound 1%).
5. **No level-dependent first touch.** `touch_adj_mm_s` is 0 at every level (Amateur -7000 and
   Semi-Pro -5500 mm/s before).

**Tried and reverted: racing the real ball.** The CPU's interception race assumes a ground pass
travels at 15.4 m/s (17.8 m/s along the lane, `PASS_AVG_MM_S`), faster than the 8-14 m/s the kick
actually gives an ordinary pass. Racing the real speed with the same level margins halved 5v5
World Class passing (381 → 184 passes a match), cut completion from 85% to 79% and nearly doubled
the shots, because almost no pass then cleared the margins. The margins
(`pass_safety_ticks`) were calibrated by measurement with the faster speed, so the two have to be
recalibrated together; until then the race keeps 15.4 m/s.

**Tried and reverted: running on to every through ball.** After the receive rule, a through ball's
taker is still moving with the ball at more than 2 m/s on 7-9% of completed through balls (main:
42-48%, mostly receivers drifting down the ball's line). The trace of every through ball (seeds 1-2,
5v5, Professional) shows why: the threat test (`path_contested`) calls about three in four of them
contested at the kick, and a contested receiver attacks the earliest point of the path he can
reach, which for a runner the ball is coming up behind is back toward the passer, at about 8 m/s.
Two changes were measured and reverted (seeds 1-3, Professional):

| change | through balls completed, 5v5 / 11v11 | all passes completed | intercepted |
|---|---:|---:|---:|
| this branch | 80% / 83% | 86% / 85% | 13% / 14% |
| run on to every ball whose target is ahead of the receiver, sprint if raced | 55% / 56% | 75% / 73% | 24% / 27% |
| the same, and the threat test only from the first point the receiver can reach | 57% / 65% | 76% / 76% | 24% / 24% |

The CPU aims its through balls 5-8 m ahead of the runner, at points a defender reaches first unless
the runner comes back for the ball. A runner who keeps running on, as in FIFA, loses the ball. The
fix belongs in the through-ball target choice, not in the receive rule.

**Before and after.** CPU v CPU, both sides at the same level, seeds 1-6, 6-minute matches
(`psfc-replay/examples/passdiag.rs`; "main" is the branch point, "new" this change). Receiver
columns are for completed passes, measured the tick before the touch. "Moving with the ball" and
"moving back at the ball" are the taker's velocity along the ball's direction of travel.

| format | level | build | passes/match | completed | intercepted | bounced off receiver | kept 2 s | receiver speed at touch (median) | ball-receiver closing speed (median) | receiver moving with the ball >2 m/s | receiver moving back at the ball >4 m/s | ran back >3 m |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5v5 | amateur | main | 156 | 76% | 11% | 11.8% | 60% | 4.2 | 9.6 | 24% | 28% | 15% |
| 5v5 | amateur | new | 169 | 88% | 11% | 0.1% | 70% | 1.5 | 10.1 | 2% | 28% | 27% |
| 5v5 | professional | main | 166 | 84% | 15% | 0.4% | 59% | 4.8 | 10.8 | 22% | 37% | 20% |
| 5v5 | professional | new | 185 | 86% | 13% | 0.3% | 61% | 3.0 | 10.4 | 4% | 31% | 18% |
| 5v5 | world_class | main | 189 | 84% | 14% | 0.6% | 58% | 4.8 | 10.7 | 23% | 33% | 14% |
| 5v5 | world_class | new | 192 | 86% | 13% | 0.1% | 58% | 2.4 | 10.1 | 4% | 30% | 16% |
| 5v5 | legendary | main | 191 | 85% | 13% | 0.7% | 56% | 4.8 | 10.7 | 24% | 34% | 14% |
| 5v5 | legendary | new | 194 | 87% | 12% | 0.1% | 60% | 1.9 | 9.8 | 5% | 27% | 14% |
| 11v11 | amateur | main | 149 | 76% | 14% | 9.3% | 63% | 4.3 | 9.0 | 29% | 24% | 12% |
| 11v11 | amateur | new | 152 | 84% | 15% | 0.2% | 68% | 1.4 | 10.3 | 3% | 25% | 24% |
| 11v11 | professional | main | 162 | 85% | 14% | 0.2% | 66% | 4.7 | 9.4 | 29% | 31% | 16% |
| 11v11 | professional | new | 174 | 85% | 14% | 0.2% | 68% | 1.5 | 9.6 | 4% | 24% | 18% |
| 11v11 | world_class | main | 172 | 87% | 12% | 1.0% | 71% | 4.5 | 10.0 | 25% | 29% | 15% |
| 11v11 | world_class | new | 182 | 87% | 12% | 0.4% | 69% | 1.4 | 9.3 | 4% | 23% | 18% |
| 11v11 | legendary | main | 185 | 88% | 11% | 0.6% | 71% | 4.5 | 9.8 | 25% | 27% | 13% |
| 11v11 | legendary | new | 196 | 89% | 11% | 0.3% | 69% | 1.4 | 9.0 | 4% | 23% | 16% |

- **Completion is up at every level, most at Amateur** (76% → 88% in 5v5, 76% → 85% in 11v11),
  because Amateur's passes no longer bounce off the receiver (11.8% and 9.3% of passes → 0.1-0.2%):
  that was the level's trap penalty, which FIFA 10-12 did not have.
- **Receivers meet the ball slower**: 1.4-2.5 m/s at the touch against 4.2-4.8 m/s, and fewer run
  back at it faster than 4 m/s (23-31% against 24-37%). More of them come back toward the passer
  by 3 m or more before the touch (15-25% against 12-20%), most at Amateur: the "earliest point"
  rule when a defender threatens the pass, as in FIFA 10.
- **Fewer passes are taken on the run** (2-5% of completed passes moving with the ball at more than
  2 m/s, against 22-29%). Most of main's were the drift artifact of change 3, receivers sliding
  down the line ahead of the ball; but through balls are not yet taken in stride as in FIFA (see
  the reverted experiment above).

## Still open

- **Keepers stopped almost every shot from 12-16.5 m** once walking the ball in was gone (main
  saved 93-94% of them in both formats). The keeper's reach, reaction and close-range spread are
  now modelled on real keepers and coaching sources, and the save share by distance is in
  `docs/goalkeeper-reach.md`: 71-73% from 12-16.5 m, 47% from 6-12 m.
- **The thinnest ladder steps are now at the bottom.** With the keeper change (seeds 1-12, both
  orientations, goal difference a match, main → now): 11v11 Semi-Pro over Amateur +1.29 → +0.83,
  World Class over Professional +0.12 → +0.42, Legendary over World Class +0.62 → +1.62; 5v5
  Semi-Pro over Amateur +1.04 → +0.67, the other steps +1.25 to +2.83. Every higher level still
  wins more than it loses.
- **5v5 Professional takes 16.8 shots a team** (band 8-12; main 19.9). Most of the added shots are
  chances of 60-90 permille, which score about 6-12% of the time, close to a real shot from the edge
  of the area.
- **On target at the top** is above the bands now that Legendary finishes cleanly: 5v5 66% and
  11v11 62% (bands 40-50% and 45-55%).

## Tests

`sim/psfc-sim/tests/passing_shooting.rs`:

- `uncontested_pass_is_received_cleanly`: an 11 m/s ground pass across an empty midfield
  (Professional); the receiver takes it at under 3 m/s and nobody else touches it. Before the
  receive rule he arrived sprinting.
- `pressed_carrier_in_range_shoots`: a World Class carrier 14 m out with a defender 1.5 m
  goal-side and nobody to pass to shoots within 1.5 s and never carries the ball within 9 m of goal
  first.

Diagnostics: `psfc-replay/examples/passdiag.rs` (one CSV row per open-play pass) and the
`min_dist` column added to `shotdiag`'s possession file.
