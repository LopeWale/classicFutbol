# Shot volume and accuracy: one shot error for a person and the CPU

Research: `reports/FIFA 10-12 shot volume and accuracy.md` and the notes under
`research_notes/FIFA 10-12 shot volume and accuracy/`. This page is what was changed and what it
measured. Every share is printed with the count it is a share of. All matches are CPU against
CPU, 10 minutes, the same seeds before and after. "Before" is commit `4beb0ea`. The data behind
every table is in `docs/shot-volume-and-accuracy/`.

## Result

Shots now miss, and both formats score about two goals a match fewer at Professional. Both still
score more than the targets, and 5v5 still takes more shots than its target.

| Professional, 24 matches per format | 5v5 before | 5v5 after | 11v11 before | 11v11 after | Target | Real football |
|---|---|---|---|---|---|---|
| Shots that miss (wide, over, post) | 18% (158/860) | 31% (276/885) | 14% (55/389) | 25% (76/306) | | 42% |
| Shots on target (goal or save) | 63% (541/860) | 44% (389/885) | 59% (230/389) | 43% (133/306) | 40-50% (5v5), 45-55% (11v11) | 33% |
| Shots blocked | 18% (153/860) | 23% (207/885) | 24% (95/389) | 30% (92/306) | | 25% |
| Goals per match, both teams | 7.71 (185) | 5.71 (137) | 4.50 (108) | 2.58 (62) | 2.0-3.0 (5v5), 1.2-1.7 (11v11) | |
| Shots per team | 17.92 | 18.44 | 8.10 | 6.38 | 8-12 (5v5), 4-7 (11v11) | |
| On-target shots the keeper kept out | 66% (356/541) | 65% (252/389) | 53% (122/230) | 53% (71/133) | 70-80% (5v5), 65-75% (11v11) | 71% |

"Real football" is 4,440 non-penalty shots in 182 matches of open event data (33% on target, 25%
blocked, 42% off target, 9.5% scored); the research report's larger sample gives 34 / 25 / 41.

- **Goals fell in both formats, and both falls are established.** Match by match on the same
  seeds, 5v5 fell by 2.00 goals a match (standard error 0.61) and 11v11 by 1.92 (standard error
  0.35).
- **Both formats are still above target**: 5.71 against 2.0-3.0 in 5v5 and 2.58 against 1.2-1.7
  in 11v11. What is left is how many good chances there are and how many on-target shots go in,
  not how often shots miss. See "Not fixed".
- **11v11 shots per team are inside the band now** (8.10 to 6.38, band 4-7) with the shot decision
  untouched: 33 of the 83 fewer shots are headers at goal (52 to 19), which are now attempted
  within 12.5 m of the goal line instead of 15.5 m, and 49 are finesse shots (164 to 115), which
  I did not trace. 5v5 volume did not move (17.92 to 18.44, band 8-12).
- **Where the sim takes most of its shots, the finishing now matches real football.** From
  11-16.5 m at Professional, on target / missed / scored: 11v11 35% (50/141) / 30% (42/141) / 16%
  (23/141), 5v5 42% (221/520) / 32% (164/520) / 13% (66/520), real 40.5% / 32.3% / 13.4%. Before,
  62% (108/175) and 66% (341/514) were on target and 28% (49/175) and 23% (116/514) were scored.
- **The higher level is still ahead at every rung of the ladder**, after I corrected two rungs
  that the first version of the model closed (Legendary and Amateur). See "The ladder".

Two changes a player will feel:

- **A person's shot now carries the same error as the CPU's at Professional.** Before, a person
  with Shooting 70 missed his aim by 0.39 m at most from any range, and the CPU by nine times
  that. FIFA 10-12 gives user and CPU the same error (the Shot Error slider defaults to 50 for
  both), so the sim now does too.
- **The keeper leaves a shot that is going wide or over.** Before, he dived at them.

## What the research said

- **Real shots miss far more than the sim's did.** Of 37,861 non-penalty shots in the big five
  leagues (2015/16), 34% were on target, 25% blocked and 41% off target. By distance, foot shots
  from 11-16.5 m were 40.5% on target, 32.3% off, 27.2% blocked and 13.4% scored; one on-target
  shot in three from there is a goal.
- **The error is an angle.** Unblocked foot shots spread about 10-13 degrees around the line to
  the middle of the goal at every range beyond 11 m. Where they cross the goal line from
  11-16.5 m fits a normal curve 3.7 m wide: a quarter within 1.2 m of the centre, 71% inside the
  posts.
- **FIFA 10-12 gives the user the same error as the CPU.** EA describes a spread set by the
  shooter's skill plus separate situational terms ("we can tune the error on shots based on the
  situation", FIFA 10; "a low-skill player will have a much higher variance in his shot
  placement", FIFA 11). The Shot Error slider defaults to 50 for user and CPU alike.
