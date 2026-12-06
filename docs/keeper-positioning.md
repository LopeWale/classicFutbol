# Keeper positioning: the rule, and what it did to play

Source for the rule: `reports/FIFA 10-12 keeper positioning.md`. This page is the measurement.
Every share below is printed with the count it is a share of. All matches are CPU against CPU,
10 minutes, the same seeds before and after. "Before" is commit `fca1118`.

## Result

The keeper now stands still when the shot is struck, and it did not change how many shots he
keeps out.

| Professional, 24 matches per format | 5v5 before | 5v5 after | 11v11 before | 11v11 after |
|---|---|---|---|---|
| Keeper under 1 m/s at a strike that had a wind-up | 65% (513/790) | 96% (725/753) | 30% (98/323) | 90% (304/337) |
| Keeper backing up faster than 1 m/s at the strike | 7% (63/879) | 2% (15/860) | 33% (123/377) | 4% (16/389) |
| Furthest off his line at a shot from 6-16.5 m | 5.66 m | 4.13 m | 8.03 m | 5.62 m |
| On-target shots kept out | 70% (368/527) | 70% (348/496) | 66% (143/216) | 62% (139/225) |
| Goals per match | 9.21 | 7.71 | 3.88 | 4.50 |

Across all five levels (72 matches per format, before and after) he kept out 70% (870/1238)
then 70% (879/1261) of on-target shots in 5v5, and 64% (332/519) then 62% (325/522) in 11v11.
Goals went from 482 to 466 in 5v5 and from 228 to 237 in 11v11. At Professional alone 5v5 fell
by 1.5 goals a match and 11v11 rose by 0.6; one standard error of those differences is 0.8 and
0.4, so neither is established and they point in opposite directions.

So this fixes what the keeper looks like (set for the shot, no backpedalling, no wandering 8 m
out) and leaves the score where it was. Both formats still score more than the targets
(1.2-1.7 goals a match in 11v11, 2.0-3.0 in 5v5); that comes from how many shots are taken
from 11-16.5 m and how many of them are on target, not from where the keeper stands (see
"Not fixed" below).

## The rule

One rule for every keeper and both formats; only the goal-area depth G comes from the pitch
(5.5 m in 11v11, 3.83 m in 5v5). Code: `gk_set_depth_mm`, `gk_set_target`,
`gk_one_v_one_intent`, `gk_shot_wind_up` in `sim/psfc-sim/src/ai.rs`.

1. **Across the goal:** on the bisector of the angle the ball makes with the two posts
   (unchanged).
2. **Set depth:** `clamp(0.38 x D, 1.0 m, 2.75 m)` for a ball D metres away, never nearer than
   1 m to the ball. With the ball beyond 25 m he steps up at the same rate, to 0.6 m inside the
   goal-area edge at most. That is 1.5 m for a ball 4 m out, 2.3 m at 6 m and 2.75 m from
   7.2 m to 25 m.
3. **Positioning attribute:** no longer moves the set depth (it was -0.5 to +1.5 m).
4. **Uncovered carrier inside the penalty area (one-on-one):** the cap on the same fraction
   rises from 2.75 m to G: `min(0.38 x D, G, D - 6 m)`, never less than the set depth. He stops
   advancing once the carrier is within 6 m and never backs up during the duel. The reading
   zone ends at the area edge (it reached 3.5 m beyond it), and the per-style caps of G plus
   25-50% of the rest of the box are gone.
5. **Shot wind-up:** from the tick the opposing carrier starts charging a shot within 31 m,
   the keeper's move intent is zero in every positional state. He brakes at the body's limit
   (about 0.4 m/s per tick), so from a jog he is still inside the median 13-tick wind-up.
6. **Dead ball:** a loose ball that comes to rest inside the 84-tick read stays a valid meeting
   point after it, for him and for the outfielders he is compared with. Without this, a keeper
   set 2.75 m out never fetched a ball that stopped 17 m from goal with nobody near it. In 48
   Professional matches it changed nothing (the shot logs are identical with and without it).

## The fraction was chosen by measurement, and the first choice was wrong

