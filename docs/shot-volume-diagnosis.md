# 5v5 shot volume and on-target share: diagnosis and experiments

Status: diagnosis only. No gameplay change was committed here; the recommendation was implemented
on the one player model in [`shot-volume-fix.md`](shot-volume-fix.md). Work stopped once format-specific knobs
were ruled out: a player has to behave the same way in both formats, and only the pitch, the number
of players and the rule book may differ. Shot volume will be redone on the unified model once the
`is_5v5` branches are gone. This file records what was measured, so that work does not have to start
from zero.

Starting point: `f2da888` (main, PR #31). CPU vs CPU, same level both sides, 10-minute matches,
values per team. Unless a row says otherwise, numbers are seeds 1-3, and on-target shares are pooled
(on-target shots divided by all shots), not the mean of per-team ratios the analyze `.md` prints.
Bands (`docs/match-analytics-ladder-top-levels.md`): 5v5 8-12 shots and 40-50% on target; 11v11 4-7
shots and 45-55% on target.

## Starting numbers

| format | level | shots | on target | goals | xG per shot | fouls |
|---|---|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 18.7 | 38% | 2.00 | 0.163 | 0.33 |
| 5v5 | Semi-Pro | 18.8 | 49% | 5.00 | 0.228 | 0.17 |
| 5v5 | Professional | 18.3 | 52% | 2.67 | 0.217 | 1.00 |
| 5v5 | World Class | 13.2 | 63% | 2.67 | 0.218 | 1.67 |
| 5v5 | Legendary | 9.3 | 77% | 3.50 | 0.248 | 2.66 |
| 11v11 | Amateur | 7.8 | 45% | 1.33 | 0.184 | 1.00 |
| 11v11 | Semi-Pro | 6.5 | 49% | 1.83 | 0.234 | 1.17 |
| 11v11 | Professional | 7.8 | 45% | 1.17 | 0.209 | 1.00 |
| 11v11 | World Class | 6.2 | 43% | 0.83 | 0.182 | 1.17 |
| 11v11 | Legendary | 5.3 | 59% | 1.17 | 0.180 | 1.83 |

Over more seeds, 5v5 Professional / World Class / Legendary: seeds 1-6 18.8 / 13.1 / 9.2 shots, 52 /
59 / 71% on target, 0.83 / 1.92 / 1.83 fouls; seeds 1-12 18.8 / 13.0 / 9.8 shots, 50 / 56 / 71% on
target, 0.87 / 1.33 / 1.75 fouls. 11v11 Professional (7.8) is also just above its band.

## Tools

- `sim/psfc-replay/examples/shotdiag.rs` (kept). For each shot it records origin, distance, chance
  quality (`ai::shot_quality_pm`), whether it was on target at the kick, the outcome, how the
  possession began (restart kind, turnover, loose ball, keeper), the possession's age and the passes
  in it. For each possession it records start kind and depth, duration, passes, shots, whether the
  carrier got within 14 m (5v5) or 18 m (11v11) of goal, and how the possession ended. A possession
  passes to the other side when that side holds the ball for 10 ticks, plays it, or takes a restart.
- Temporary counters in the CPU's shot block (reverted) gave the decision funnel: decision beats in
  range, chances at the gate, sure chances, declines, declines that produced a back pass, passes to a
  better-placed mate, and shots taken.

## Diagnosis

### 1. The 5v5 attack reaches a shooting chance about three times as often as 11v11

| per team, 10 min (seeds 1-3) | 5v5 Am | 5v5 Semi | 5v5 Pro | 5v5 WC | 5v5 Leg | 11v11 Pro | 11v11 Leg |
|---|---:|---:|---:|---:|---:|---:|---:|
| possessions | 41.7 | 50 | 52.8 | 59 | 61 | 56.8 | 52.5 |
| possessions reaching a chance at the gate | 52% | n/m | 44% | n/m | 25% | 14% | n/m |
| ... of which ended with a shot | 73% | n/m | 64% | n/m | 51% | 76% | n/m |
| chances at the gate per possession that reached one | 2.3 | n/m | 3.1 | n/m | 3.3 | 3.4 | n/m |
| chances at the gate | 48.7 | 53.5 | 71.0 | 50.3 | 49.0 | 27.7 | 14.8 |
| declined by the patience roll | 30.8 | 36.5 | 53.0 | 36.0 | 38.8 | 20.8 | 12.0 |
| shots from the shot decision | 17.8 | 16.5 | 17.5 | 14.3 | 9.8 | 6.8 | 2.8 |
| sure chances (q >= `shot_sure_quality_pm`) | 0.3 | 0.5 | 0.7 | 1.0 | 0.2 | 0.3 | 0.0 |

n/m: not measured.

- The possession count is about the same in both formats (53 against 57 per team at Professional),
  and so is the funnel after the first chance: about 75% of chances at the gate are declined, and
  64-76% of possessions that reach the gate still end in a shot. The difference is the share of
  possessions that reach the gate: 44% in 5v5 against 14% in 11v11.
- Geometry: a 5v5 turnover wins the ball about 38 m from the opponent's goal, against 62 m in
  11v11, and four outfielders cannot cover the space in front of goal. 93-97% of shots come from the
  controlled carrier.

### 2. Patience leaks, so neither the gate nor the take rate controls volume

- A declined chance is meant to be recycled ("the ball goes back out"). In practice the next chance
  comes within a second or two. A possession that reaches the gate gets 2.3-3.4 chances, so a 20-30%
  take rate compounds to a shot in about two thirds of those possessions.
- A decline produces the intended back pass only some of the time: Amateur 24.2 of 30.8 declines
  (79%), Professional 21.3 of 53.0 (40%), Legendary 9.0 of 38.8 (23%). Otherwise the carrier keeps
  the ball and rolls again on his next decision beat: every 21 ticks at Amateur, every 2 ticks at
  Legendary. In time, Legendary's 16% patience roll is the least patient of all levels.
- Once at the gate the attack is rarely dispossessed, so shots are only delayed: possessions get
  longer, not fewer shots. AI teammates never tackle (`docs/cpu-difficulty-levels.md`, follow-ups).
  The experiments below confirm this: halving the take rate or raising the gate barely changes
  volume.

### 3. Rebounds, restarts and the top levels' Teammate Contain are not the main cause

- Second shots in the same possession: 11% of shots at Amateur and Professional, 7% at Legendary.
  Shots within 3 s of the team's previous shot: 4-10%.
- Restarts: about 20-27% of 5v5 shots come from possessions that began with a restart. Kick-offs
  stand out at some levels: Semi-Pro 3.2 shots per team (17%), Legendary 1.5 (16%), Professional 1.3
  (7%). Corners give 0.2-1.2 shots per team and almost none on target.
- Shots by how the possession began, at Professional: turnover 11.5 (63%), loose ball 2.3, keeper
  0.8, restarts about 3.7. At World Class and Legendary, turnovers give 53-55% of shots. The second
  man wins the ball, but the shots come from his team's attack across the pitch (the possession
  starts about 39 m out), not from close range straight after the tackle.