- **Headers are inaccurate and come from close in.** 32% on target, 57% off, 11% blocked, 10.7%
  scored; 9 in 10 are taken inside 12.7 m.
- **A side-foot placement misses by about two thirds of an instep strike** (28.8 cm against
  45.9 cm from 6 m in the laboratory).
- **Keepers do not stop shots that are going to miss.** In the open event data a keeper stopped
  a shot that was heading off target on 11 of 1,880 off-target shots (0.6%). Coders file a stop
  near the post as a save, so near misses are under-counted in that figure.

## What was wrong

1. A person's shot carried almost no error: 0.39 m at most either side for a Shooting 70
   player, at any range. The CPU's carried nine times that, growing with distance. The two were
   different players.
2. The CPU's error was a flat spread around an aim 0.73 m inside the far post, so on-frame shots
   landed where the keeper could not get them: from 6-11 m, 71% (46/65) of on-target shots in
   11v11 and 68% (55/81) in 5v5 were goals, against 53% in real football.
3. A curled shot was aimed at its target and then bent about 0.9 m back toward the middle, so a
   curled shot that erred wide came back in. Finesse shots were 42% of all shots and 5% of them
   missed (8/164 in 11v11, 18/360 in 5v5).
4. The on-target credit was worked out from a straight line with gravity only. It ignored the
   bend and the dip.
5. The CPU's over-the-bar mis-hit added 2.6 m to that straight-line height; the dip then brought
   most of them back under the bar. 30% of Professional's shots were meant to go over and 3%
   did (11/389 in 11v11, 24/860 in 5v5).
6. Every header at goal was credited on target, they were taken from as far as 15.5 m, and 1 of
   159 scored.
7. The keeper dived at shots that were going wide or over.

## The model now

One shot model for a person and the CPU, in both formats (`execute_kick`, `sim.rs`).

- **Error of direction.** One standard deviation is `(105 - Shooting) x 9.5 mrad`
  (`SHOT_ERR_URAD_PER_PT`): 200 mrad, 11.5 degrees, for Shooting 84, which is what the sim's
  shooters average. The miss at the goal line is that angle times the range, never less than the
  9 m value (`SHOT_ERR_MIN_RANGE_MM`), drawn from a near-normal curve (the sum of three uniform
  draws).
- **Kind of strike.** Driven 1.0, finesse 0.67 (was 0.55), low driven 0.64, manual aim 0.36.
- **Situation, each term on its own.** Turning to shoot, sprinting, a wide angle and an
  overcharged bar as before, plus a defender within 2 m: up to +25% with one on the shooter at
  1 m (`SHOT_PRESSURE_*`).
- **Level.** `shot_err_pm` is now only the level's share of that error: 1500 / 1150 / 1000 / 850 /
  450 from Amateur to Legendary, 1000 for a person. The CPU-only 9x base and its distance
  factor are gone.
- **Aim.** With an error this wide, aiming at the post only sends shots wide. The CPU aims 44% /
  47% / 50% / 57% / 72% of the way to the post (was 68% to 90%). A person's aim is his stick, as
  before (neutral stick: 66%).
- **Curl.** A curled shot is launched off its target by the bend it will take, so it arrives at
  the target plus its error, like any other shot.