The report inferred one sixth of the ball's distance from coaching sources. Measured, that
keeper was set for the shot but too shallow close in: from 6-11 m he kept out 35% (36/104)
of on-target shots against 46% (47/102) before in 5v5, and 34% (24/71) against 44% (40/91) in
11v11. The same loss showed in every keeper state, so it is depth and not the one-on-one logic:
at that range the ball arrives inside his 13-tick reaction time, and the only thing that stops
it is how much of the goal his body already covers. From 11 m outward depth made no measurable
difference (pooled over both formats and the three 24-match variants, 76% of 1,459 on-target
shots against 76% of 455 before).

That is the same split the one-on-one study in the report found (the further-out "aggressive
set", 0.38 of the way, is better when the striker is close; the deeper set is better beyond
about 7 m), so the shipped rule uses 0.38 with the coached 2.75 m as the cap.

| Format | Set fraction (one-on-one fraction, hold gap) | Matches | Goals per match | On-target kept out | 6-11 m: mean depth | 6-11 m: kept out | 11-16.5 m: kept out |
|---|---|---|---|---|---|---|---|
| 5v5 | before the change | 24 | 9.21 | 70% (368/527) | 2.94 m | 46% (47/102) | 75% (268/357) |
| 5v5 | 0.167 (0.38, 6 m) | 24 | 8.71 | 69% (354/516) | 1.89 m | 35% (36/104) | 78% (285/365) |
| 5v5 | 0.22 (0.38, 6 m) | 12 | 8.00 | 75% (198/265) | 2.24 m | 41% (19/46) | 84% (159/190) |
| 5v5 | 0.25 (0.38, 6 m) | 12 | 9.75 | 69% (196/286) | 2.38 m | 32% (13/41) | 74% (153/208) |
| 5v5 | 0.38 (0.38, 6 m): shipped | 24 | 7.71 | 70% (348/496) | 2.44 m | 42% (35/84) | 75% (264/351) |
| 5v5 | 0.38 (0.50, 3.5 m) | 24 | 8.25 | 70% (368/524) | 2.47 m | 35% (32/91) | 77% (290/376) |
| 11v11 | before the change | 24 | 3.88 | 66% (143/216) | 3.77 m | 44% (40/91) | 81% (79/98) |
| 11v11 | 0.167 (0.38, 6 m) | 24 | 3.92 | 59% (109/185) | 2.44 m | 34% (24/71) | 74% (75/101) |
| 11v11 | 0.22 (0.38, 6 m) | 12 | 4.25 | 61% (61/100) | 2.51 m | 36% (9/25) | 66% (42/64) |
| 11v11 | 0.25 (0.38, 6 m) | 12 | 4.17 | 52% (44/85) | 2.77 m | 20% (5/25) | 65% (35/54) |
| 11v11 | 0.38 (0.38, 6 m): shipped | 24 | 4.50 | 62% (139/225) | 3.05 m | 45% (33/73) | 72% (87/121) |
| 11v11 | 0.38 (0.50, 3.5 m) | 24 | 4.08 | 63% (146/230) | 3.24 m | 48% (30/63) | 70% (101/145) |

The 12-match rows are too small to rank on their own. A deeper one-on-one (half the distance,
holding 3.5 m off) was no better than the shipped one.

## Before and after by shot distance

The keeper is read one tick before the ball leaves the boot.

### 5v5

| | Before | After |
|---|---|---|
| Shots per match | 36.6 | 35.8 |
| On target per match | 22.0 | 20.7 |
| Goals per match (from shots) | 9.21 | 7.71 |
| On-target shots kept out | 70% (368/527) | 70% (348/496) |
| Keeper under 1 m/s at a strike that had a wind-up | 65% (513/790) | 96% (725/753) |
| Keeper retreating faster than 1 m/s at the strike | 7% (63/879) | 2% (15/860) |
| 6-11 m: mean depth | 2.94 m | 2.44 m |
| 6-11 m: deepest | 5.66 m | 4.13 m |
| 6-11 m: keeper moving faster than 1 m/s | 64% (142/222) | 33% (70/214) |
| 6-11 m: on-target shots kept out | 46% (47/102) | 42% (35/84) |
| 6-11 m: goals per shot | 0.29 | 0.26 |
| 11-16.5 m: mean depth | 3.20 m | 2.79 m |
| 11-16.5 m: deepest | 5.37 m | 3.31 m |
| 11-16.5 m: keeper moving faster than 1 m/s | 33% (184/551) | 7% (41/548) |
| 11-16.5 m: on-target shots kept out | 75% (268/357) | 75% (264/351) |
| 11-16.5 m: goals per shot | 0.25 | 0.21 |
| 16.5-25 m: mean depth | 3.15 m | 2.96 m |
| 16.5-25 m: deepest | 3.27 m | 3.28 m |
| 16.5-25 m: keeper moving faster than 1 m/s | 5% (4/79) | 0% (0/75) |
| 16.5-25 m: on-target shots kept out | 90% (45/50) | 95% (41/43) |
| 16.5-25 m: goals per shot | 0.09 | 0.04 |
| Inside 6 m: on-target shots kept out | 44% (8/18) | 44% (8/18) |