- Possession structure: 5v5 Professional plays 3.7 passes per possession over 5.8 s; 11v11
  Professional plays 3.1 over 5.3 s. Futsal plays 5.7 passes per possession (FIFA Training Centre,
  2025 Women's Futsal World Cup).

### 4. On target at the top is execution error on foot shots from 8-10 m

- CPU foot-shot error: (105 - Shooting) x 11 mm (x 6 for a finesse shot) x 9
  (`CPU_SHOT_ERR_BASE_PM`) x `shot_err_pm`, scaled by distance / 11 m, as a uniform lateral error at
  the goal line. The aim point is at `shot_aim_pm` of the goal half-width. The lateral on-target
  chance is about 0.5 + (gap from the aim point to the post) / (2 x maximum error). It rises as the
  error falls or the shot gets closer, and is then multiplied by (1 - sky chance).
- World Class and Legendary have `shot_err_pm` 750 / 580 and `shot_sky_pm` 250 / 200, against
  Professional's 1000 / 300. Their 5v5 shots come from 9.2-9.8 m (Legendary: 92% from 6-12 m), so
  they put 59-77% on target.
- Headers do not go through the CPU error at all (`hdr_on_target` in `sim.rs`). Half of 11v11
  Legendary's shots are headers, against 16% of 5v5 Legendary's. A change to top-level foot-shot
  error therefore moves 5v5 far more than 11v11, which matters because 11v11 World Class is already
  at 43%.
- FIFA reference for the top levels: FIFA 17 CPU vs CPU (one match per level): Legendary 50-62% on
  target, World Class about 60% (`research_notes/Football laws and FIFA engine
  design/fifa_controls_and_difficulty.md`, Key Question 6). FIFA 14 CPU: 52% over 110 games
  (`match_flow_and_shot_selection.md`, Key Question 7). FIFA's top two levels finish about equally
  accurately, at about 50-60%.

### 5. 5v5 Legendary fouls are mostly sampling noise

Legendary 5v5 fouls per team: 2.66 on seeds 1-3, 1.83 on seeds 1-6 and 1.75 on seeds 1-12, which is
inside the 0.3-2.0 band over six seeds or more. A lever for later, not tested: the CPU lunges at the
man on a timer at every level. Legendary's `tackle_cadence` is 7 ticks, the fastest, although the
code comment calls the timed lunge a low-level trait. FIFA 12's Teammate Contain tackles "only ...
when the opportunity is right".

## Experiments (temporary environment-variable hooks, all reverted)

5v5 unless noted. Shots / on target are per team. Six-seed rows say so.

| # | knob | what it did | Am | Semi | Pro | WC | Leg |
|---|---|---|---|---|---|---|---|
| 0 | none (baseline) | | 18.7 / 38% | 18.8 / 49% | 18.3 / 52% | 13.2 / 63% | 9.3 / 77% |
| 1 | `shot_take_at_gate_pm` x 0.5 | take half as many chances at the gate | 17.0 / 38% | 14.0 / 38% | 17.2 / 56% | 10.5 / 54% | 9.5 / 67% |
| 2 | `shot_min_quality_pm` x 1.5 | stricter gate | 19.0 / 42% | 17.5 / 49% | 17.5 / 58% | 10.7 / 67% | 9.5 / 63% |
| 3 | sticky decline, 120 ticks | after a decline the team takes only a sure chance for 2 s | 15.0 / 36% | 14.5 / 57% | 12.3 / 46% | 6.8 / 51% | 5.5 / 67% |
| 4 | sticky decline, 180 ticks | same, 3 s | 11.8 / 35% | 12.5 / 48% | 11.2 / 46% | 7.2 / 42% | 5.0 / 77% |
| 5 | sticky decline, 300 ticks | same, 5 s | 11.7 / 37% | 8.8 / 51% | 10.3 / 44% | 7.5 / 62% | 4.8 / 79% |
| 6 | sticky decline, 12 decision beats | the window scales with the level's decision interval (Am 252 ... Leg 24 ticks) | 14.3 / 29% | 13.8 / 51% | 12.2 / 49% | 8.8 / 58% | 7.8 / 60% |
| 6b | same, seeds 1-6 | | 13.8 / 34% | 13.2 / 48% | 12.8 / 54% | 9.0 / 60% | 7.8 / 60% |
| 6c | same, seeds 1-12 (baseline 18.8 / 13.0 / 9.8) | | | | 12.4 / 51% | 8.9 / 56% | 8.1 / 67% |
| 7 | sticky decline, 15 beats | | 14.3 / 38% | 11.5 / 46% | 12.7 / 51% | 9.5 / 58% | 7.7 / 76% |
| 7b | same, 11v11 (baseline 7.8 / 6.5 / 7.8 / 6.2 / 5.3) | | 5.0 / 37% | 5.0 / 43% | 6.2 / 38% | 3.5 / 48% | 3.2 / 42% |
| 8 | sticky decline, 20 beats | | 11.8 / 42% | 13.7 / 44% | 11.2 / 46% | 7.2 / 51% | 7.3 / 84% |
| 9 | 15 beats + World Class / Legendary take 200, seeds 1-6 | | 13.3 / 36% | 11.2 / 53% | 13.8 / 55% | 8.7 / 60% | 8.0 / 66% |
| 10 | sticky until the ball goes back out (q < gate / 2, or out of range), at most 10 s, seeds 1-6 | | 16.8 / 36% | 15.1 / 44% | 13.0 / 50% | 9.2 / 55% | 6.2 / 69% |
| 11 | team-level patience roll held for 90 ticks, seeds 1-6 | stateless | 18.8 / 34% | 19.4 / 44% | 16.1 / 57% | 11.4 / 54% | 8.4 / 67% |
| 12 | team-level roll held for 15 decision beats, seeds 1-6 | stateless | 18.1 / 34% | 17.5 / 49% | 16.0 / 51% | 11.0 / 56% | 7.8 / 59% |
| 13 | receiver of a back pass takes only a sure chance for 120 ticks, seeds 1-6 | stateless | 19.4 / 34% | 17.2 / 47% | 19.5 / 53% | 12.2 / 64% | 8.8 / 62% |
| 14 | "take the moment": a sub-sure shot only within 30 ticks of the first chance at the gate, re-armed when the ball goes back out, seeds 1-6 | | 13.8 / 44% | 13.2 / 48% | 17.6 / 49% | 11.4 / 63% | 8.1 / 68% |

Other effects worth knowing:

- Row 2 moved the shots, it did not remove them. Shot distance fell from 10.1 to 8.3 m at
  Professional, the share outside the box from 24% to 1%, and goals rose from 2.67 to 7.00 per team.
- Row 6c lowered goals per team at Professional from 3.67 to 2.46 and at World Class from 2.79 to
  2.08. Legendary went from 3.25 to 3.08. Tackles won rose (Professional 18.0 to 20.3): the recycled
  ball gets won back. Passes per possession hardly moved (3.7 to 3.8-4.2), so the window turns shots
  into turnovers. It does not make possessions futsal-like.
- Ladder with row 6 (5v5, seeds 1-3; 11v11 played the identical matches). Before (ladder-top): Semi-Pro
  v Amateur +3.67, Professional v Semi-Pro +0.17, World Class v Professional +1.83, Legendary v World
  Class +1.33, Legendary v Amateur +8.00. With row 6:

| pairing | W-D-L | goal difference | shot share | xG share |
|---|---|---:|---:|---:|
| Semi-Pro v Amateur | 5-0-1 | +3.00 | 52% | 61% |
| Professional v Semi-Pro | 6-0-0 | +2.50 | 61% | 59% |
| World Class v Professional | 4-1-1 | +0.67 | 65% | 68% |
| Legendary v World Class | 3-0-3 | +0.83 (SD 4.8) | 54% | 52% |
| Legendary v Amateur | 6-0-0 | +6.83 | 67% | 77% |

  Every pairing stayed the right way up. Legendary v World Class was thin.
- Every sticky-decline variant (rows 3-10) needs memory. The CPU's `ai_memory` is not usable for
  this, because `ai::suggest_cpu_input` restores it after each call. The auto-pilot would therefore
  lack the window, and the 5v5 parity preset would show the auto-piloted side out-shooting the CPU.
  A rule like this has to live in `MatchState` and be written by the sim inside `tick`. The sim can
  infer the decision from the virtual user's own pure decision function, called with the tick the
  frame was built on: the auto-pilot builds its frame one tick before the sim increments `tick`.
- An on-target experiment (World Class / Legendary `shot_err_pm` 900 / 850, `shot_sky_pm` 290 / 280,
  together with row 6) was stopped before it finished. No numbers.

## Summary

**Root cause.** Shot volume is set by how many possessions reach a chance at the gate, not by the
gate or the patience roll. Once in range, the attack is rarely dispossessed (AI teammates never
tackle). The patience roll is re-drawn on every decision beat, and the recycle pass usually brings
the next chance within a second or two, so about two thirds of possessions that reach the gate end
in a shot at any take rate. Halving the take rate changed 5v5 shots by +2% to -26% per level
(Professional -6%); a gate 1.5 times stricter changed them by +2% to -19% (Professional -4%) and moved
them about 2 m closer. The leak is worst where decisions are fastest:
Legendary rolls every 2 ticks.

**Format dependence.** The mechanism is format-independent: 11v11 shows the same funnel (75% of
chances declined, 3.4 chances per possession that reaches one, 76% of those possessions shoot).
Only the geometry differs. A 5v5 turnover starts about 38 m from goal (11v11: 62 m) against four
defenders, so 44% of possessions reach the gate against 14%, and the same leak gives 5v5 about 2.6
times the shots.

**Recommendation, one rule for both formats.**

1. Make patience a decision per chance, not a dice roll per AI frame. After passing up a chance, the
   virtual user keeps possession and takes only a sure chance until the ball has gone back out of
   shooting range, or for a fixed number of its decision beats. This is FIFA's Chance Creation:
   Shooting, "Little": "The team will be patient, and only shoot if the opportunity is extremely
   good, opting to keep possession" (FIFA 09-12 manual text, `match_flow_and_shot_selection.md` Key
   Question 2). It also matches the FIFA CPU-vs-CPU "spam of passes" (Key Question 6).
2. Keep the rule's state in `MatchState`, written by the sim for CPU and auto-pilot frames alike, so
   parity holds.
3. Because the top levels' present volume depends on the leak (row 7b: 11v11 World Class and
   Legendary fall to 3.5 and 3.2), recalibrate the take rate and gate for both formats together. The
   monotone test allows World Class and Legendary to equal Professional.
4. The lever that separates the formats in the right direction without a format knob is defensive:
   AI teammates challenging a carrier in their own third. That cuts volume in proportion to the time
   the attack spends near goal, which is where 5v5 spends most of its possession.
5. For on-target, bring top-level foot-shot execution closer to Professional (FIFA: World Class
   about equal to Legendary at about 50-60%) and let the top levels finish better through placement
   (`shot_aim_pm` nearer the post). Because headers carry no CPU error, this moves 5v5 far more than
   11v11.