- **Over the bar.** The CPU's mis-hit share is 23% / 21% / 19% / 16.5% / 16% at 14 m, half that
  inside 7 m and double at 28 m, times the situational terms, and the mis-hit now clears the bar
  (the launch is checked against the ball's own flight). A person's high misses still come from
  his power bar.
- **On target.** The credit is the struck ball's own flight, with bend, dip and bounce, crossing
  the goal line inside the frame (`predict_goal_line_crossing`, the same integrator the ball
  uses).
- **Headers.** Taken at goal within 12.5 m of the goal line (`HEADER_AT_GOAL_MAX_MM`, was
  15.5 m). Direction error `(110 - Shooting) x 15.6 mrad` (about 22 degrees for Shooting 85),
  32% go over the bar, scaled by the level as foot shots are.
- **The keeper leaves a shot that will miss** (`GK_LEAVE_MARGIN_MM`, `gk_shot_save` in `ai.rs`).
  Once he has reacted he reads the same flight prediction; when the ball will pass more than
  0.5 m outside a post or over the bar he holds his stance. The 0.5 m is an estimate of the near
  miss he cannot tell from a shot on target.

The shot decision (when the CPU shoots) is unchanged.

## Professional, foot shots by distance

### 11v11

| Distance | | Share of foot shots | On target | Missed | Blocked | Goal | Goal per on-target shot |
|---|---|---|---|---|---|---|---|
| 0-6 m | real | 3.9% | 66.9% | 24.6% | 8.5% | 52.3% | 78.2% |
| | before | 7% (22/337) | 73% (16/22) | 9% (2/22) | 9% (2/22) | 55% (12/22) | 75% (12/16) |
| | after | 9% (25/287) | 60% (15/25) | 12% (3/25) | 24% (6/25) | 28% (7/25) | 47% (7/15) |
| 6-11 m | real | 19.6% | 47.8% | 33.1% | 19.1% | 25.4% | 53.2% |
| | before | 36% (121/337) | 54% (65/121) | 24% (29/121) | 21% (25/121) | 38% (46/121) | 71% (46/65) |
| | after | 36% (103/287) | 60% (62/103) | 13% (13/103) | 27% (28/103) | 31% (32/103) | 52% (32/62) |
| 11-16.5 m | real | 22.7% | 40.5% | 32.3% | 27.2% | 13.4% | 33.0% |
| | before | 52% (175/337) | 62% (108/175) | 11% (20/175) | 27% (47/175) | 28% (49/175) | 45% (49/108) |
| | after | 49% (141/287) | 35% (50/141) | 30% (42/141) | 35% (49/141) | 16% (23/141) | 46% (23/50) |
| 16.5-25 m | real | 33.9% | 28.6% | 38.2% | 33.2% | 4.3% | 15.2% |
| | before | 6% (19/337) | 32% (6/19) | 5% (1/19) | 58% (11/19) | 5% (1/19) | 17% (1/6) |
| | after | 6% (18/287) | 17% (3/18) | 33% (6/18) | 44% (8/18) | 0% (0/18) | 0% (0/3) |

### 5v5

| Distance | | Share of foot shots | On target | Missed | Blocked | Goal | Goal per on-target shot |
|---|---|---|---|---|---|---|---|
| 0-6 m | real | 3.9% | 66.9% | 24.6% | 8.5% | 52.3% | 78.2% |
| | before | 3% (23/753) | 70% (16/23) | 22% (5/23) | 4% (1/23) | 43% (10/23) | 62% (10/16) |
| | after | 4% (31/806) | 45% (14/31) | 23% (7/31) | 19% (6/31) | 23% (7/31) | 50% (7/14) |
| 6-11 m | real | 19.6% | 47.8% | 33.1% | 19.1% | 25.4% | 53.2% |
| | before | 19% (141/753) | 57% (81/141) | 33% (46/141) | 9% (13/141) | 39% (55/141) | 68% (55/81) |
| | after | 24% (197/806) | 55% (108/197) | 21% (42/197) | 24% (47/197) | 28% (56/197) | 52% (56/108) |
| 11-16.5 m | real | 22.7% | 40.5% | 32.3% | 27.2% | 13.4% | 33.0% |
| | before | 68% (514/753) | 66% (341/514) | 17% (87/514) | 16% (83/514) | 23% (116/514) | 34% (116/341) |
| | after | 65% (520/806) | 42% (221/520) | 32% (164/520) | 25% (131/520) | 13% (66/520) | 30% (66/221) |
| 16.5-25 m | real | 33.9% | 28.6% | 38.2% | 33.2% | 4.3% | 15.2% |
| | before | 10% (75/753) | 52% (39/75) | 23% (17/75) | 24% (18/75) | 4% (3/75) | 8% (3/39) |
| | after | 7% (58/806) | 41% (24/58) | 38% (22/58) | 21% (12/58) | 3% (2/58) | 8% (2/24) |


- **11-16.5 m is where the sim shoots from** (49% of foot shots in 11v11, 65% in 5v5) and where
  the result is closest to real football: missed 30% and 32% against 32.3%, scored 16% and 13%
  against 13.4%.
- **Closer in, shots still miss less than real ones**: from 6-11 m, 13% (13/103) in 11v11 and 21%
  (42/197) in 5v5 against 33.1%. The error is an angle, so it shrinks with the range; the floor
  at 9 m was set so that a quarter of shots from there miss the posts.
- **Close-range shots are blocked more than real ones**: 24% (6/25) and 19% (6/31) inside 6 m
  against 8.5%, on small counts.
- **The sim takes few long shots**: 6% and 7% of foot shots from 16.5-25 m against 33.9% in real
  football, and about twice the real share from inside 11 m in 11v11 (45%, 128/287, against
  23.5%). That is the shot decision, which this change did not touch.

## Professional, by kind of shot

| Format | Kind | | Shots | Goal | Saved | Blocked | Missed | Other |
|---|---|---|---|---|---|---|---|---|
| 11v11 | driven | before | 44% (173/389) | 36% (62/173) | 17% (29/173) | 20% (35/173) | 25% (44/173) | 2% (3/173) |
| 11v11 | driven | after | 56% (172/306) | 22% (38/172) | 23% (40/172) | 29% (50/172) | 25% (43/172) | 1% (1/172) |
| 11v11 | finesse | before | 42% (164/389) | 28% (46/164) | 35% (58/164) | 30% (50/164) | 5% (8/164) | 1% (2/164) |
| 11v11 | finesse | after | 38% (115/306) | 21% (24/115) | 24% (28/115) | 36% (41/115) | 18% (21/115) | 1% (1/115) |
| 11v11 | header | before | 13% (52/389) | 0% (0/52) | 67% (35/52) | 19% (10/52) | 6% (3/52) | 8% (4/52) |
| 11v11 | header | after | 6% (19/306) | 0% (0/19) | 16% (3/19) | 5% (1/19) | 63% (12/19) | 16% (3/19) |
| 5v5 | driven | before | 45% (391/860) | 30% (116/391) | 22% (85/391) | 13% (51/391) | 35% (136/391) | 1% (3/391) |
| 5v5 | driven | after | 49% (435/885) | 17% (74/435) | 26% (113/435) | 23% (98/435) | 33% (143/435) | 2% (7/435) |
| 5v5 | finesse | before | 42% (360/860) | 19% (68/360) | 58% (207/360) | 18% (64/360) | 5% (18/360) | 1% (3/360) |
| 5v5 | finesse | after | 42% (370/885) | 15% (57/370) | 33% (122/370) | 26% (98/370) | 25% (92/370) | 0% (1/370) |
| 5v5 | header | before | 12% (107/860) | 1% (1/107) | 59% (63/107) | 36% (38/107) | 3% (3/107) | 2% (2/107) |
| 5v5 | header | after | 9% (79/885) | 8% (6/79) | 20% (16/79) | 14% (11/79) | 52% (41/79) | 6% (5/79) |


- **Curled shots miss now**: 18% (21/115) in 11v11 and 25% (92/370) in 5v5, from 5% in both.
- **Headers miss now**: 63% (12/19) in 11v11 and 52% (41/79) in 5v5, against 57% in real
  football. In 5v5, 8% (6/79) are scored (real 10.7%); in 11v11, 0 of 19.
- **Driven shots score less**: 36% to 22% in 11v11 and 30% to 17% in 5v5. They miss as often as
  before (25% and 33%): what changed is where the on-frame ones land.

## Professional, where the struck ball was heading (its own flight, before anyone touched it)

| Format | | Heading inside the frame | Heading wide or over | Stops short | Saves made on shots heading wide or over |
|---|---|---|---|---|---|
| 11v11 | before | 80% (310/389) | 19% (73/389) | 2% (6/389) | 16% (12/73) |
| 11v11 | after | 64% (195/306) | 35% (107/306) | 1% (4/306) | 10% (11/107) |
| 5v5 | before | 79% (683/860) | 20% (172/860) | 1% (5/860) | 7% (12/172) |
| 5v5 | after | 63% (555/885) | 36% (320/885) | 1% (10/885) | 7% (22/320) |

## Professional, clear chances (chance quality at or above the level's good-chance mark)

- 11v11 before: 1.44 per team per match, scored 51% (35/69), 0.73 goals per team from them
- 11v11 after: 1.73 per team per match, scored 35% (29/83), 0.60 goals per team from them
- 5v5 before: 2.06 per team per match, scored 39% (39/99), 0.81 goals per team from them
- 5v5 after: 2.62 per team per match, scored 32% (40/126), 0.83 goals per team from them

## A mistake in my own measurement, and what it changed

Part way through I read the data as "the keeper stops 60% of the shots that are going to miss"
and wrote the leave rule on that reading. The reading was wrong. When a shot goes behind, the
goal-kick restart places the ball and gives it to the keeper in the same tick, and my shot
tracker filed that as a touch by the keeper: in the first three 5v5 matches, 16 of 19 "keeper
touches" were goal kicks. The tracker now reads the restart (`sim/psfc-replay/examples/shotctx.rs`),
and every number on this page comes from the corrected tracker, including the before column.

What the corrected data says about the keeper and shots heading off the frame, at Professional
over 24 matches per format, three builds on the same seeds:

| | 5v5 | 11v11 | Real football |
|---|---|---|---|
| Before: saves credited on shots heading wide or over | 7% (12/172) | 16% (12/73) | 0.6% (11/1,880) |
| Shot error model, keeper unchanged | 13% (41/316) | 17% (19/115) | |
| Shot error model and the leave rule | 7% (22/320) | 10% (11/107) | |

So the rule was worth keeping, for a smaller reason than the one I wrote it for: with more shots
heading wide the keeper was diving at more of them, and the rule halves that. Of the 22 that
remain in 5v5, 18 were heading over the bar and 4 within about 0.5 m of a post; 21 of the 22
are parries, the ball passing within his standing reach.

Goals per match with each step, same seeds: 5v5 7.71, 6.79, 5.71; 11v11 4.50, 2.75, 2.58. The
leave rule's own step is 1.08 goals in 5v5 (standard error 0.54), with 24 fewer parries back into
play (153 to 129), and 0.17 in 11v11 (standard error 0.38, not established).

## Every level

### 11v11

| Level (matches) | Shots per team | Goals per team | Goals per match (standard error) | On target | Kept out by the keeper | Blocked | Missed | Other |
|---|---|---|---|---|---|---|---|---|
| amateur before (12) | 7.42 | 0.96 | 1.92 (0.23) | 41% (73/178) | 68% (50/73) | 30% (54/178) | 25% (44/178) | 4% (7/178) |
| amateur after (12) | 6.83 | 1.00 | 2.00 (0.41) | 30% (49/164) | 51% (25/49) | 29% (48/164) | 38% (63/164) | 2% (4/164) |
| semi_pro before (12) | 6.04 | 1.46 | 2.92 (0.47) | 58% (84/145) | 58% (49/84) | 15% (22/145) | 24% (35/145) | 3% (4/145) |
| semi_pro after (12) | 6.08 | 1.08 | 2.17 (0.41) | 46% (67/146) | 61% (41/67) | 22% (32/146) | 25% (37/146) | 7% (10/146) |
| professional before (24) | 8.10 | 2.25 | 4.50 (0.28) | 59% (230/389) | 53% (122/230) | 24% (95/389) | 14% (55/389) | 2% (9/389) |
| professional after (24) | 6.38 | 1.29 | 2.58 (0.29) | 43% (133/306) | 53% (71/133) | 30% (92/306) | 25% (76/306) | 2% (5/306) |
| world_class before (12) | 5.62 | 1.58 | 3.17 (0.58) | 63% (85/135) | 55% (47/85) | 18% (24/135) | 16% (21/135) | 4% (5/135) |
| world_class after (12) | 4.71 | 0.67 | 1.33 (0.51) | 41% (46/113) | 65% (30/46) | 34% (38/113) | 24% (27/113) | 2% (2/113) |
| legendary before (12) | 4.75 | 1.38 | 2.75 (0.54) | 60% (68/114) | 51% (35/68) | 25% (28/114) | 11% (13/114) | 4% (5/114) |
| legendary after (12) | 4.08 | 1.04 | 2.08 (0.53) | 51% (50/98) | 50% (25/50) | 27% (26/98) | 18% (18/98) | 4% (4/98) |
| all levels before (72) | 6.67 | 1.65 | 3.29 | 56% (540/961) | 56% (303/540) | 23% (223/961) | 17% (168/961) | 3% (30/961) |
| all levels after (72) | 5.74 | 1.06 | 2.12 | 42% (345/827) | 56% (192/345) | 29% (236/827) | 27% (221/827) | 3% (25/827) |

### 5v5

| Level (matches) | Shots per team | Goals per team | Goals per match (standard error) | On target | Kept out by the keeper | Blocked | Missed | Other |
|---|---|---|---|---|---|---|---|---|
| amateur before (12) | 14.71 | 1.75 | 3.50 (0.58) | 44% (157/353) | 73% (115/157) | 29% (103/353) | 25% (90/353) | 1% (3/353) |
| amateur after (12) | 13.17 | 1.58 | 3.17 (0.52) | 30% (94/316) | 60% (56/94) | 23% (73/316) | 45% (142/316) | 2% (7/316) |
| semi_pro before (12) | 12.50 | 2.08 | 4.17 (0.52) | 58% (175/300) | 71% (125/175) | 21% (64/300) | 17% (50/300) | 4% (11/300) |
| semi_pro after (12) | 13.88 | 2.29 | 4.58 (0.82) | 48% (159/333) | 65% (104/159) | 16% (53/333) | 32% (108/333) | 4% (13/333) |
| professional before (24) | 17.92 | 3.85 | 7.71 (0.59) | 63% (541/860) | 66% (356/541) | 18% (153/860) | 18% (158/860) | 1% (8/860) |
| professional after (24) | 18.44 | 2.85 | 5.71 (0.48) | 44% (389/885) | 65% (252/389) | 23% (207/885) | 31% (276/885) | 1% (13/885) |
| world_class before (12) | 14.96 | 3.42 | 6.83 (0.52) | 69% (249/359) | 67% (167/249) | 16% (57/359) | 14% (51/359) | 1% (2/359) |
| world_class after (12) | 13.21 | 2.75 | 5.50 (0.73) | 56% (176/317) | 62% (110/176) | 13% (41/317) | 31% (98/317) | 1% (2/317) |
| legendary before (12) | 13.92 | 4.46 | 8.92 (0.82) | 75% (250/334) | 57% (143/250) | 14% (46/334) | 10% (32/334) | 2% (6/334) |
| legendary after (12) | 12.83 | 3.38 | 6.75 (0.84) | 59% (183/308) | 56% (102/183) | 13% (40/308) | 27% (82/308) | 1% (3/308) |
| all levels before (72) | 15.32 | 3.24 | 6.47 | 62% (1372/2206) | 66% (906/1372) | 19% (423/2206) | 17% (381/2206) | 1% (30/2206) |
| all levels after (72) | 14.99 | 2.62 | 5.24 | 46% (1001/2159) | 62% (624/1001) | 19% (414/2159) | 33% (706/2159) | 2% (38/2159) |

- **Shots miss more at every level in both formats.** The missed share rose from 25 / 24 / 14 / 16 /
  11% to 38 / 25 / 25 / 24 / 18% in 11v11 (Amateur to Legendary) and from 25 / 17 / 18 / 14 / 10%
  to 45 / 32 / 31 / 31 / 27% in 5v5.
- **Goals over all five levels fell** from 3.29 to 2.12 a match in 11v11 (72 matches each) and
  from 6.47 to 5.24 in 5v5. Level by level the samples are 12 matches and one standard error is
  0.2-0.8 goals, so apart from Professional (24 matches, compared seed by seed) a single level's
  change is mostly inside the noise: Amateur 11v11 (1.92 to 2.00) and Semi-Pro 5v5 (4.17 to 4.58)
  did not fall.
- **The keeper's share did not move in 11v11** (56% of on-target shots kept out before and
  after, all levels) and fell a little in 5v5 (66% to 62%).