### 11v11

| | Before | After |
|---|---|---|
| Shots per match | 15.7 | 16.2 |
| On target per match | 9.0 | 9.4 |
| Goals per match (from shots) | 3.88 | 4.50 |
| On-target shots kept out | 66% (143/216) | 62% (139/225) |
| Keeper under 1 m/s at a strike that had a wind-up | 30% (98/323) | 90% (304/337) |
| Keeper retreating faster than 1 m/s at the strike | 33% (123/377) | 4% (16/389) |
| 6-11 m: mean depth | 3.77 m | 3.05 m |
| 6-11 m: deepest | 7.90 m | 5.62 m |
| 6-11 m: keeper moving faster than 1 m/s | 82% (105/128) | 14% (17/121) |
| 6-11 m: on-target shots kept out | 44% (40/91) | 45% (33/73) |
| 6-11 m: goals per shot | 0.47 | 0.38 |
| 11-16.5 m: mean depth | 3.47 m | 2.72 m |
| 11-16.5 m: deepest | 8.03 m | 5.57 m |
| 11-16.5 m: keeper moving faster than 1 m/s | 67% (141/210) | 20% (44/224) |
| 11-16.5 m: on-target shots kept out | 81% (79/98) | 72% (87/121) |
| 11-16.5 m: goals per shot | 0.14 | 0.22 |
| 16.5-25 m: mean depth | 4.38 m | 2.91 m |
| 16.5-25 m: deepest | 7.42 m | 3.55 m |
| 16.5-25 m: keeper moving faster than 1 m/s | 57% (16/28) | 10% (2/21) |
| 16.5-25 m: on-target shots kept out | 95% (19/20) | 100% (10/10) |
| 16.5-25 m: goals per shot | 0.04 | 0.05 |
| Inside 6 m: on-target shots kept out | 71% (5/7) | 43% (9/21) |

Two 11v11 rows lean the wrong way and are too small to call: on-target shots from 11-16.5 m
kept out 72% (87/121) against 81% (79/98), and from inside 6 m 43% (9/21) against 71% (5/7).
In 5v5 the same rows are 75% against 75% and 44% against 44%.

## Every level

| Format | Level | Matches | Goals per match, before | after | On-target kept out, before | after | Keeper moving at the strike (shots inside 16.5 m), before | after |
|---|---|---|---|---|---|---|---|---|
| 5v5 | amateur | 12 | 2.33 | 3.50 | 84% (113/134) | 80% (140/175) | 41% (99/240) | 13% (36/271) |
| 5v5 | semi_pro | 12 | 4.33 | 4.17 | 76% (119/157) | 77% (115/149) | 45% (128/286) | 19% (50/270) |
| 5v5 | professional | 24 | 9.21 | 7.71 | 70% (368/527) | 70% (348/496) | 43% (346/800) | 15% (114/785) |
| 5v5 | world_class | 12 | 7.08 | 6.83 | 67% (130/194) | 69% (148/213) | 61% (176/287) | 14% (45/318) |
| 5v5 | legendary | 12 | 8.00 | 8.92 | 62% (140/226) | 56% (128/228) | 60% (167/280) | 18% (57/310) |
| 11v11 | amateur | 12 | 2.08 | 1.92 | 70% (46/66) | 77% (60/78) | 70% (100/142) | 29% (45/157) |
| 11v11 | semi_pro | 12 | 3.33 | 2.92 | 59% (51/86) | 56% (37/66) | 66% (105/160) | 26% (35/134) |
| 11v11 | professional | 24 | 3.88 | 4.50 | 66% (143/216) | 62% (139/225) | 73% (254/348) | 17% (64/368) |
| 11v11 | world_class | 12 | 2.25 | 3.17 | 67% (42/63) | 59% (45/76) | 78% (105/134) | 28% (35/124) |
| 11v11 | legendary | 12 | 3.58 | 2.75 | 57% (50/88) | 57% (44/77) | 81% (105/129) | 25% (26/105) |

