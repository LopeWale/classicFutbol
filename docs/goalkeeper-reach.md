# Goalkeeper reach: how far and how fast a keeper gets across his goal

## What was wrong

From 12-16.5 m the keepers saved 91-94% of shots on target, and from beyond the box every one
(`shotdiag`, Professional to Legendary pooled). Real keepers save about 69% of shots on target:
about 60-62% inside the box and 85-87% outside it
(`research_notes/FIFA 10-12 passing shooting and difficulty/shooting_and_goalkeeping.md`, top-five
leagues 2022/23 and the 2022 World Cup). In FIFA 10-12 a keeper is beaten by placement: manual
shooting lets you "hit the far corners out of the keepers reach", assisted shooting pulls shots "to
the middle" where they are saved (FIFA 11 and FIFA 12 community guides, same notes).

The sim's keeper could reach almost the whole goal against any shot:

- **Reach.** A dive could move the keeper's centre of mass up to 1.85 m + 12 mm per Goalkeeping
  point (2.8 m at 82), at a lateral burst of about 4.8 m/s, whatever the time the ball took to get
  there. On top of that, the glove capsule (0.44 m + 2 mm per point, about 0.6 m) let a fully
  stretched keeper touch a ball 1.65 m from his centre. Together he covered about 3.4 m of the
  3.55 m half-goal.
- **Reaction.** Every keeper rated 60 or more reacted in 10 ticks (0.17 s), faster than the mean of
  any measured keeper.

## What FIFA and the measurements say

EA never published FIFA 10-12's save formula. What it did describe are the inputs (FIFA 11 feature
list): "Keepers with better diving attributes will be able to reach farther for shots. Reaction
times based on reflex attribute", and the keeper's position and momentum when the shot is struck
(FIFA 10, FIFA 11). So the reach and the reaction come from the keeper's attributes and his
body, and the shooter beats him by placing the ball where he cannot get in time. EA gives no
distances, so the numbers come from biomechanics
(`research_notes/FIFA PES keeper dives and contact/goalkeeper_dive_lifecycle.md`):

- **Reaction:** 211 ± 25 ms from the cue to dive onset (Ibrahim et al. 2019, 10 elite Ajax keepers,
  force plates), with no effect of posture or height.
- **Push-off:** the contralateral leg is on the ground 480 ms and the ipsilateral 400 ms,
  overlapping; together they give the centre of mass about 2.7 + 1.2 m/s of horizontal speed
  (Ibrahim et al. 2019). Peak horizontal momentum of 276-340 kg·m/s is about 3.2-4.0 m/s for an
  85 kg keeper.
- **Dive time:** about 0.5-0.7 s from dive onset to hand contact when the keeper knows the side
  (Spratford et al. 2009), about 1.0 s when he must read it and sidestep first (Ibrahim 2019).
- **What cannot be covered:** against a 21 m/s shot from 11 m, 28% of the goal cannot be protected
  by a keeper (Kerwin and Bray).

## The change

All in `sim/psfc-sim/src/ai.rs` and `sim.rs`; nothing branches on format or controller.

1. **Reaction from Goalkeeping** (`gk_reaction_ticks`): 13 ticks (the measured mean of 211 ms) at
   Goalkeeping 70, a tick faster per 15 points above it, down to 11 ticks (0.18 s, one standard
   deviation below the mean) at 100, and a tick slower per 15 points below 70, at most 15 ticks.
   It replaces the flat 10 ticks. The same delay holds the keeper's hands before the reaction in
   `resolve_ball_contacts` (`pre_reaction`), so a shot that arrives inside it goes past him.
2. **Reach from time** (`dive_peak_speed_mm_s`, `dive_max_travel_mm`): the centre of mass speeds up
   linearly over a 0.4 s push-off (`DIVE_PUSH_OFF_TICKS`) to a peak of 3.2 m/s at Goalkeeping 50,
   rising to 4.0 m/s at 100, then holds it. At Goalkeeping 80 that is about 0.3 m in 0.25 s, 1.1 m in
   0.5 s and 2.0 m in 0.75 s. `schedule_dive` caps the dive's lateral travel at what fits in the time
   the ball takes to arrive, so a keeper on the line between ball and goal centre cannot reach a
   fast shot placed near a post. A keeper who dives again from the ground (the chained re-dive in
   `gk_live_ball_branch`) gets half of a standing dive's travel in the same time.