## The ladder

A higher level against the one below it, 24 matches per pairing (seeds 1-12, each side at home
once), from the higher level's side. The number in brackets is one standard error of the mean
goal difference. Full reports: `docs/match-analytics-shot-error-ladder-before-seeds1-12.md` and
`docs/match-analytics-shot-error-ladder-after-seeds1-12.md`.

| Format | Pairing | Before: W-D-L, goals a match | After: W-D-L, goals a match | Share of the shots | Share of the xG |
|---|---|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 19-1-4, +1.62 (0.37) | 16-3-5, +0.83 (0.27) | 52% to 55% | 59% to 64% |
| 11v11 | Professional v Semi-Pro | 11-6-7, +0.29 (0.34) | 10-8-6, +0.29 (0.28) | 56% to 63% | 46% to 55% |
| 11v11 | World Class v Professional | 13-5-6, +1.17 (0.51) | 17-1-6, +1.33 (0.43) | 60% to 61% | 61% to 62% |
| 11v11 | Legendary v World Class | 12-8-4, +0.71 (0.32) | 15-5-4, +0.83 (0.35) | 56% to 54% | 57% to 53% |
| 11v11 | Legendary v Amateur | 23-1-0, +3.71 (0.33) | 22-2-0, +2.96 (0.34) | 74% to 78% | 70% to 77% |
| 5v5 | Semi-Pro v Amateur | 16-3-5, +0.67 (0.29) | 14-3-7, +0.71 (0.32) | 52% to 49% | 59% to 60% |
| 5v5 | Professional v Semi-Pro | 16-4-4, +2.08 (0.55) | 18-2-4, +1.58 (0.46) | 58% to 59% | 57% to 50% |
| 5v5 | World Class v Professional | 20-2-2, +3.83 (0.70) | 19-2-3, +2.21 (0.50) | 60% to 58% | 60% to 60% |
| 5v5 | Legendary v World Class | 17-4-3, +2.46 (0.63) | 15-3-6, +1.38 (0.62) | 56% to 53% | 55% to 51% |
| 5v5 | Legendary v Amateur | 24-0-0, +9.25 (0.74) | 24-0-0, +8.38 (0.56) | 73% to 73% | 68% to 71% |