## Open play

Ticks in open play with the ball loose or the opponent's, by the ball's distance from his goal
and his decision state. "race" is a sweep, a collect or a cross claim: he comes out for the ball
as often as before (5v5 5,009 ticks then 6,215; 11v11 3,228 then 3,111 over 24 matches, summed
over every ball distance).

| Format | Ball distance | State | Ticks, before | after | Mean depth, before | after | Deepest, before | after | Share of ticks moving faster than 1 m/s, before | after |
|---|---|---|---|---|---|---|---|---|---|---|
| 5v5 | 6-11 m | set | 23398 | 24823 | 2.46 m | 2.46 m | 5.22 m | 4.35 m | 75% | 72% |
| 5v5 | 6-11 m | one_v_one | 3143 | 3224 | 3.72 m | 2.89 m | 5.76 m | 4.17 m | 88% | 62% |
| 5v5 | 6-11 m | recover | 6524 | 5092 | 3.71 m | 3.30 m | 9.68 m | 8.05 m | 70% | 71% |
| 5v5 | 6-11 m | race | 1635 | 1990 | 2.87 m | 2.58 m | 8.36 m | 7.22 m | 56% | 61% |
| 5v5 | 11-16.5 m | set | 133543 | 139847 | 2.96 m | 2.64 m | 5.33 m | 4.22 m | 49% | 43% |
| 5v5 | 11-16.5 m | one_v_one | 6218 | 1911 | 3.40 m | 2.54 m | 5.38 m | 4.10 m | 93% | 80% |
| 5v5 | 11-16.5 m | recover | 2371 | 1135 | 3.43 m | 2.62 m | 5.68 m | 4.82 m | 78% | 87% |
| 5v5 | 11-16.5 m | race | 74 | 145 | 2.64 m | 2.74 m | 3.24 m | 4.60 m | 43% | 62% |
| 5v5 | 16.5-25 m | set | 274217 | 274504 | 3.00 m | 2.69 m | 5.30 m | 3.62 m | 30% | 29% |
| 5v5 | 16.5-25 m | one_v_one | 350 | 17 | 2.71 m | 2.18 m | 3.30 m | 2.28 m | 88% | 88% |
| 5v5 | 16.5-25 m | recover | 1425 | 1003 | 2.15 m | 1.99 m | 4.76 m | 3.55 m | 79% | 80% |
| 5v5 | 16.5-25 m | race | 35 | 59 | 1.65 m | 1.65 m | 1.65 m | 1.65 m | 0% | 0% |
| 5v5 | 25-40 m | set | 410380 | 405285 | 3.13 m | 3.03 m | 3.72 m | 3.72 m | 18% | 19% |
| 5v5 | 25-40 m | recover | 514 | 337 | 2.24 m | 2.23 m | 3.18 m | 2.55 m | 74% | 71% |
| 5v5 | 25-40 m | race | 92 | 91 | 2.55 m | 2.55 m | 2.55 m | 2.55 m | 0% | 0% |
| 11v11 | 6-11 m | set | 9364 | 10957 | 2.32 m | 2.36 m | 5.13 m | 5.05 m | 78% | 71% |
| 11v11 | 6-11 m | one_v_one | 1645 | 1782 | 4.45 m | 3.52 m | 8.11 m | 5.62 m | 97% | 64% |
| 11v11 | 6-11 m | recover | 3890 | 2266 | 4.45 m | 3.63 m | 10.05 m | 8.89 m | 80% | 80% |
| 11v11 | 6-11 m | race | 1448 | 1123 | 2.59 m | 2.23 m | 8.78 m | 7.98 m | 90% | 89% |
| 11v11 | 11-16.5 m | set | 38305 | 40187 | 3.12 m | 2.60 m | 6.10 m | 5.23 m | 74% | 50% |
| 11v11 | 11-16.5 m | one_v_one | 4302 | 3453 | 5.43 m | 3.33 m | 8.25 m | 5.74 m | 90% | 82% |
| 11v11 | 11-16.5 m | recover | 5106 | 1169 | 5.33 m | 3.97 m | 8.18 m | 8.38 m | 88% | 85% |
| 11v11 | 11-16.5 m | race | 236 | 257 | 2.56 m | 2.99 m | 7.24 m | 6.55 m | 94% | 95% |
| 11v11 | 16.5-25 m | set | 89927 | 95519 | 3.92 m | 2.63 m | 6.35 m | 4.73 m | 58% | 46% |
| 11v11 | 16.5-25 m | one_v_one | 5725 | 1329 | 4.90 m | 2.76 m | 7.48 m | 4.57 m | 94% | 88% |
| 11v11 | 16.5-25 m | recover | 2652 | 381 | 4.53 m | 3.14 m | 7.99 m | 5.69 m | 89% | 75% |
| 11v11 | 16.5-25 m | race | 29 | 45 | 2.36 m | 1.95 m | 3.26 m | 2.62 m | 86% | 89% |
| 11v11 | 25-40 m | set | 224526 | 226712 | 4.49 m | 4.20 m | 5.36 m | 5.37 m | 30% | 43% |
| 11v11 | 25-40 m | one_v_one | 132 | - | 3.95 m | - m | 4.61 m | - m | 80% | - |
| 11v11 | 25-40 m | recover | 447 | 326 | 2.94 m | 1.88 m | 7.22 m | 3.62 m | 75% | 77% |
| 11v11 | 25-40 m | race | 14 | 38 | 1.65 m | 1.65 m | 1.66 m | 1.66 m | 0% | 0% |