3. **Fingertip reach** (`dive_glove_radius_mm`): the glove capsule is 0.25 m + 1 mm per point (about
   0.33 m at 82), so a fully stretched keeper touches a ball about 1.3-1.4 m from his centre of
   mass: the glove point 1.0-1.05 m along the dive plus the hand and the ball.
4. **Gather reach unchanged:** a lying keeper still scoops a loose ball within 0.44 m + 2 mm per
   point plus a 0.6 m arm sweep (`gk_gather_reach_mm`, about 1.2 m at 82). It no longer shares the
   dive's glove constant, so the smaller fingertip capsule does not shrink it.

## Close range: the spread

**What was wrong.** With the reach and reaction above, a shot struck within 7.3 m of the keeper
reaches him in a median 12-13 ticks (p10 3, p90 19-23; 43 such shots at Legendary, seeds 1-12,
`closediag` in the session scratchpad), so about half arrive inside his 12-13-tick reaction and he
blocks them only if they hit his torso (390 mm). From 6-12 m the keeper saved 27-32% of shots on target, where the target is 45-60%. The
sim's keeper waited for the strike; a real one does not.

**What the coaching sources and FIFA say.**

- England Football: the spread "is used when a keeper is positioned three to eight yards away from
  the ball"; the keeper splits his legs "as low to the floor as possible" and spreads his arms "as
  wide as they can" ([Different saving actions for goalkeepers](http://learn.englandfootball.com/articles-and-resources/coaching/resources/2023/Different-saving-actions-for-goalkeepers)).