- **The higher level is ahead at every rung**, by more than two standard errors at nine of the
  ten. The tenth, Professional v Semi-Pro in 11v11, is +0.29 (one standard error) before and
  after: that rung was not established before this work and is not now.
- **The margins in 5v5 are smaller** (World Class v Professional +3.83 to +2.21, Legendary v
  World Class +2.46 to +1.38), with fewer goals in every match.
- **The first version of the shot model closed two rungs in 11v11, and I corrected both.** The
  levels' finishing had been spaced by the old model's numbers, and the new model has one error
  where the old one had three.

| 11v11 rung | Before | First version of the model | After the correction |
|---|---|---|---|
| Legendary v World Class | 12-8-4, +0.71 | 7-10-7, -0.29 | 15-5-4, +0.83 |
| Semi-Pro v Amateur | 19-1-4, +1.62 | 10-8-6, +0.46 | 16-3-5, +0.83 |

  Each correction was chosen on 48 matches of that pairing (seeds 1-24, both sides at home), with
  the shot tracker counting each side's shots:

| Legendary v World Class, 48 matches | W-D-L | Goals a match (standard error) | Legendary: goals / shots | World Class: goals / shots |
|---|---|---|---|---|
| Error share 600, aim 64% (first version) | 20-18-10 | +0.25 (0.24) | 20% (49/245) | 21% (37/173) |
| Error share 450, aim 64% | 24-14-10 | +0.44 (0.19) | 26% (54/204) | 19% (33/175) |
| Error share 600, aim 72% | 23-13-12 | +0.54 (0.20) | 26% (58/219) | 21% (32/153) |
| **Error share 450, aim 72% (chosen)** | 23-17-8 | +0.62 (0.21) | 32% (67/209) | 20% (37/186) |