He still moves on about 70% of ticks with the ball 6-11 m out in the set state. That is the
bisector moving as the ball is carried or passed across the box, not depth: the wind-up rule is
what stops him for the shot.

## In the browser

Spectated CPU-against-CPU matches (Professional, 4 minutes, the same seed on the old and the new
build), stepping to every stretch where an opponent held the ball 9-16 m from a goal for 45 ticks
and logging the keeper every 15 ticks. Found: 2 stretches before and 4 after in 5v5, 2 before
and 1 after in 11v11.

- The first 5v5 stretch is the same moment on both builds (tick 418, before play diverges): the
  keeper is 3.05 m off his line before and 2.56 m after
  (`frames/5v5-t418-before.jpg`, `frames/5v5-t418-after.jpg`).
- Before, 5v5, ticks 11748-11823: as the carrier comes from 16 m to 7.5 m the keeper goes from
  3.23 m to 5.36 m, out of his 3.83 m goal area and onto the carrier
  (`frames/5v5-t11823-before-one-on-one.jpg`).
- After, 5v5, the three later stretches: he stays between 2.40 m and 3.05 m while the carrier
  comes from 16 m to 7 m.
- 11v11: 2.64-4.13 m before, 2.46-3.52 m after.

Six stretches a build is a look, not a measurement; the tables above are the measurement.

## Not fixed

- **Scoring is still too high.** 11v11 is at 3.9-4.5 goals a match at Professional against a
  target of 1.2-1.7, and 5v5 at 7.7-9.2 against 2.0-3.0. In 5v5 about 23 shots a match come
  from 11-16.5 m, 64% of them on target, at 0.21 goals a shot. That is shot volume and accuracy.
- **Long shots are nearly always saved:** 95% (41/43) from 16.5-25 m in 5v5.
- **First-time strikes and headers** give no wind-up, so the keeper is under 1 m/s for only 20%
  (21/107, 5v5) and 37% (19/52, 11v11) of those.
- **Chips and square passes** against a keeper holding his ground were not measured: the CPU
  rarely plays either.

## Reproduce

```
cd sim
SHOTS_OUT=shots.csv cargo run --release -p psfc-replay --example gkposdiag -- 11v11 professional 1 24 > open-play.csv
python3 ../docs/keeper-positioning/make_tables.py       # the tables on this page
python3 ../docs/keeper-positioning/compare_runs.py 24 before=<file> after=<file>
python3 ../docs/keeper-positioning/summarise_shots.py <file>
```

Data: `docs/keeper-positioning/` (`before-*`, `after-*`, and `sweep/` for the variants). The
before files replace the ones first committed at `fca1118`, which read the keeper on the strike
tick, when he is already in his shot state.