- FIFA Training Centre (Olympic tournament 2024 analysis): against a strike from within 1-6 m "the
  goalkeeper must initiate an X-block technique before the attacking player strikes the ball at
  goal to have any chance of making contact with the ball"; and once set, "if the attacker takes an
  additional touch away to either side, the goalkeeper is very limited in what they can do"
  ([Shot-stopping from close range](https://www.fifatrainingcentre.com/en/game/tournaments/olympic-football-tournament/2024/men/goalkeepers-shot-stopping-from-close-range.php),
  [Defending the goal or the space](https://www.fifatrainingcentre.com/en/practice/elite-sessions/goalkeeper/defending_the_goal_or_the_space.php)).
- Premier League on Raya's spread saves: the keeper reads the striker's trigger, and once the
  striker "put his head down to strike the ball" he "stepped forward" into the spread
  ([The goalkeeper technique that keeps deciding major trophies](https://www.premierleague.com/en/news/4656688/title-race-the-goalkeeper-technique-that-keeps-deciding-major-trophies)).
- FIFA 11 gave the keeper this cue in the game itself: Be a Goalkeeper showed "a red dot under
  players to signify when they were about to shoot" (EA at GDC Europe 2011,
  [GameSpot](https://www.gamespot.com/articles/ea-sports-on-goalkeeping-in-fifa/1100-6329140)).
  EA did not publish how its keeper AI uses the wind-up, so the sim's numbers below come from the
  coaching sources and body size.

**The change** (`ai::gk_strike_cue_tick`, `ai::gk_spread_set`, `ai::gk_in_spread`, the end of
`ai::decide_goalkeeper`, and the standing block in `sim::resolve_ball_contacts`; the same rule for
both formats and both controllers):

1. **Cue.** When an opponent carrier within the keeper's spread range, with the keeper on his feet
   and goal-side of him, starts winding up a shot (the shot power bar), the keeper's brain records
   the tick (`GoalkeeperBrain::strike_cue_tick`). The range (`gk_spread_range_mm`) is the distance
   a typical close-range shot travels in the keeper's reaction time: 21.5 m/s (the measured median
   of shots struck within 9 m of the keeper, `GK_SPREAD_SHOT_SPEED_MM_S`) times 11-15 ticks, so
   about 4.7 m at Goalkeeping 70-84 and 3.9 m at 100. A shot from closer reaches him before he
   could move, which is the FIFA Training Centre's reason for the X-block; from further out he
   stays set and dives. It sits inside both coaching ranges (1-6 m and 3-8 yards).
2. **Set.** A reaction later (`gk_reaction_ticks`, the same 211 ms mean as for a struck ball) the
   spread is set. From then on the keeper neither moves nor dives: he has committed.
3. **Reach.** In the spread he blocks a ball up to 1.5 m high within 0.95 m of his centre
   (`GK_SPREAD_REACH_MM`: arm span about standing height, hands about 0.85 m out with the arms
   angled down, plus the ball's radius; estimated from body size). Above 1.5 m his ordinary
   standing reach applies.
4. **Over.** The spread lasts while the shot is still coming at him: in front of him and travelling
   towards his goal. Once the shot is blocked, has gone past him, or never came (the shooter faked,
   passed or took another touch), he is down for the shortest get-up of a save (0.6 s,
   `GoalkeeperBrain::spread_down_until`). Down, he keeps the same shape and the same reach. A goal
   ends it the same way, and through the celebration he lies still until the get-up is over, then
   joins the drift, as after a dive; a restart ends it outright.
5. **Drawn from the sim.** The WASM packs action code 9 for a keeper in the spread, and the renderer
   draws the split stance (`SIM_ACTION_GK_SPREAD` in `engine3d.js`) only from that code. It
   replaces a distance heuristic that drew a spread whenever an opponent and the ball were close,
   whether or not the sim's keeper was blocking.

**What the browser check found, and what it changed.** The first version held the keeper only
until the strike and used England Football's outer limit, 8 yards, as the range. Frame by frame
(5v5 and 11v11 at Legendary, a Playwright capture that steps the sim tick by tick from the
shooter's wind-up), the keeper then slid 1.5 m sideways while drawn in the split stance, and kept
the stance while a shot cleared the bar and came back off the 5v5 wall. In the sim he still had the
spread's reach while running. Steps 2 and 4 above (committed until the shot is over, then down)
fix both: the stance on screen is a keeper who cannot move, as in the sim.

Committed, though, a keeper who spread from 5-7 m lost shots he could have dived for: saves from
9-12 m fell (5v5 53% → 42%, 11v11 62% → 49%). A sweep in the sim's own model shows why. A low
21.5 m/s shot passes a keeper rated 82 at a lateral offset of 0-2.0 m; the table shows how far to
his side he still touches it:

| struck from | keeper who dives | keeper in a spread |
|---|---:|---:|
| 2.5-3 m | 0.3 m | 0.9 m |
| 4 m | 0.7 m | 0.9 m |
| 5 m | 1.3 m | 0.9 m |
| 6 m | 1.4 m | 0.9 m |
| 7 m | 1.6 m | 0.9 m |
| 8-10 m | 1.8-2.0 m | 0.9 m |

The spread pays off only until about 4.3 m, where the shot arrives inside the keeper's reaction.
Hence the range in step 1: the shot's travel in his reaction time.

**The second browser check** (same capture, the final rule, a fixed seed so the match can be rerun
natively tick for tick): 5v5 Legendary, a shot from 2.4 m. The keeper sets his spread 12 ticks
after the wind-up, stops within 4 ticks (19 mm) and does not move again; the shot passes 1.3 m from
his centre, outside the 0.95 m reach, and goes in. The celebration then walked him 0.2 m while he
was still drawn down; he now lies still for the 0.6 s get-up (test
`a_keeper_beaten_in_a_spread_stays_down_through_the_celebration`).

**Recaptured in the browser after that fix**, same seed, Legendary:

- **5v5:** the keeper reads the same millimetre from +15 to +45 ticks after setting, through the goal at +27. He is up at +48 and walks off in his normal pose.
- **11v11:** the keeper's own event, a shot from about 2.9 m that goes 1.5 m wide of him and in. He is still from +6 to +42 and up at +45.
- **Bodies:** in 11v11 the scorer celebrates beside him. No player comes closer than 0.80 m; the scorer's nearest is 0.87 m. The overlap the crops seem to show is depth in the camera's perspective.

## Before and after

Share of on-target shots saved, by distance from goal, CPU v CPU at the same level, Professional to
Legendary pooled, seeds 1-12, 10-minute matches (`psfc-replay/examples/shotdiag.rs`; shots in
brackets). "main" is the branch point, "reach only" is the reach and reaction above without the
spread, "now" is this change. The targets are the FIFA-feel bands this project set from the real
save rates below.

| format | build | 0-6 m | 6-12 m | 12-16.5 m | 16.5-20 m | inside the box | outside the box |
|---|---|---:|---:|---:|---:|---:|---:|
| | target | 20-35% | 45-60% | 60-72% | 75-85% | 60-62% | 85-87% |
| 5v5 | main | 17% (24) | 51% (202) | 94% (386) | 100% (56) | 53% | 94% |
| 5v5 | reach only | 25% (16) | 27% (174) | 75% (415) | 96% (68) | 30% | 78% |
| 5v5 | now | 20% (25) | 47% (165) | 71% (404) | 94% (70) | 49% | 74% |
| 11v11 | main | 33% (6) | 60% (88) | 93% (102) | 100% (8) | 77% | 100% |
| 11v11 | reach only | 12% (8) | 32% (111) | 72% (113) | 96% (23) | 51% | 95% |
| 11v11 | now | 75% (4) | 47% (116) | 73% (124) | 95% (19) | 61% | 94% |

- **Main's keepers stopped everything from range**: 93-100% from 12 m out, so the only way to score
  was to walk the ball in. Now 12-16.5 m is 71-73% in both formats, in the band.
- **The reach alone made 6-12 m far too easy** (27% and 32% saved): the keeper waited for the strike
  and most close shots arrive inside his reaction. With the spread, 6-12 m is 47% in both formats
  and 0-6 m 20% in 5v5, both in their bands. The 11v11 0-6 m cell has 4 shots and says nothing.
- **Beyond 16.5 m is still saved 94-95%** (band 75-85%), though on few shots.

Same-level goals per team per 10-minute match, seeds 1-12 (`psfc-replay analyze --preset levels`,
main → now): 5v5 Professional 2.79 → 4.50, World Class 1.88 → 3.58, Legendary 2.12 → 4.00;
11v11 Professional 1.08 → 2.17, World Class 0.50 → 1.17, Legendary 0.75 → 1.79. Shots and passing
are close to main; the goals come from the keeper no longer stopping every shot from range. Full
reports: `docs/match-analytics-keeper-spread-levels-seeds1-12.md` and
`docs/match-analytics-keeper-spread-ladder-seeds1-12.md` (JSON beside them).

Real football: about 60-62% saved inside the box and 85-87% outside it, about 25% from the central
six-yard box, and about 70-75% from 12-16.5 m (estimate from the same sources).

## Still open

- **5v5 scores a lot**: 3.6-4.5 goals per team per 10 minutes at the top three levels. Most 5v5
  shots on target come from 12-16.5 m (404 of 669), and those are now saved at the real rate, so
  the volume of shots from there is what to check next: real small-sided football and FIFA's own
  futsal mode have no published shot-distance numbers this project has found yet.
- **Outside the box is still saved too often** (94-95% against 85-87%): long shots in the sim are
  struck from 16-22 m at chance qualities of 60-100 permille and mostly at the keeper.
- **The keeper's position before the shot** (coming off his line to narrow the angle,
  `docs/goalkeeper-ai.md`) has not been checked against coaching sources: a real keeper narrows
  the angle so that a close shot needs to be placed.

## Tests

`sim/psfc-sim/tests/goalkeeper_dive_lifecycle.rs`, `dive_lifecycle_does_not_reduce_saves`: the
216-shot battery saves 192 and concedes 24 (it was 204 and 12); the extra goals are shots placed
near a post that a keeper on the bisector cannot reach in time. Hand contact is within 2 ticks of
the ball's arrival on at least 90% of saving dives and never more than 3 off; the rest are late
reflex lunges after a sidestep. The 5v5 save test in `sim.rs` shoots from 18 m (it was 10 m): from 10 m an assisted tap placed
2 m from the keeper arrives 0.2 s after his reaction, beyond any keeper's reach in that time.