| Semi-Pro v Amateur, 48 matches | W-D-L | Goals a match (standard error) | Semi-Pro: goals / shots | Amateur: goals / shots |
|---|---|---|---|---|
| Amateur error share 1300 (first version) | 19-18-11 | +0.42 (0.24) | 20% (66/333) | 16% (46/291) |
| **Amateur error share 1500 (chosen)** | 26-12-10 | +0.62 (0.19) | 20% (67/332) | 12% (37/300) |
| Amateur error share 1700 | 24-16-8 | +0.69 (0.19) | 22% (66/305) | 11% (33/298) |

  Legendary took more shots than World Class but scored on no more of them, because it shoots
  under pressure more often (48% of its shots against 31%) and its error share had moved from
  half of World Class's to 0.71 of it. Semi-Pro made the better chances against Amateur (68% of
  the xG) but both finished alike. Amateur at 1700 put 22% of its shots on target; 1500 keeps it
  at 33%.

## A person's shot

The CPU-against-CPU tables cannot show the change to a person's shot, so it is pinned by tests:

- `shot_error_is_an_angle_with_the_match_data_spread` (`sim.rs`): 300 driven shots by a person
  with Shooting 84 from 14 m, aimed at the middle of the goal. The test requires the spread at
  the goal line to be 2.3-3.5 m (one standard deviation; real 3.7 m with blocks removed), the
  mean within 0.6 m of the aim, and 50-80% inside the posts (real 71%).
