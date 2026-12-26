# CPU difficulty levels

The CPU now plays FIFA 10-12's five levels, Amateur, Semi-Pro, Professional, World Class and
Legendary, and each one plays differently in a CPU-versus-CPU match, which is how the person tests.
Before this change the code had three sets of values, Semi-Pro played exactly like Amateur and
Legendary exactly like World Class, and the ladder was upside down: in 5v5 the old Easy beat the
old Hard 61-25 over six matches, because the lower level shot only from close range against a
keeper whose extra reaction ticks let almost everything in. Now a higher level beats the level
below it, Legendary beats Amateur clearly, and in an equal-level match the level shows in how the
match is played (tackles won, closing down after a turnover, where the shots come from, how many
of them are on target and how many the keeper saves), not in the scoreline, which FIFA's levels
cancel when both sides use the same one.

Code: `LevelProfile` and `LEVEL_PROFILES` in `sim/psfc-sim/src/ai.rs` (one row per level, indexed by
`CpuDifficulty::level()`), the shot gate `shot_quality_pm`, and three CPU-only execution-error
hooks in `execute_kick` and the first touch (`sim.rs`). Research: `reports/Football laws and FIFA
engine design.md` rows 6, 7, 13 and 14 and `research_notes/Football laws and FIFA engine design/`
(`fifa_controls_and_difficulty.md` Key Questions 4 and 6, `fifa_engine_ai_and_player_model.md`).

## Reading passes from behind in 5v5

Starting with gameplay version `0.1.9-5v5`, a defender waits before leaving shape for a new interception when the ball is more than 1.5 m away and over 120 degrees from their facing direction. The wait runs from pass release and ends early if the defender turns toward the ball. It ranges from 3 to 14 simulation ticks (50 to 233 ms), using the team's counterpress reaction setting and the player's Reactions rating. These are game tuning values. A defender already pursuing the ball can continue, and a human can intervene immediately.

When a teammate is already going for a loose ball, the replacement must have a clear arrival advantage and reach it at least as early as the nearest opponent. A newly released pass can still trigger an immediate handoff if the previous player has lost the race. During teammate contain, a third defender inside the 2.5 m challenge area moves out before taking up a new marking position.

## How FIFA scales difficulty

- Five levels in FIFA 10-12, chosen per match and fixed during it ([PlayStationTrophies, FIFA 12](https://www.playstationtrophies.org/forum/topic/116447-please-can-you-help-a-fifa-12-complete-beginner)).
- Difficulty scales the CPU's decisions, reactions and marking, never attributes or physics. EA
  calls the CPU AI "the virtual user controlling the team you're playing against" ([EA FC 26
  November update](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-feedback-update-november)).
- The only quantified per-level table (FIFPlay, FIFA 19 onward, not EA-attributed) gives four CPU
  qualities ([FIFPlay](https://www.fifplay.com/fifa-19-difficulty-levels)):

| Level | Attacking intelligence | GK and defending intelligence | Reaction speed | Marking and space |
|---|---:|---:|---:|---:|
| Amateur | 20% | 20% | 40% | 30% |
| Semi-Pro | 40% | 40% | 50% | 50% |
| Professional | 50% | 50% | 70% | 60% |
| World Class | 75% | 75% | 80% | 80% |
| Legendary | 90% | 90% | 90% | 90% |

- FIFA 12 players: "Semi-Pro to Pro is the biggest jump. The CPU starts to intercept, accurately man
  mark, play inventive passes and close down far more on Pro", then from World Class "a small
  increase in CPU interceptions, tighter marking and an increase in ... the 'punishment rate'"; on
  Semi-Pro "the computer ... leaves them walking about"; after Pro "the pass/tackle/shot %s
  increase" ([GameFAQs](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60648358)).
- The leaked FIFA 18 PC `locale.ini` keeps the CPU's difficulty in a `[CPUAI]` block with per-side
  `HOME_DIFFICULTY`, `AWAY_DIFFICULTY` and offence and defence splits, and a `[PROFILE_DIFFICULTY]`
  block whose three attributes are `DifficultyAttribute_Attack`, `_Reaction` and `_Marking` with
  seven per-level values (the values in the published file are a modder's; [FIFA18-GPMOD locale.ini](https://github.com/AlasterX/FIFA18-GPMOD/blob/master/locale.ini.example)).

## The profile

`LEVEL_PROFILES` places every knob on one of FIFPlay's axes. Professional keeps the old Normal
values and World Class the old Hard values (a unit test pins them). Semi-Pro, Amateur and Legendary
sit where their axis value puts them on the line through those two, so on the reaction axis
(40, 50, 70, 80, 90) Semi-Pro to Professional is the biggest step, as FIFA 12 players describe,
and Legendary is one step past World Class. Where a straight line runs past what a body or a 30 Hz
AI can do, the value is clamped and the code says so (Legendary's decision interval is 2 ticks,
FIFA's 30 Hz AI tick from the FIFA 16 `product.ini`; Legendary's contain distance is 0.70 m, body
contact). Values that are not on the line (the keeper's extra latency at the bottom two levels,
Amateur's pass safety, and every knob new this round) were set by measurement; the last section
lists them.
Each player's own attributes still scale his part: Reactions scales the carrier's decision
interval (0.85x at 99, 1.15x at 40), Vision scales how often he sees the inventive options (1.2
percentage points per point), Shooting scales his error, and shooters of 80 or more accept longer
chances (FIFA's Long Shot Taker trait).

| knob | Amateur | Semi-Pro | Professional | World Class | Legendary |
|---|---:|---:|---:|---:|---:|
| `decision_cadence` | 21 | 17 | 9 | 5 | 2 |
| `urgent_press` | false | false | true | true | true |
| `cp_react_ticks` | 18 | 15 | 9 | 6 | 3 |
| `shape_react_pm` | 110 | 134 | 230 | 360 | 500 |
| `gk_react_extra_ticks` | 2 | 1 | 0 | 0 | 0 |
| `pass_safety_ticks` | -2 | 1 | 4 | 5 | 6 |
| `pass_read_err_ticks` | 10 | 6 | 2 | 0 | 0 |
| `pass_safety_weight` | 54 | 118 | 150 | 230 | 278 |
| `see_options_pm` | 250 | 600 | 950 | 1000 | 1000 |
| `driven_and_skills` | false | false | false | true | true |
| `finesse_shot` | false | true | true | true | true |
| `chip_shot` | false | false | false | true | true |
| `shot_min_quality_pm` | 60 | 75 | 90 | 90 | 90 |
| `shot_take_at_gate_pm` | 250 | 200 | 200 | 200 | 200 |
| `shot_sure_quality_pm` | 300 | 300 | 200 | 190 | 180 |
| `shot_reads_alternatives` | false | true | true | true | true |
| `shot_reads_blockers` | false | true | true | true | true |
| `shot_aim_pm` | 440 | 470 | 500 | 570 | 720 |
| `run_cadence_mult` | 3 | 2 | 1 | 1 | 1 |
| `sprint_carry_space_mm` | 8000 | 6400 | 5600 | 3600 | 2400 |
| `sprint_carry_clear_mm` | 3760 | 3120 | 2800 | 2000 | 1520 |
| `contain_mm` | 1310 | 1116 | 1020 | 780 | 700 |
| `sprint_close_mm` | 3270 | 2790 | 2550 | 1950 | 1590 |
| `presser_gap_adj_mm` | 120 | 40 | 0 | -100 | -160 |
| `tackle_cadence` | 30 | 23 | 20 | 12 | 7 |
| `tackle_reach_mm` | 1004 | 1068 | 1100 | 1180 | 1228 |
| `tackle_window_mm` | 0 | 450 | 520 | 580 | 620 |
| `shape_err_pm` | 1700 | 1180 | 1000 | 550 | 140 |
| `intercept_contest_ticks` | 6 | 10 | 18 | 24 | 26 |
| `lane_block_leash_mm` | 2400 | 2800 | 3000 | 3650 | 3800 |
| `gk_claim_base` | 8 | 7 | 6 | 4 | 3 |
| `gk_sweep_base` | 11 | 10 | 9 | 7 | 6 |
| `gk_judgement_err_ticks` | 4 | 3 | 2 | 0 | 0 |
| `mark_hold` | 40 | 32 | 28 | 20 | 16 |
| `mark_margin` | 11 | 9 | 8 | 6 | 5 |
| `mark_dist_mm` | 1725 | 1475 | 1350 | 1100 | 975 |
| `mark_pull_pm` | -150 | -50 | 0 | 100 | 150 |
| `teammate_contain_zone_pm` (of the half-length, any pitch) | 0 | 0 | 0 | 667 | 1000 |
| `shot_sky_pm` | 230 | 210 | 190 | 165 | 160 |
| `shot_err_pm` | 1500 | 1150 | 1000 | 850 | 450 |
| `pass_err_pm` | 2500 | 2200 | 1000 | 750 | 500 |
| `pass_pace_err_pm` | 250 | 210 | 120 | 90 | 60 |
| `charge_err_units` | 4 | 3 | 2 | 1 | 0 |
| `touch_adj_mm_s` | 0 | 0 | 0 | 0 | 0 |

One-model retune (`docs/one-player-model.md`). Once the cover and second man stopped running
through the 2.5 m engager radius on their way goal-side (the recovery line), World Class and
Legendary no longer won the ball by putting three men on the carrier. Their edge was restored on
the axes a level is meant to differ on. Legendary got lower positioning error (`shape_err_pm`
280 → 140) and lower execution error (shot 580 → 480, pass 600 → 500, pace 70 → 60, sky 200 → 170).
World Class got a quicker interception read (`intercept_contest_ticks` 22 → 24) and a longer
lane-block leash (3.5 → 3.65 m). Semi-Pro's shot and pass error rose (1300 → 1400, 1700 → 1900),
and so did Amateur's positioning error (1540 → 1700). After that, every level beats the one below
it on goal difference in both formats, on seeds 1-3 and 4-6. Professional is the human side's
reference and is unchanged, as are the World Class values the old Hard level fixed.

Shot-volume retune (`docs/shot-volume-fix.md`). Patience is now a decision per chance: after the
virtual user passes up a chance, its team takes only a sure chance for 16 decision beats or until
the ball has gone back out of range (`SHOT_PATIENCE_BEATS`, `MatchState::shot_patience`). With
that, the take rate and gate no longer need to fall with the level to hold volume down: take 250
at Amateur and 200 above (was 300 / 250 / 200 / 180 / 160), gate 90 at World Class and Legendary
(was 105 / 120), sure chance 280 at the top (was 340 / 360). World Class and Legendary finish
closer to Professional and better through placement: shot error 800 / 600 (was 750 / 480), mis-hit
260 / 250 (was 250 / 170), aim 870 / 900 (was 810 / 830). Amateur, Semi-Pro and Professional aim
680 / 720 / 800 (was 700 / 740 / 780) and Semi-Pro's shot error is 1450 (was 1400). Headers carry
the level's shot error relative to Professional (`ai::header_error_pm`). AI teammates already on
the carrier challenge him in their own third (`ai::ai_teammate_challenge`). The same values play
both formats.

Shot error model (`docs/shot-volume-and-accuracy.md`). Shot error is now an error of direction
that every kick carries, a person's included: about 11.5 degrees (one standard deviation) for a
Shooting 84 driven shot, so the miss grows with the range. `shot_err_pm` is the level's share of
that error and nothing else (1000 at Professional, the same as a person; the old 9x CPU base and
its distance factor are gone): 1500 / 1150 / 1000 / 850 / 450. With an error that wide, an aim
near the post only sends more shots wide, so the levels aim at 44% / 47% / 50% / 57% / 72% of the
way to the post (was 68% to 90%). Legendary's share is about half of World Class's, as it was
before, and its aim the widest: at 600 and 64% it out-shot World Class in 11v11 but scored on no
more of its shots (20% against 21% over 48 matches) and the top rung closed; at 450 and 72% it
scores on 32% against 20%. Amateur's share is 1500 for the same reason at the other end: at 1300
it scored on 16% of its shots against Semi-Pro's 20% and Semi-Pro won 19, drew 18 and lost 11 of
48 matches of 11v11 (+0.42 goals a match, standard error 0.24); at 1500 Amateur scores on 12% and
Semi-Pro wins 26, draws 12 and loses 10 (+0.62, standard error 0.19). `shot_sky_pm` is the share at 14 m and scales with the range (half
inside 7 m, double at 28 m).

The keeper leaves a shot that will miss (`GK_LEAVE_MARGIN_MM`, the same at every level and for
both sides): once he has reacted he reads the ball's flight to his goal line and, when it will
pass more than 0.5 m outside a post or over the bar, he holds his stance instead of diving at it.

Ladder fix (`docs/shot-volume-fix.md`, step 5). Two steps had thinned on seeds 1-12: 5v5 Legendary
v World Class and 11v11 Professional v Semi-Pro. Legendary's gate went to 100 (World Class 90):
with the same take rate and a 2-tick decision interval it had been re-taking marginal chances
2.5 times as often as World Class. Semi-Pro's pass error went to 2200 (was 1900), its pace error
to 210 (was 180) and its first touch to -5500 mm/s (was -4000), toward Amateur: FIFA 12 players
call Semi-Pro to Professional "the biggest jump". Professional and World Class are unchanged.

Passing and shooting fix (`docs/passing-and-shooting.md`). The good chance, always taken, is an
open chance from about 12-13 m: 200 / 190 / 180 from Professional to Legendary (was 320 / 280 /
280, a near-certain chance inside about 8.5 m, so the top levels carried the ball on until they
lost it). Legendary's gate is World Class's 90 again (was 100, from the ladder fix) and its shot
error 400 (was 600): once both levels received passes cleanly, finishing was what put Legendary
ahead of World Class. A pressed carrier with no pass shoots instead of dribbling into the tackle, a
level that reads blockers still shoots a good chance through traffic, and a shooter tries a long
shot from 16-22 m with a chance set by his Shooting.

FIFA 10-12 passing (`docs/passing-and-shooting.md`, "FIFA 10-12 passing"). Amateur's and
Semi-Pro's first-touch penalty (`touch_adj_mm_s` -7000 and -5500 mm/s) is gone: no FIFA 10-12
source gives a level-dependent trap error. The CPU plays no driven ground pass at any level (it was
World Class and Legendary's, `driven_and_skills`): the driven ground pass first appears in FIFA 16.

What the knobs do:

- **Reaction speed.** `decision_cadence`: ticks between the on-ball CPU's pass, shot and cross
  decisions. `urgent_press`: from Professional the CPU decides at once when tightly pressed.
  `cp_react_ticks`: ticks before the press-or-fall-back decision after a turnover.
  `shape_react_pm`: how fast the team shape follows the ball. `gk_react_extra_ticks`: keeper shot
  latency added on top of the keeper's own reaction, 11-15 ticks from his Goalkeeping
  (`ai::gk_reaction_ticks`, `docs/goalkeeper-reach.md`; no level makes a keeper faster than that).
- **Attacking intelligence.** `pass_safety_ticks` and `pass_read_err_ticks`: the interceptor margin
  a pass must clear, and how far a low level misreads it. `see_options_pm`: how often the carrier
  sees a through ball, switch, cross or cutback (FIFA 12: "Players with high vision will see
  opportunities for through balls that others won't"); Amateur no longer has these switched off,
  it just sees them rarely. `driven_and_skills` (taught skill moves; the CPU plays no driven ground
  pass at any level, FIFA 10-12 had none), `finesse_shot`, `chip_shot`: repertoire.
  `run_cadence_mult`: Amateur's runners make one run in three of their chances (FIFA 12 Run
  Frequency slider). The shot gate is below.
- **Defending intelligence.** Contain distance, sprint-to-jockey switch, presser gap, line-stepping
  error, tackle cadence and reach. `tackle_window_mm`: from Semi-Pro the CPU defender commits to a
  tackle when the ball, four ticks ahead, will sit at his boot and he faces it ("at the first sign
  of a bad touch ... move in for the ball", FIFA 11 manual; teammate contain tackles "only ... when
  the opportunity is right", FIFA 12 manual); Amateur only lunges at the man on a timer. Contain
  is for a dribbler: against a carrier standing on the ball (slower than 0.8 m/s, not a keeper
  holding it) the presser lets go of jockey and contain and steps in to 0.55 m goal-side of the
  ball, where his boot is at the ball and the tackle timing fires (`cpu_engage_move`,
  `STILL_CARRIER_MM_S`). Before this he held the contain distance, 1.55 m off the ball and out of
  tackle reach, and a human who stood still on the ball kept it for the rest of the match
  (`tests/avoidance.rs`, seed 7, from 0:17 to full time).
  `intercept_contest_ticks`: how readily a defender steps in to cut out an opponent's pass in
  flight ("the computer actually starts to move players to intercept for Pro, whereas leaves them
  walking about for Semi"). `lane_block_leash_mm`: how far a zonal holder steps into a passing
  lane. Keeper claim and sweep margins and loose-ball judgement error.
  `teammate_contain_zone_pm`: from World Class the CPU's virtual user presses Teammate Contain
  (the second man on the carrier) while its controlled player engages a carrier this close to its
  own goal (permille of half the pitch length; World Class its own third, Legendary its own half;
  two thirds of that on the 5v5 pitch, `RUSH_CONTAIN_ZONE_PM`). See "The top of the ladder" below.
- **Marking and space.** `mark_hold`, `mark_margin`: how long a mark or presser is held.
  `mark_dist_mm`, `mark_pull_pm`: how tight the marker stands and how hard he follows his man away
  from the zone (FIFA 12 Marking slider: "how tightly the defenders mark their opponents").
- **Execution** (CPU side only; a human's kicks carry his own stick, power bar and assistance
  error, and the same attribute-based shot error a Professional CPU's carry). `shot_err_pm`: the
  level's share of the attribute-based shot error (an error of direction, about 11.5 degrees for a
  Shooting 84 driven shot; 1000 at Professional and for a person,
  `docs/shot-volume-and-accuracy.md`). `shot_sky_pm`: the chance a CPU shot from 14 m is mis-hit over the bar, scaled
  with the range (a pad user's high misses come from his power bar). `pass_err_pm` (on a base of 5x, `CPU_PASS_ERR_BASE_PM`) and
  `pass_pace_err_pm`: lateral and pace error on CPU passes ("too much button and you'll over hit.
  Too little button and the pass will fall short", Rutter, FIFA 11). `charge_err_units`: power-bar
  timing error on the CPU's charge (EA FC 26: "the CPU now powers up shots and passes the same way
  human players do"). `touch_adj_mm_s`: a first-touch adjustment, 0 at every level. FIFA 10-12
  had no trap error that depended on difficulty ("There was no downside last year to controlling
  the ball. There were no errors", EA's McHardy on FIFA 12); the First Touch Control Error slider
  first appears in FIFA 13. A low level shows in its decisions and its reading of the pass race
  (`intercept_contest_ticks`, `pass_read_err_ticks`), not in a ball that bounces off its players.

## The human side's AI teammates and keeper

They play one fixed level, Professional, whatever level the CPU opponent is set to
(`HUMAN_SIDE_AI_LEVEL`). The evidence:

- FIFA's difficulty is the opponent's: "Based on your skill, set the difficulty level of your
  opponent" ([FIFA Game News, FIFA 20 settings](https://www.fifagamenews.com/fifa-20-game-settings-guide));
  EA's own setting text for Player Based Difficulty is "Star players on the CPU's AI team having
  enhanced intelligence" ([EA, FIFA 22 game settings](https://www.ea.com/able/resources/fifa/fifa-22/ps5/game-settings)),
  and the FIFA 18 config keeps difficulty under `[CPUAI]`.
- EA tunes the user's "AI teammates" separately from the "CPU controlled players on the opposing
  team": FIFA 21 TU6 reduced "the distance that AI teammates can reach when attempting to block
  the ball ... this change does not affect CPU controlled players on the opposing team when
  playing single player matches" ([EA, FIFA 21 TU6](https://www.ea.com/news/fifa-21-pitch-notes-title-update-6));
  FC 26 reduced "how tightly AI defenders will mark pass receivers" because "user controlled
  players could sometimes sit back on defense and let AI teammates do the hard work" ([EA FC 26
  November update](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-feedback-update-november)).
- The user's AI teammates and keepers also play online, where there is no difficulty at all, so
  their behaviour has a level-independent setting.
- The opposite claim, that a higher level makes your own teammates worse, appears only in forum
  posts (FIFA 13-FC 25, for example [GameFAQs FIFA 14](https://gamefaqs.gamespot.com/boards/711401-fifa-14/67345455),
  [Operation Sports 2016](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/806789-huge-issue-with-ea-s-difficulty-levels)),
  is explained as well by a better CPU defence covering your teammates' runs, and would contradict
  EA's statement that it "would never use [dynamic difficulty] to advantage or disadvantage any
  group of players" ([Eurogamer 2019](https://www.eurogamer.net/fifa-19-doesnt-use-eas-dynamic-difficulty-adjustment-patents-dev-insists)).
  One community answer says the setting affects the keepers in a local two-player match
  ([Arqade](https://gaming.stackexchange.com/questions/82761/does-difficulty-setting-matter-when-playing-locally-against-friend-on-fifa));
  with no CPU side there, the sim's two keepers both play the fixed level.

So the person's side is the same reference at every level, and changing the level changes only
the CPU. This is what the code already did (it returned Normal); it is now one named constant,
tested, instead of two private fallbacks.

The WASM `sim_auto_step` (the host's "sim to end" in the pause menu and the official-session
submit) auto-pilots a human side for the rest of the match. It used World Class whatever the
person picked; it now plays at the match's CPU level, so a simulated finish is played at the level
the person set (both sides human: the fixed level). The WASM controller codes follow the menu:
`0` human, `1..5` Amateur to Legendary. Since the parity round its frames are tagged as the CPU's
virtual user's (`RESERVED_VIRTUAL_USER_FLAG`), so the auto-piloted player moves through the CPU's
own intent layer instead of a person's unfiltered stick, and aims and powers its kicks the way the
CPU does (`docs/human-cpu-parity.md`); its shots go through the side's Shot Assistance, so it tilts
the stick for its corner the way a person with that assistance would (`ai::virtual_user_shot_stick`),
and from World Class it calls Teammate Contain as the CPU does.

## The top of the ladder: why Legendary did not beat World Class, and the fix

After the human / CPU parity change (`docs/human-cpu-parity.md`) Legendary drew with World Class in
both formats (`docs/match-analytics-r6-final-ladder.md`: 5v5 3-0-3, 0.00 goals a match, 49.9% of
the shots; 11v11 2-0-4, 0.00) and the two levels differed in 1 (5v5) and 4 (11v11) of the 24
signature metrics. Seeds 1-6 (12 matches per format) gave the same: 5v5 5-1-6, 0.00, 49.4% of the
shots and 49.8% of the xG; 11v11 4-3-5, +0.17, 52.4% and 51.3%.

### Diagnosis (knock-out runs, Legendary v World Class, seeds 1-6, both orientations)

Each run gave Legendary World Class's values for one group of knobs (12 matches per format; goal
difference per match and Legendary's shot share):

| Legendary with World Class's ... | 11v11 | 5v5 |
|---|---|---|
| nothing (the build) | +0.17, 52.4% | 0.00, 49.4% |
| reaction (decision interval, counter-press reaction, shape reaction) | +0.58, 52.9% | +0.83, 49.3% |
| passing and carrying (pass safety, sprint-carry space) | +0.25, 35.0% | +1.25, 49.5% |
| shot choice (gate, patience, aim) | +0.08, 51.2% | +0.42, 52.8% |
| defending (contain, tackle timing, line error, interceptions) | -0.25, 47.4% | +0.42, 49.0% |
| keeper (claim, sweep, judgement, reaction) | identical match | identical match |
| marking | 0.00, 46.8% | +0.67, 44.4% |
| execution error | +0.17, 55.9% | +0.67, 51.1% |

1. **Saturated knobs.** At World Class several knobs are already at their end stops: the carrier
   sees every inventive option (`see_options_pm` 1000), misreads no pass (`pass_read_err_ticks` 0),
   the keeper has no judgement error and reacts at the human 10-tick floor, and every repertoire
   switch is on. The keeper's claim and sweep margins (Legendary 3 / 6 ticks against 4 / 7, the
   commanding sample keeper's claim margin already at its 2-tick clamp) changed no decision in 24
   matches: with World Class's keeper values Legendary played bit-identical matches (same final
   hashes).
2. **Reaction differences below the time that matters.** Legendary decides every 2 ticks against
   5 (33 against 83 ms), reacts to a turnover in 3 against 6, and its shape low-pass (0.46 against
   0.33 of the gap a tick) settles within the same two or three ticks. Legendary with World
   Class's reactions played no worse (table).
3. **The rest is inside the noise.** Pass safety, shot gate, contain distance, tackle timing,
   marking and finishing error each moved the result by less than twelve matches' seed noise
   (about 0.7 goals a match in 5v5 and five points of shot share). No increment carries an edge,
   and the stricter shot gate makes Legendary shoot less, not better.
4. **The virtual user's defending was the same at every level.** Since the parity change the
   CPU's controlled player engages the carrier whenever no AI teammate is committed and covers
   otherwise, whatever the level, and it never called Teammate Contain. It is the only player who
   tackles on purpose, so defending intelligence reached the ball only through its contain
   distance and tackle timing, which saturate: 5v5 tackles won 22.4 against 22.1 per 10 minutes.
   Faster switching (the CPU's auto-switch hysteresis 1120 -> 400 or 0) did not help (11v11 shot
   share 43% and 39%). The parity change took away the controlled player's plan role, but the top
   step was thin before it too: on the PR #30 build 5v5 Legendary v World Class was 5-1-0 on seeds
   1-3 and +0.67 with 44.9% of the shots on seeds 4-6 (`docs/human-cpu-parity.md`).
5. **Finishing variance did not decide it either.** In 5v5 Legendary finished better (0.25
   against 0.21 goals a shot, 8.8 against 7.8 on target a match) but World Class created as much
   (xG 3.49 against 3.28): the chances, not the finishing, were level.

### The fix: the virtual user calls the second man, as a good user does (defending intelligence)

FIFA's Teammate Contain (FIFA 12's "secondary contain", FC 26's "double contain") is a user's
button: "'Teammate Contain' allows you to call a teammate to mark the dribbler, but they will only
launch a tackle when the opportunity is right" ([FIFA 12 PC manual](https://eaassets-a.akamaihd.net/eahelp/manuals/fifa-12-manuals_PC.pdf)).
Knowing when to press it is the skill: "Secondary contain should be used when you're reading the
play with your selected defender and you want to close your opponent down with the second man ...
I like to use it more when the opponent is in my final third" (Ty Walton, [EA Backpage, FIFA 12 Pro
Tips](https://www.ea.com/en-gb/news/the-backpage-fifa-12-pro-tips)); "When your opponent is about
to enter the middle third of the pitch ... that's the time to begin applying ball pressure" ([EA
Backpage, FIFA 13 Defending Tips](https://www.ea.com/en-gb/news/fifa-13-defending-tips-the-backpage));
"my pressure starts and increases as they get closer to the danger areas" ([EA Backpage, FIFA 14
How Not To Defend](https://www.ea.com/en-gb/news/fifa-14-tips-how-not-to-defend)). EA counts it as
CPU intelligence: the FC 26 CPU AI "will know better when and how to defend, press the player,
stay back, or use double contain" ([EA FC 26 Gameplay Deep Dive](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-gameplay-deep-dive)).
The levels' own descriptions put it at the top: the CPU closes down "far more on Pro" and from
World Class adds "tighter marking" ([GameFAQs, FIFA 12](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60648358)),
and FIFPlay's GK and defending intelligence is 50 / 75 / 90% at Professional / World Class /
Legendary, while Semi-Pro's CPU "leaves them walking about".

So `generate_cpu_input` (the virtual user, either side) holds `BTN_TEAMMATE_CONTAIN` while its
controlled player engages the carrier (no AI presser committed) inside the level's zone:
`teammate_contain_zone_pm`, 0 below World Class, World Class its own third (667 permille of half
the pitch length from its goal line), Legendary its own half (1000). The sim then does what it
does for a person: it picks the best-placed teammate, never a back liner who owns a runner ("If
it's a centre-back then make sure he doesn't already have a man to mark", FIFA 13 Backpage), the
plan makes him the second engager (no tackle of his own), and his contain stamina ends the call
after a few seconds. On the 5v5 pitch the zone is two thirds as deep (`RUSH_CONTAIN_ZONE_PM`; World
Class 14 m, Legendary its own third): the second man is one of four outfielders there, and
Legendary pressing from halfway in 5v5 won by +0.58 goals a match against +2.75 from its own third
(against a World Class side that never called contain). Professional never calls it, so the
person's reference level (`HUMAN_SIDE_AI_LEVEL`, whose AI teammates this does not touch in any
case: it is the user's button), the parity check's level and every pairing below World Class play
as before (identical matches). A zone for Professional near its own box was tried (333 permille)
and made 11v11 Professional v Semi-Pro and World Class v Professional worse (-0.17 and -0.08 goals
a match over six seeds, against +0.33 and +1.00), so it was dropped. FIFA 13's pressing line for
Legendary ("just before the edge of the centre circle", 1170 permille) gave 11v11 Legendary v World
Class -0.17 goals a match over six seeds (+0.42 with its own half), so Legendary keeps its own half.

The virtual user stays a user: it presses a button a person has, and the auto-pilot presses it on a
human side exactly as the CPU does (`tests/human_cpu_parity.rs::virtual_user_calls_teammate_contain_in_its_danger_zone_from_world_class`).

## Shot selection and finishing (report row 13)

FIFA's CPU shoots through a gate, not at a range: in FIFA 14 "the CPU flat out refuses to shoot
unless the conditions are all met and the shot is perfection ... when the CPU does shoot they are
highly likely to score" ([Operation Sports](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/667041-cpu-shot-frequency-ps4)),
on World Class and Legendary the CPU shoots "almost only ... from inside the box" while
Professional shows "random nice tries ... shots from anywhere" ([Operation Sports, FIFA 21](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-sliders/902082-cpu-vs-cpu-sliders-fifa-21)),
and willingness to shoot and finishing error are separate knobs (FIFA 12 Shot Error slider). The
sim now does this:

1. `shot_quality_pm` scores the chance as an expected-goals proxy: `450 x theta^2`, theta the goal
   mouth angle seen from the ball, which matches open-play xG by distance for central shots (0.19
   from the penalty spot, 0.55 at 6 m, 0.07 at 18 m, 0.04 at 25 m against 0.405 for 0-6 m, 0.150
   for 6-12 m, 0.092 for 12-18 m and 0.040 for 18-25 m in the 2024/25 top five leagues,
   [xGstats](https://xgstats.com/learn/what-is-xg)), times pressure from the nearest opponent
   (StatsBomb's under-pressure effect; FIFA 16 `product.ini` shot-chance pressure 0.85-0.95),
   0.79 per defender in the shot triangle and 1.5 for a keeper out of it (StatsBomb odds ratios
   0.79 and 1.83, [Tureen and Olthof 2022](https://researchonline.ljmu.ac.uk/id/eprint/17636/1/Tahmeed-Tureen-and-Sigrid-Olthof-%E2%80%93-Estimated-Player-Impact-EPI-Quantifying-The-Effects-Of-Individual-Players-On-Football-Actions-.pdf)),
   body shape and a full sprint.
2. The level's gate `shot_min_quality_pm` rises with level: Amateur shoots from anywhere, Professional
   and above only at a real chance. Never beyond 30 m, in every format.
3. Patience: between the gate and a good chance (`shot_sure_quality_pm`, always taken) a chance is
   taken with the level's `shot_take_at_gate_pm` (flat since the passing and shooting fix; it rose
   linearly before). A declined chance is recycled by the safest square or backward
   pass, never dribbled closer (FIFA's high-level CPU "spam of passes"). Measured: patience without
   the backward recycle did not cut the shot count at all; the CPU just shot later and closer.
   Since the shot-volume fix the decision holds for the chance (FIFA's Chance Creation: Shooting
   "Little"): having passed one up, the team takes only a sure chance until the ball has gone back
   out of range or 16 of the virtual user's decision beats have gone by (`docs/shot-volume-fix.md`).
4. From Semi-Pro the carrier passes up a shot for a clearly better-placed teammate he can reach
   ("will constantly look to create better scoring opportunities"), and reads blockers in the
   corridor; Amateur shoots into them.
5. Finishing: the CPU aims at the far corner from the keeper, closer to the post the higher the
   level (`shot_aim_pm`), with a lateral error that grows with distance and falls with level, plus
   a level-scaled share of mis-hit shots over the bar.

Bands (per team, 10-minute match, from the keeper-recovery report's table and recommendation 21):
11v11 4-7 shots and 45-55% on target (FIFA community match facts, real football 34%); 5v5 8-12
shots and 40-50% on target. Rush has no published statistics, so the 5v5 band is derived: it is
futsal's per-minute attempt rate (40.3 attempts per team per 40 minutes, [Baek and Moon 2026](https://accesson.kr/jsas/assets/pdf/60257/journal-10-3-55.pdf)),
which also matches the 11v11 band scaled by Rush's shorter pitch (63.7 m against 105 m, so
attacks reach the box about 1.6 times as often), with FIFA's roughly 50% on-target share pulled
toward futsal's 35%. Human Rush is far higher scoring ("someone is going to score 6-10 goals",
[Gaming Nexus FC 25 review](https://www.gamingnexus.com/Article/14127/EA-SPORTS-FC-25)), but that
is human play, not CPU against CPU.

## Measurements

### The top of the ladder (this change, `docs/match-analytics-ladder-top-*`)

`psfc-replay analyze --preset ladder|levels|parity|baseline --seeds 3 --seed-base 1 --minutes 10
--jobs 4 --compare docs/match-analytics-r6-final-<preset>.json`; seeds 4-6 run the same way with
`--seed-base 4` (not saved). Higher level's W-D-L, goal difference per match, shot share and xG
share, both orientations pooled (6 matches a cell). Before is r6-final (`7d2bcff`).

**5v5** (W-D-L, goal difference per match, shot share, xG share):

| pairing | seeds 1-3 before | seeds 1-3 after | seeds 4-6 before | seeds 4-6 after | seeds 1-6 before | seeds 1-6 after |
|---|---|---|---|---|---|---|
| Semi-Pro v Amateur | 4-2-0, +3.67, 61.9%, 69.1% | 4-2-0, +3.67, 61.9%, 69.1% | 6-0-0, +2.50, 62.8%, 68.8% | 6-0-0, +2.50, 62.8%, 68.8% | 10-2-0, +3.08, 62.3%, 69.0% | 10-2-0, +3.08, 62.3%, 69.0% |
| Professional v Semi-Pro | 3-1-2, +0.17, 55.3%, 55.5% | 3-1-2, +0.17, 55.3%, 55.5% | 4-2-0, +3.50, 57.4%, 61.6% | 4-2-0, +3.50, 57.4%, 61.6% | 7-3-2, +1.83, 56.4%, 58.6% | 7-3-2, +1.83, 56.4%, 58.6% |
| World Class v Professional | 5-0-1, +2.00, 65.1%, 67.5% | 4-1-1, +1.83, 62.3%, 60.5% | 5-1-0, +2.50, 53.9%, 56.2% | 3-0-3, -0.17, 63.0%, 64.0% | 10-1-1, +2.25, 59.5%, 61.8% | 7-1-4, +0.83, 62.6%, 62.3% |
| Legendary v World Class | 3-0-3, +0.00, 49.9%, 52.0% | 5-1-0, +1.33, 52.1%, 50.7% | 2-1-3, +0.00, 48.9%, 47.5% | 5-0-1, +1.17, 63.8%, 65.7% | 5-1-6, +0.00, 49.4%, 49.8% | 10-1-1, +1.25, 57.9%, 58.2% |
| Legendary v Amateur | 6-0-0, +8.50, 57.6%, 68.0% | 6-0-0, +8.00, 67.9%, 76.2% | 6-0-0, +7.17, 62.6%, 73.7% | 6-0-0, +9.50, 71.0%, 82.4% | 12-0-0, +7.83, 60.1%, 70.8% | 12-0-0, +8.75, 69.4%, 79.3% |

**11v11** (W-D-L, goal difference per match, shot share, xG share):

| pairing | seeds 1-3 before | seeds 1-3 after | seeds 4-6 before | seeds 4-6 after | seeds 1-6 before | seeds 1-6 after |
|---|---|---|---|---|---|---|
| Semi-Pro v Amateur | 4-1-1, +1.00, 54.5%, 62.0% | 4-1-1, +1.00, 54.5%, 62.0% | 4-2-0, +0.83, 47.3%, 51.9% | 4-2-0, +0.83, 47.3%, 51.9% | 8-3-1, +0.92, 50.9%, 56.9% | 8-3-1, +0.92, 50.9%, 56.9% |
| Professional v Semi-Pro | 3-2-1, +0.50, 41.8%, 41.5% | 3-2-1, +0.50, 41.8%, 41.5% | 2-1-3, +0.17, 56.7%, 58.0% | 2-1-3, +0.17, 56.7%, 58.0% | 5-3-4, +0.33, 49.2%, 49.7% | 5-3-4, +0.33, 49.2%, 49.7% |
| World Class v Professional | 3-1-2, +0.00, 46.7%, 50.0% | 4-2-0, +1.17, 62.2%, 64.4% | 3-1-2, +0.67, 56.9%, 58.5% | 4-0-2, +0.83, 60.8%, 68.2% | 6-2-4, +0.33, 51.8%, 54.3% | 8-2-2, +1.00, 61.5%, 66.3% |
| Legendary v World Class | 2-0-4, +0.00, 56.1%, 54.9% | 4-1-1, +0.67, 66.0%, 71.3% | 2-3-1, +0.33, 48.7%, 47.7% | 2-3-1, +0.17, 53.5%, 47.7% | 4-3-5, +0.17, 52.4%, 51.3% | 6-4-2, +0.42, 59.8%, 59.5% |
| Legendary v Amateur | 4-0-2, +1.00, 47.0%, 50.4% | 5-0-1, +1.50, 75.6%, 70.9% | 4-2-0, +1.50, 38.9%, 44.7% | 3-3-0, +1.17, 64.1%, 64.9% | 8-2-2, +1.25, 43.0%, 47.5% | 8-3-1, +1.33, 69.8%, 67.9% |

Reading. Legendary now beats World Class in both formats on both seed sets: 5v5 +1.33 and +1.17
goals a match (10-1-1 over twelve, 57.9% of the shots, 58.2% of the xG), 11v11 +0.67 and +0.17
(6-4-2, 59.8% and 59.5%). 11v11 World Class v Professional, level before, is +1.17 and +0.83 with
61-62% of the shots, and Legendary v Amateur in 11v11 now takes 70% of the shots (43% before).
Pairings with no World Class or Legendary side replay the identical matches (same final hashes).
Three cells are still on the wrong side, all at six matches: 11v11 Legendary v World Class on
seeds 4-6 has 47.7% of the xG (three shots a side a match; one match, 1.48 xG against 0.65,
decides it), 5v5 World Class v Professional on seeds 4-6 is 3-0-3, -0.17 goals while taking 63%
of the shots and 64% of the xG (it was +2.25 over six seeds before and is +0.83 now: World Class's
5v5 zone is the short one), and the unchanged 11v11 Professional v Semi-Pro on seeds 1-3 (41.8% /
41.5%; +0.33 goals, 49.2% / 49.7% over six seeds).

Same-level matches (`docs/match-analytics-ladder-top-levels.md`, per team, seeds 1-3; Amateur to
Professional are unchanged, the same matches):

| level | format | shots | on target % | goals | fouls | tackles won | counter-press % | shots outside box % |
|---|---|---|---|---|---|---|---|---|
| World Class | 5v5 | 17.5 -> 13.2 | 46 -> 61 | 3.8 -> 2.7 | 1.5 -> 1.7 | 22.1 -> 27.8 | 56 -> 56 | 13 -> 20 |
| Legendary | 5v5 | 15.8 -> 9.3 | 53 -> 77 | 3.0 -> 3.5 | 2.0 -> 2.7 | 20.5 -> 29.4 | 56 -> 61 | 7 -> 4 |
| World Class | 11v11 | 5.5 -> 6.2 | 61 -> 45 | 0.8 -> 0.8 | 1.8 -> 1.2 | 12.8 -> 11.3 | 56 -> 58 | 0 -> 4 |
| Legendary | 11v11 | 4.7 -> 5.3 | 51 -> 59 | 1.2 -> 1.2 | 2.5 -> 1.8 | 12.3 -> 16.0 | 59 -> 67 | 0 -> 10 |

World Class to Legendary now differs in 4 of the 24 signature metrics in 5v5 (1 before) and 4 in
11v11 (4); Professional to World Class in 9 in 5v5 (4). In 5v5 the second man brings World Class
and Legendary into the shot band (8-12; 13.2 and 9.3, from 17.5 and 15.8), with more of their
shots on target (61% and 77%, above the 40-50% band, as before at Legendary: FIFA's top levels
finish "almost automatic[ally]"). Fouls: 5v5 Legendary 2.7 a team (band 0.3-2.0; 2.0 before),
11v11 Legendary 1.8 (2.5 before), the rest in band. 11v11 shots stay in band (6.2, 5.3).

Movement (`--preset baseline` against r6-final, teams mean): 5v5 and 11v11 Professional are the
identical matches; 5v5 World Class side flips +0.0%, Schmitt-band weaving +3.6%, flips under 3 m/s
+5.0%, behind the ball 3 s after a turnover -0.3 points; the auto-pilot configs side flips +4.6% and
-4.4%, Schmitt +3.9% and -2.9%. The 5v5 World Class collision depth maximum went from 0 to 7.4 cm
(mean of the three seeds' maxima): one 22 cm teammate overlap in one seed (the controlled player
and the contain mate converging on the carrier), 0.03 ticks a minute over 1 cm; no opponent
overlap.

### Round-6 presets against the round-6 baseline

The coordinator's round-6 tooling (`psfc-replay analyze --preset levels|ladder|baseline|parity`,
3 seeds x 10 minutes, both orientations in the ladder) measured the starting commit 11c87ab in
`docs/match-analytics-r6-baseline-*.json`. The same presets on this branch are in
`docs/match-analytics-r6-difficulty-*.json` (each `.md` carries the `--compare` table against the
baseline). Goal difference and shares are per match from the higher level's side.

### Ladder (round-6 `ladder` preset)

**5v5**, higher level's point of view, 3 seeds x both orientations (6 matches):

| pairing | before: W-D-L, goal diff, shot share, xG share | after: W-D-L, goal diff, shot share, xG share |
|---|---|---|
| Semi-Pro v Amateur | 3-0-3, +0.00, 50%, 50% | **5-1-0, +2.50, 52%, 63%** |
| Professional v Semi-Pro | 0-0-6, -5.33, 43%, 39% | **5-0-1, +1.50, 55%, 56%** |
| World Class v Professional | 3-2-1, +0.83, 52%, 53% | **4-0-2, +1.00, 56%, 60%** |
| Legendary v World Class | 3-0-3, +0.00, 50%, 50% | **5-1-0, +1.67, 56%, 58%** |
| Legendary v Amateur | 0-0-6, -6.00, 44%, 38% | **6-0-0, +5.33, 65%, 77%** |

**11v11**, higher level's point of view, 3 seeds x both orientations (6 matches):

| pairing | before: W-D-L, goal diff, shot share, xG share | after: W-D-L, goal diff, shot share, xG share |
|---|---|---|
| Semi-Pro v Amateur | 3-0-3, +0.00, 50%, 50% | **1-2-3, -0.17, 50%, 52%** |
| Professional v Semi-Pro | 0-0-6, -3.00, 17%, 17% | **4-0-2, +0.83, 52%, 52%** |
| World Class v Professional | 2-4-0, +0.33, 48%, 49% | **2-1-3, +0.17, 46%, 51%** |
| Legendary v World Class | 1-4-1, +0.00, 50%, 50% | **2-3-1, +0.17, 61%, 60%** |
| Legendary v Amateur | 1-0-5, -3.00, 19%, 17% | **4-1-1, +1.00, 74%, 78%** |

At three seeds every 5v5 pairing has the right sign on goals, shot share and xG share, and
Legendary dominates Amateur in both formats. 11v11 averages about one goal a match, so six matches
cannot separate neighbours: Semi-Pro v Amateur (-0.17 goals) and World Class v Professional (46%
shot share) miss at seeds 1-3. Over seeds 1-6 every 11v11 pairing has the right sign on all three:

| pairing (11v11) | matches | goals | W-D-L | goal diff per match | shot share | xG share |
|---|---:|---:|---:|---:|---:|---:|
| Semi-Pro v Amateur | 12 | 15-10 | 5-3-4 | +0.42 | 53% | 54% |
| Professional v Semi-Pro | 12 | 19-11 | 7-1-4 | +0.67 | 54% | 54% |
| World Class v Professional | 12 | 16-11 | 6-1-5 | +0.42 | 55% | 64% |
| Legendary v World Class | 12 | 9-6 | 4-6-2 | +0.25 | 55% | 53% |
| Legendary v Amateur | 12 | 20-6 | 9-2-1 | +1.17 | 76% | 80% |

### Same-level matches (round-6 `levels` preset)

**5v5, before (11c87ab)**, same level both sides, per team:

| level | goals | shots | on target % | shots outside box % | xG per shot | keeper save % | pass % | through % | lofted % | tackles won | interceptions | closing down s | counter-press % | shot after high turnover % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 16.33 | 38.1 | 83 | 40 | 0.172 | 49 | 92.0 | 0.0 | 1.6 | 4.0 | 8.5 | 0.57 | 31 | 98 |
| Semi-Pro | 16.33 | 38.1 | 83 | 40 | 0.172 | 49 | 92.0 | 0.0 | 1.6 | 4.0 | 8.5 | 0.57 | 31 | 98 |
| Professional | 1.33 | 27.2 | 79 | 56 | 0.142 | 94 | 87.1 | 46.6 | 13.7 | 1.5 | 12.7 | 0.48 | 34 | 63 |
| World Class | 1.83 | 25.5 | 84 | 67 | 0.132 | 92 | 87.8 | 43.2 | 11.3 | 5.2 | 11.8 | 0.37 | 30 | 82 |
| Legendary | 1.83 | 25.5 | 84 | 67 | 0.132 | 92 | 87.8 | 43.2 | 11.3 | 5.2 | 11.8 | 0.37 | 30 | 82 |

**5v5, after**, same level both sides, per team:

| level | goals | shots | on target % | shots outside box % | xG per shot | keeper save % | pass % | through % | lofted % | tackles won | interceptions | closing down s | counter-press % | shot after high turnover % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 1.83 | 18.5 | 36 | 57 | 0.157 | 72 | 80.4 | 18.1 | 9.3 | 2.3 | 15.8 | 0.51 | 23 | 75 |
| Semi-Pro | 2.50 | 16.0 | 53 | 33 | 0.196 | 69 | 85.4 | 37.9 | 8.7 | 11.0 | 16.8 | 0.37 | 40 | 48 |
| Professional | 1.00 | 16.0 | 46 | 43 | 0.180 | 86 | 84.4 | 39.3 | 12.0 | 8.7 | 21.3 | 0.34 | 45 | 42 |
| World Class | 2.83 | 16.8 | 65 | 27 | 0.200 | 73 | 88.7 | 41.4 | 8.9 | 12.3 | 13.3 | 0.35 | 42 | 48 |
| Legendary | 3.17 | 15.5 | 72 | 14 | 0.213 | 72 | 86.9 | 39.1 | 11.3 | 14.5 | 16.8 | 0.38 | 44 | 40 |

**11v11, before (11c87ab)**, same level both sides, per team:

| level | goals | shots | on target % | shots outside box % | xG per shot | keeper save % | pass % | through % | lofted % | tackles won | interceptions | closing down s | counter-press % | shot after high turnover % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 4.83 | 22.8 | 78 | 27 | 0.115 | 73 | 91.1 | 0.0 | 0.4 | 4.3 | 10.2 | 0.57 | 37 | 81 |
| Semi-Pro | 4.83 | 22.8 | 78 | 27 | 0.115 | 73 | 91.1 | 0.0 | 0.4 | 4.3 | 10.2 | 0.57 | 37 | 81 |
| Professional | 0.50 | 11.3 | 65 | 58 | 0.080 | 93 | 78.8 | 38.0 | 26.5 | 2.5 | 22.3 | 0.38 | 40 | 41 |
| World Class | 0.17 | 9.0 | 65 | 60 | 0.071 | 96 | 78.3 | 32.4 | 23.9 | 5.5 | 21.3 | 0.45 | 46 | 35 |
| Legendary | 0.17 | 9.0 | 65 | 60 | 0.071 | 96 | 78.3 | 32.4 | 23.9 | 5.5 | 21.3 | 0.45 | 46 | 35 |

**11v11, after**, same level both sides, per team:

| level | goals | shots | on target % | shots outside box % | xG per shot | keeper save % | pass % | through % | lofted % | tackles won | interceptions | closing down s | counter-press % | shot after high turnover % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 1.83 | 11.0 | 49 | 11 | 0.149 | 66 | 81.9 | 23.5 | 15.1 | 1.8 | 13.8 | 0.45 | 21 | 54 |
| Semi-Pro | 1.17 | 9.7 | 43 | 4 | 0.168 | 70 | 77.5 | 35.9 | 25.5 | 4.2 | 22.8 | 0.44 | 39 | 28 |
| Professional | 0.67 | 5.5 | 46 | 6 | 0.163 | 75 | 78.5 | 36.4 | 24.1 | 9.2 | 26.0 | 0.33 | 48 | 34 |
| World Class | 0.50 | 4.8 | 47 | 6 | 0.175 | 79 | 76.5 | 31.5 | 25.0 | 11.3 | 25.8 | 0.34 | 58 | 16 |
| Legendary | 0.33 | 6.2 | 53 | 0 | 0.174 | 89 | 77.3 | 34.6 | 24.3 | 11.7 | 28.0 | 0.34 | 53 | 18 |

What moves with the level in the same-level tables (round-6 metrics): tackles won (5v5 2.3 to
14.5, 11v11 1.8 to 11.7), closing-down time (0.51 to 0.34-0.38 s in 5v5, 0.45 to 0.33-0.34 s in
11v11), counter-press share (5v5 23% to 42-45%, 11v11 21% to 53-58%), keeper save share (11v11
66% to 89%), on-target share (5v5 36% to 72%), xG per shot (5v5 0.157 to 0.213, 11v11 0.149 to
0.174) and the share of shots from outside the box (5v5 57% to 14%, 11v11 11% to 0%); 11v11
interceptions rise from 13.8 to 26-28. Pass completion rises in 5v5 (80% to 87-89%) but not in
11v11 (82% at Amateur, 77-79% above it): the higher levels play two to three times the through
and lofted share, and their opponents intercept better. The share of high turnovers that become a
shot within 10 s falls with the level in equal matches (11v11 54% at Amateur, 16-18% at World
Class and Legendary), because the better defence on the other side recovers too.

### Earlier measurements (this branch's own runs)


CPU against CPU, `psfc-replay analyze`, 10-minute matches, seeds 1-3, every pairing in both orientations (each table row aggregates both). Per team, per 10-minute match unless stated. "Before" is commit 11c87ab plus the metric commit c691ee8 (no sim change); "after" is this branch. The baseline preset after this change is `docs/match-analytics-r6-difficulty-baseline.json`. Where an 11v11 row shows 12 matches, seeds 4-6 were added because one goal a match cannot separate neighbours in six.

### Ladder, 5v5: each level against the one below it

Before (Semi-Pro played exactly like Amateur and Legendary like World Class):

| higher v lower | matches | goals | W-D-L (higher) | shot share (higher) | shots per match | on target per match | tackles won per match |
|---|---:|---:|---:|---:|---:|---:|---:|
| Semi-Pro v Amateur | 6 | 98-98 | 3-0-3 | 50.0% | 38.2-38.2 | 31.7-31.7 | 4.0-4.0 |
| Professional v Semi-Pro | 6 | 24-56 | 0-0-6 | 42.9% | 27.2-36.2 | 23.7-30.7 | 6.5-1.5 |
| World Class v Professional | 6 | 14-9 | 3-2-1 | 52.3% | 28.5-26.0 | 23.8-23.2 | 3.3-3.0 |
| Legendary v World Class | 6 | 11-11 | 3-0-3 | 50.0% | 25.5-25.5 | 21.3-21.3 | 5.2-5.2 |
| Legendary v Amateur | 6 | 25-61 | 0-0-6 | 44.1% | 28.0-35.5 | 21.5-28.8 | 11.2-1.7 |

After:

| higher v lower | matches | goals | W-D-L (higher) | shot share (higher) | shots per match | on target per match | tackles won per match |
|---|---:|---:|---:|---:|---:|---:|---:|
| Semi-Pro v Amateur | 6 | 21-6 | 5-1-0 | 51.6% | 18.3-17.2 | 8.7-7.3 | 6.8-3.0 |
| Professional v Semi-Pro | 6 | 19-10 | 5-0-1 | 55.2% | 19.3-15.7 | 9.7-8.0 | 9.3-8.3 |
| World Class v Professional | 6 | 13-7 | 4-0-2 | 55.5% | 16.8-13.5 | 8.8-7.0 | 16.2-8.8 |
| Legendary v World Class | 6 | 15-5 | 5-1-0 | 55.6% | 16.5-13.2 | 10.2-7.3 | 17.0-14.0 |
| Legendary v Amateur | 6 | 38-6 | 6-0-0 | 65.2% | 24.0-12.8 | 15.3-4.2 | 15.5-2.0 |

### Ladder, 11v11: each level against the one below it

Before (Semi-Pro played exactly like Amateur and Legendary like World Class):

| higher v lower | matches | goals | W-D-L (higher) | shot share (higher) | shots per match | on target per match | tackles won per match |
|---|---:|---:|---:|---:|---:|---:|---:|
| Semi-Pro v Amateur | 6 | 29-29 | 3-0-3 | 50.0% | 22.8-22.8 | 18.0-18.0 | 4.3-4.3 |
| Professional v Semi-Pro | 6 | 2-20 | 0-0-6 | 17.9% | 5.8-26.8 | 4.5-21.8 | 7.3-1.3 |
| World Class v Professional | 6 | 2-0 | 2-4-0 | 47.2% | 8.5-9.5 | 5.2-6.2 | 3.7-2.7 |
| Legendary v World Class | 6 | 1-1 | 1-4-1 | 50.0% | 9.0-9.0 | 6.2-6.2 | 5.5-5.5 |
| Legendary v Amateur | 6 | 3-21 | 1-0-5 | 18.8% | 6.0-26.0 | 4.5-21.7 | 10.7-1.3 |

After:

| higher v lower | matches | goals | W-D-L (higher) | shot share (higher) | shots per match | on target per match | tackles won per match |
|---|---:|---:|---:|---:|---:|---:|---:|
| Semi-Pro v Amateur | 12 | 15-10 | 5-3-4 | 53.1% | 7.9-7.0 | 3.8-2.2 | 5.7-2.7 |
| Professional v Semi-Pro | 6 | 11-6 | 4-0-2 | 51.7% | 7.5-7.0 | 4.7-3.8 | 6.7-5.7 |
| World Class v Professional | 12 | 16-11 | 6-1-5 | 55.4% | 6.8-5.5 | 3.3-2.9 | 9.1-6.4 |
| Legendary v World Class | 6 | 5-4 | 2-3-1 | 61.8% | 7.0-4.3 | 3.0-1.8 | 11.3-8.5 |
| Legendary v Amateur | 6 | 11-5 | 4-1-1 | 76.5% | 10.8-3.3 | 4.8-1.2 | 11.0-1.7 |

### Equal-level matches, 5v5: how each level plays

Before:

| level | shots | on target % | goals | pass % | tackles won | interceptions | counter-press % | shot distance m | shots in box % | keeper save % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 38.2 | 83.0 | 16.33 | 92.9 | 4.0 | 8.8 | 31.4 | 11.9 | 60 | 49 |
| Semi-Pro | 38.2 | 83.0 | 16.33 | 92.9 | 4.0 | 8.8 | 31.4 | 11.9 | 60 | 49 |
| Professional | 27.2 | 79.3 | 1.33 | 89.0 | 1.5 | 10.5 | 33.6 | 12.9 | 44 | 94 |
| World Class | 25.5 | 83.7 | 1.83 | 90.1 | 5.2 | 7.7 | 30.0 | 13.6 | 33 | 92 |
| Legendary | 25.5 | 83.7 | 1.83 | 90.1 | 5.2 | 7.7 | 30.0 | 13.6 | 33 | 92 |

After:

| level | shots | on target % | goals | pass % | tackles won | interceptions | counter-press % | shot distance m | shots in box % | keeper save % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 18.5 | 36.2 | 1.83 | 85.2 | 2.3 | 13.3 | 22.9 | 13.0 | 43 | 72 |
| Semi-Pro | 16.0 | 52.9 | 2.50 | 86.2 | 11.0 | 16.8 | 40.1 | 10.9 | 67 | 69 |
| Professional | 16.0 | 47.9 | 1.00 | 87.4 | 8.7 | 17.3 | 45.1 | 11.3 | 57 | 86 |
| World Class | 16.8 | 64.2 | 2.83 | 89.3 | 12.3 | 10.8 | 41.7 | 10.6 | 73 | 73 |
| Legendary | 15.5 | 73.0 | 3.17 | 88.2 | 14.5 | 14.8 | 44.0 | 9.8 | 86 | 72 |

### Equal-level matches, 11v11: how each level plays

Before:

| level | shots | on target % | goals | pass % | tackles won | interceptions | counter-press % | shot distance m | shots in box % | keeper save % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 22.8 | 79.3 | 4.83 | 91.8 | 4.3 | 10.2 | 36.8 | 15.3 | 73 | 73 |
| Semi-Pro | 22.8 | 79.3 | 4.83 | 91.8 | 4.3 | 10.2 | 36.8 | 15.3 | 73 | 73 |
| Professional | 11.3 | 64.4 | 0.50 | 83.6 | 2.5 | 15.8 | 40.4 | 18.3 | 42 | 93 |
| World Class | 9.0 | 67.0 | 0.17 | 81.8 | 5.5 | 17.7 | 46.1 | 18.8 | 40 | 96 |
| Legendary | 9.0 | 67.0 | 0.17 | 81.8 | 5.5 | 17.7 | 46.1 | 18.8 | 40 | 96 |

After:

| level | shots | on target % | goals | pass % | tackles won | interceptions | counter-press % | shot distance m | shots in box % | keeper save % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Amateur | 11.0 | 51.2 | 1.83 | 87.2 | 1.8 | 11.7 | 21.3 | 13.3 | 89 | 66 |
| Semi-Pro | 9.7 | 40.2 | 1.17 | 82.2 | 4.2 | 18.5 | 39.4 | 12.0 | 96 | 70 |
| Professional | 5.5 | 42.2 | 0.67 | 82.2 | 9.2 | 20.7 | 47.7 | 12.3 | 94 | 75 |
| World Class | 4.8 | 48.7 | 0.50 | 79.1 | 11.3 | 20.8 | 58.1 | 12.9 | 94 | 79 |
| Legendary | 6.2 | 51.5 | 0.33 | 80.3 | 11.7 | 21.0 | 53.2 | 11.3 | 100 | 89 |

What to read in the equal-level tables: the scoreline does not order the levels (FIFA's levels
cancel when both sides use the same one), but the way the match is played does. Tackles won rise
from 2 a team at Amateur to 12-15 at World Class and Legendary (11v11: 2 to 12), interceptions
and counter-press share rise in 11v11 (12 to 21, 21% to 53-58%), shots come from closer and more
of them from inside the box (5v5: 13.0 m and 43% at Amateur, 9.8 m and 86% at Legendary), more of
them are on target (5v5: 36% to 73%), and the keeper's save share is highest at the top in 11v11
(66% to 89%). Pass completion moves less: in an equal match a better passer meets a better
interceptor. The exceptions are Semi-Pro rows that sit above Professional on some 5v5 columns
(tackles 11.0 against 8.7, on target 53% against 48%); with three seeds and 15-25 events per
match these are inside the seed noise, and Semi-Pro still loses to Professional 10-19 head to head.

### Shots and on-target share against the bands

| per team, 10 minutes | band | before (Pro v Pro) | after, Amateur .. Legendary |
|---|---|---:|---|
| 11v11 shots | 4-7 | 11.3 | 11.0, 9.7, 5.5, 4.8, 6.2 |
| 11v11 on target | 45-55% | 64% | 51, 40, 42, 49, 52% |
| 5v5 shots | 8-12 | 27.2 | 18.5, 16.0, 16.0, 16.8, 15.5 |
| 5v5 on target | 40-50% | 79% | 36, 53, 48, 64, 73% |

11v11 is in the band from Professional up, and the on-target share is in or near it at every
level. 5v5 volume fell by 40% but stays above the band (see below), and World Class and
Legendary finish above it.

### Movement, shape and contact (baseline preset)

| metric (teams mean, before → after) | 5v5 WC v WC | 5v5 Pro v Pro | 11v11 Pro v Pro | 5v5 autopilot-WC v WC | 11v11 autopilot-Pro v Pro |
|---|---:|---:|---:|---:|---:|
| shots | 25.5 → 16.8 | 27.2 → 16.0 | 11.3 → 5.5 | 25.2 → 15.0 | 14.2 → 9.3 |
| on target | 21.3 → 10.8 | 21.5 → 7.5 | 7.33 → 2.33 | 19.3 → 10.2 | 10.0 → 7.0 |
| goals | 1.83 → 2.83 | 1.33 → 1.00 | 0.50 → 0.67 | 3.17 → 4.33 | 1.33 → 4.00 |
| speed oscillation % | 4.45 → 4.72 | 4.26 → 4.57 | 3.09 → 3.24 | 4.51 → 4.71 | 3.26 → 3.30 |
| heading change p95 deg/tick | 3.41 → 3.48 | 3.38 → 3.44 | 3.10 → 3.12 | 3.59 → 3.63 | 3.24 → 3.22 |
| reversals per player-min | 0.01 → 0.01 | 0.01 → 0.01 | 0.01 → 0.01 | 0.02 → 0.03 | 0.01 → 0.01 |
| side flips per player-min | 36.1 → 41.4 | 34.3 → 38.3 | 21.7 → 23.0 | 56.4 → 56.9 | 31.9 → 33.2 |
| counter-press % | 30.0 → 41.7 | 33.6 → 45.1 | 40.4 → 47.7 | 55.9 → 62.6 | 61.2 → 61.4 |
| time to shape s | 0.55 → 0.90 | 0.42 → 0.86 | 0.97 → 1.23 | 0.45 → 0.55 | 0.75 → 0.80 |
| behind the ball at 3 s % | 66.7 → 62.6 | 67.2 → 63.4 | 75.9 → 67.5 | 62.8 → 58.3 | 74.7 → 68.7 |
| back line x std m | 6.25 → 5.18 | 6.19 → 5.67 | 5.78 → 5.55 | 6.25 → 5.88 | 5.54 → 5.47 |
| goal-side while defending % | 66.6 → 66.8 | 66.9 → 64.9 | 72.9 → 70.1 | 67.0 → 67.1 | 75.8 → 71.4 |
| open options | 1.49 → 1.33 | 1.39 → 1.29 | 3.47 → 3.37 | 1.14 → 1.08 | 2.75 → 2.76 |
| overlap depth max cm | 1.51 → 6.03 | 1.78 → 1.77 | 1.76 → 1.72 | 11.4 → 12.2 | 7.80 → 22.31 |
| overlap > 5 cm ticks / 10 min | 0.00 → 2.00 | 0.00 → 0.00 | 0.00 → 0.00 | 2.00 → 1.00 | 0.33 → 2.33 |
| jostle pair-ticks / 10 min | 733.9 → 836.2 | 1050.3 → 688.0 | 913.1 → 759.3 | 278.0 → 316.6 | 599.3 → 381.2 |

Auto-piloted human side against the CPU, shots per team (human side / CPU side): 5v5 World Class 41.3 / 9.0 → 23.7 / 6.3; 11v11 Professional 25.7 / 2.7 → 14.7 / 4.0.

Movement smoothness is unchanged within noise (speed oscillation +0.2-0.3 points, heading change
p95 +0.06 deg/tick, reversals unchanged). The defending changes show where expected: counter-press
share +7-12 points and the back line tighter (x std 6.2 -> 5.2-5.7 m), at the cost of fewer
players back 3 s after a turnover (-4 to -8 points) and a slower return to shape (+0.3-0.4 s),
because more players press. Overlap depth rose in two presets (5v5 World Class: two ticks over 5 cm
per 10 minutes, max 6 cm; 11v11 auto-pilot: 2.3 ticks, max 22 cm), from the timed tackles and
tighter contain putting the CPU defender on the carrier more often; contact resolution is the
physics work, so this is flagged rather than changed here. The auto-piloted human side's shot
advantage over the CPU shrank but remains (row 5 of the report).


## Not done / follow-ups

- **The ladder still has three cells on the wrong side at six matches** (see "The top of the
  ladder"): 11v11 Legendary v World Class on seeds 4-6 takes 47.7% of the xG (+0.17 goals, 53.5% of
  the shots; three shots a side a match, one match decides it), 5v5 World Class v Professional on
  seeds 4-6 is 3-0-3 (-0.17 goals with 63% of the shots and 64% of the xG), and 11v11 Professional
  v Semi-Pro (41.8% / 41.5% of the shots / xG on seeds 1-3, unchanged by this work; a Teammate
  Contain zone for Professional near its box made 11v11 Professional v Semi-Pro and World Class v
  Professional worse, -0.17 and -0.08 over six seeds, so Professional keeps none). 11v11 Semi-Pro v
  Amateur takes 47.3% of the shots on seeds 4-6 (unchanged).
- **The reaction axis does nothing above World Class.** Two-tick decisions, three-tick
  counter-press reaction and the faster shape low-pass are below the time the actions they gate
  take (knock-out table above). FIFA's reaction axis (80 -> 90%) would need a reaction the sim
  models in hundreds of milliseconds (a keeper's or a marker's), and the keeper is already at the
  human floor; it is left as it is.
- **11v11 shots at the top are at the bottom of the band.** Two sides that both call the second
  man shoot less: 11v11 Legendary v World Class takes 3-4 shots a side a match (band 4-7), same-level
  World Class and Legendary 6.2 and 5.3.

- **5v5 shot volume is still above the band.** Professional-vs-Professional 5v5 takes about 16
  shots per team per 10 minutes (was 27; band 8-12). Almost every 5v5 possession still reaches the
  shooting zone: the defence, not the shot choice, decides that, and a stricter gate without the
  backward recycle only moved the shots closer and raised the goal count (measured: a gate of 0.20
  put 99% of shots inside the box and the goals went from 4 to 15 per team). 11v11 is in band.
  The levers left are defensive: AI teammates never tackle (only the CPU-controlled player and the
  passive 285 mm step-in in `resolve_tackles` win the ball), while FIFA 12's teammate contain
  "will only launch a tackle when the opportunity is right". That is tackle resolution, outside
  this change.
- **World Class and Legendary finish above the on-target band** (5v5 64% and 73% on target,
  band 40-50%; Professional 48%). Narrowing the finishing spread brought them into the band but
  left 11v11 World Class level with Professional over three seeds, so the spread was kept: FIFA's
  own top levels are described as near-automatic finishers ("the AI has a 100% scoring and passing
  rate" on World Class, FIFA 12; Legendary 50-62% shot accuracy in a FIFA 17 CPU-versus-CPU test).
- **11v11 adjacent levels are close in three seeds.** 11v11 scores about one goal a match, so six
  matches cannot separate neighbours on goals: at the round-6 preset's seeds 1-3 Semi-Pro v
  Amateur is -0.17 goals and World Class v Professional has 46% of the shots; over seeds 1-6 all
  five pairings have the right sign on goals, shot share and xG share. Legendary against Amateur
  and every 5v5 pairing separate clearly at three seeds.
- **Punishment after errors does not rise with the level.** In equal matches a high level's share
  of high turnovers turned into shots falls (above); the coordinator's baseline found the same.
  A FIFA-based fix was tried: in the counter-attack window after winning the ball, a level takes a
  chance at the gate without patience with probability 0 / 0 / 0.35 / 0.70 / 0.90 (FIFA 12: on
  World Class "if you make a mistake and the CPU catches you out, they score approx 2 times out
  of 3"), with Semi-Pro's inventive passes cut back. On the same 3-seed ladder it flipped 5v5 World
  Class v Professional to -0.67 goals and three 11v11 pairings to the wrong sign, so it was
  reverted; it needs the counter-attack phase to carry more of the attack first.
- **11v11 shots from outside the box are now below the band** (0-11% against 20-35%; 5v5 14-57%
  against 10-25%). The gate puts a 20-25 m central shot (xG 0.04-0.06) below every level's gate
  except for 80+ shooters. The keeper report's recommendation 23 (long shots for good long-range
  shooters or when there is no forward pass) is the next step; it adds shots, which 5v5 cannot
  afford until its volume falls.
- **The human side's own kicks carry no CPU error, by design** (a person's error comes from his
  stick, power bar and assistance). The auto-piloted human side in the baseline preset therefore
  finishes more accurately than a CPU side at the same level; the larger human/CPU gap (report
  row 5) is the physics and contact work.
- **On-target counting** is decided at the kick from a gravity-only flight; curl and dip can carry
  a shot counted wide or high into the goal, so a few goals per batch come from shots counted off
  target.
- **No per-level "time to pressure" metric yet.** Counter-press share, tackles, interceptions and
  shot distance stand in for it until the analytics work adds closing-down time, pass-risk mix and
  xG.
- **Values off the axis line are measured, not sourced.** The shot gate, patience, aim, mis-hit
  share, shot / pass / pace error, first touch, tackle window and run frequency have no FIFA
  numbers; they were set so each level beats the one below it and the shot and on-target bands are
  met, and the keeper's extra latency at Amateur and Semi-Pro was cut from the line's 3 / 2 ticks
  to 2 / 1 because the old +3 let half of Easy's on-target shots in.