- `curled_shot_arrives_at_its_target_and_credit_follows_the_flight` (`sim.rs`): a curled shot
  with no error arrives at the point it was aimed at, and the on-target credit agrees with where
  the ball crossed the line.
- `keeper_leaves_a_shot_that_will_miss_the_frame` (`tests/goalkeeper_scenarios.rs`): a keeper
  saves a shot placed 0.5 m inside the post, leaves one going 0.9 m wide, and leaves one going
  over the bar. With the rule switched off the test fails on both leaves.
- The parity suite (`tests/human_cpu_parity.rs`, 7 tests) still passes: an auto-piloted shot and
  a CPU shot from the same spot go to the same corner.

A person keeps what was his already: the stick chooses the aim, the power bar chooses the
height (an overcharged bar is the only way a person skies a shot; the CPU's mis-hit roll is the
CPU's stand-in for that), finesse is 0.67 of the driven error, and manual aim 0.36.

## In the browser

A spectated CPU-against-CPU match at Professional on a fixed seed, five minutes, played in the
browser on each build (the event counts are the game's own match events; one match per cell, so
they show what a viewer sees and prove nothing about rates):

| One match | Shot events | The game called "off target" | Goals | Saves |
|---|---|---|---|---|
| 5v5 before | 23 | 6 | 5 | 13 |
| 5v5 after | 17 | 5 | 4 | 5 |
| 11v11 before | 5 | 1 | 3 | 1 |
| 11v11 after | 11 | 6 | 2 | 2 |

Frames from the final build are in `docs/shot-volume-and-accuracy/frames/`, with each match's
event list:

- `5v5-t9717-shot-wide-keeper-holds-p24.jpg` and `-p40.jpg`: a driven shot 24 and 40 ticks after
  the strike, passing about 2.7 m outside the post. The keeper is on his feet in his stance in
  both frames.
- `11v11-t5918-curled-over-the-bar-keeper-holds-p24.jpg`: a curled shot at 2.9 m high as it
  reaches the goal. The keeper is standing.
- `11v11-t7779-shot-wide-p24.jpg`: a driven shot heading well wide.

`capture_shots.cjs` in the same folder is the script that made them.

## Tests

`cargo test --workspace --release --no-fail-fast`: 27 suites, 212 passed, 0 failed, 5 ignored.
`cargo clippy --workspace --all-targets`: no errors. Host tests (`pytest`): 20 passed.

One existing test changed. `goal_and_goalkeeper_save_mechanics_work_in_5v5` took one shot from
18 m and required a save. That shot now heads 0.54 m outside the post and the keeper leaves it.
The test now takes up to 12 shots, picks the first one heading 1.0-2.5 m from the middle of the
goal and under 2 m high, and requires the keeper to save that one. With the keeper made to leave
every shot, the test fails.

## Not fixed

- **Both formats still score more than their targets.** At Professional, 5.71 goals a match in
  5v5 (target 2.0-3.0) and 2.58 in 11v11 (target 1.2-1.7). Shots now miss about as often as the
  research asks (31% and 25% against a 25-35% band), so what is left is the two things below.
- **The 11v11 keeper keeps out too few on-target shots**: 53% (71/133) against 65-75%, unchanged
  by this work. Where a shot lands decides it. Of the on-target foot shots in 11v11 (all levels,
  332 shots), 5% (5/103) scored when the struck ball was heading within 1 m of the middle of the
  goal, 36% (32/88) from 1-2 m, 80% (59/74) from 2-2.8 m and 84% (54/64) from 2.8-3.66 m: the
  keeper covers about 2 m either side and little beyond it. 5v5 has the same shape (4%, 24%, 57%,
  90%).
- **Shots on the frame arrive low.** 95% (317/332) of those on-target foot shots were heading
  under 0.8 m at the goal line. A shot either clears the bar or stays near the ground; few go
  into the top half of the goal. That is the launch-height model, which this change did not
  touch.
- **5v5 volume did not move**: 18.4 shots per team against 8-12. The shot decision was not
  touched. See "Decision for you".
- **The shot mix is not real football's.** 6-7% of foot shots come from 16.5-25 m against 33.9%,
  and 45% (128/287) come from inside 11 m in 11v11 against 23.5%. Before this change, 20.7% of
  11v11 possessions contained a shot against 11.5-13% in real football.
- **Shots from 6-11 m miss less than real ones**: 13% (13/103) in 11v11 and 21% (42/197) in 5v5
  against 33.1%.
- **Close-range shots are blocked more than real ones**: 24% (6/25) and 19% (6/31) inside 6 m
  against 8.5%, on small counts.
- **11v11 headers at goal are rare and do not score**: 19 of 306 shots (6%, real 16.5%), 0 of 19
  scored (real 10.7%).
- **49 fewer finesse shots in 11v11** (164 to 115) with the shot decision unchanged. I did not
  trace why.
- **Professional v Semi-Pro in 11v11 is not an established rung**: +0.29 goals a match (one
  standard error 0.28) over 24 matches, the same as before this work (+0.29, 0.34).
- **A person's error may feel large.** A Shooting 70 player now has about 19 degrees of error
  (one standard deviation) on a driven shot, the same as a CPU player of that rating at
  Professional. In the 5v5 save test, 12 driven shots by a person from 18 m crossed the goal line
  between 11.3 m to one side of the middle and 4.8 m to the other, and 6 of the 12 were inside
  the posts. That is what the research's angle gives, and no person has played it yet.

## Decision for you: the 5v5 targets

The research report says the 5v5 band this project has been using should be replaced, and I have
not replaced it without asking.

- **Goals and saves.** The current band (2.0-3.0 goals a match, keeper keeps out 70-80%) was
  taken from futsal, where the goal is 3 m wide. The sim's 5v5 goal is full size. Leagues that
  play small-sided football with large goals score more and save less; the report recommends
  1.5-2.5 goals per team (3.0-5.0 a match), a 60-70% save share and 45-55% on target. Against
  that band Professional 5v5 is now at 5.71 goals a match, 65% (252/389) kept out and 44%
  (389/885) on target: one row inside, one just under, goals still above.
- **Volume.** The report gives three defensible readings of "a 10-minute 5v5 match" and says the
  choice should be made deliberately: 4-6 shots per team (10 minutes of real play), 8-12 (the
  same compression as the 11v11 mode; the report's recommendation and the current band), or
  18-20 (a whole small-sided match in 10 minutes), which is where the sim is, at 18.4.

Which of the three volumes do you want 5v5 to play at, and do you accept the report's goal and
save band for a full-size goal? If the answer is 8-12 shots, the next piece of work is the shot
decision in 5v5.

## Reproduce

```sh
cd sim
cargo build --release -p psfc-replay --example shotctx
../docs/shot-volume-and-accuracy/sweep.sh target/release/examples/shotctx /tmp/after   # about 25 minutes on 4 cores
python3 ../docs/shot-volume-and-accuracy/make_tables.py ../docs/shot-volume-and-accuracy/before /tmp/after
cargo run --release -p psfc-replay -- analyze --preset ladder --seeds 12 --seed-base 1 --minutes 10 \
  --jobs 3 --json /tmp/ladder.json --md /tmp/ladder.md
```

`shotctx <5v5|11v11> <level, or home:away levels> <first seed> <last seed>` writes one row per
shot: where it was taken, the pressure on the shooter, the decision branch, where the struck ball
was heading (`pred_y_m`, `pred_z_m`) and what became of it. The before data was made with the same
tracker built against `4beb0ea`.
