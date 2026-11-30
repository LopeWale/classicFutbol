# Match analytics baseline, round 6: difficulty levels, human-path parity, referee and shots

This is the "before" every gameplay change of round 6 is judged against. It was taken at commit **`11c87ab`** ("five FIFA difficulty levels ..."), whose gameplay is identical to the PR #28 head: the `baseline` preset reproduces all 15 final hashes and every shared metric of `docs/match-analytics-fifa-calibration.json` bit for bit. Only `psfc-replay` changed (still read-only on `psfc-sim`). Every number below is per team over 3 seeds x 10-minute matches unless stated; at `--minutes 10` a "per 10 minutes" rate equals the per-match count, because the match clock only runs in open play.

## Summary in play terms

**Which levels can be told apart today: three, not five, and the order is wrong at the bottom.** Semi-Pro plays exactly the same match as Amateur, and Legendary exactly the same as World Class (identical final hashes on every seed, both formats), as expected at `11c87ab`, where the difficulty workstream has not tuned them yet.

- **Amateur/Semi-Pro against Professional is a large, clear step**, 15-16 of 24 signature metrics beyond two standard errors of seed noise. The Amateur CPU never plays a through ball (0% of passes against 38-47%), almost never lofts one (0.4-1.6% against 14-26%), plays shorter (9.3 against 13.4 m in 5v5, 12.6 against 17.0 m in 11v11), completes more (92% against 87% in 5v5, 91% against 79% in 11v11), closes down more slowly (0.57 s against 0.38-0.48 s from a reception to a defender within 2 m) and shoots and scores far more: **16.3 goals per team in a 10-minute 5v5 match** (0.43 goals per shot, 2.5 times the shots' xG) and 4.8 in 11v11, against 1.3 and 0.5 at Professional.
- **Professional against World Class is barely visible.** 11v11: 2 of 24 metrics past two standard errors (World Class wins 5.5 tackles per team against 2.5, and lets 68% of receptions go unpressed against 61%), about what chance gives over 24 tests. 5v5: 6 of 24. World Class closes down faster (0.37 against 0.48 s), wins more tackles (5.2 against 1.5), passes more often (162 against 141) and holds 2.2 points more SoT; shots, xG per shot and goals are the same within noise.
- **Interceptions separate only in 11v11** (Amateur 10.2, Professional 22.3, World Class 21.3 per team), not in 5v5 (8.5, 12.7, 11.8). **Tackles won do not rise with the level**: 4.0, 1.5, 5.2 (5v5) and 4.3, 2.5, 5.5 (11v11), with Professional lowest.
- **Higher levels punish errors less, the opposite of FIFA.** In 11v11, 81% of the Amateur CPU's turnovers won in the opponent's half lead to a shot within 10 s, 41% at Professional and 35% at World Class (5v5: 98%, 63%, 82%).

**Ladder (CPU vs CPU at different levels, higher level's point of view, both orientations pooled so home advantage cancels, 6 matches per pairing):**

| pairing | 5v5 W-D-L, goal diff, shot share, xG share | 11v11 W-D-L, goal diff, shot share, xG share |
|---|---|---|
| Semi-Pro vs Amateur | 3-0-3, +0.00, 50%, 50% (same match mirrored) | 3-0-3, +0.00, 50%, 50% (same match mirrored) |
| Professional vs Semi-Pro | **0-0-6, -5.33**, 43%, 39% | **0-0-6, -3.00**, 17%, 17% |
| World Class vs Professional | 3-2-1, +0.83, 52%, 53% | 2-4-0, +0.33, 48%, 49% |
| Legendary vs World Class | 3-0-3, +0.00, 50%, 50% (same match mirrored) | 1-4-1, +0.00, 50%, 50% (same match mirrored) |
| Legendary vs Amateur | **0-0-6, -6.00**, 44%, 38% | **1-0-5, -3.00**, 19%, 17% |

The CPU at Amateur and Semi-Pro beats every higher level, heavily: Legendary loses 11 of 12 matches against Amateur and takes under a fifth of the shots in 11v11. Only World Class over Professional has the right sign, and it is small (+0.83 and +0.33 goals). So a person who lowers the level to Amateur gets the strongest attacking CPU in the game. (The mirrored identical-level rows also show why both orientations are needed: in 5v5 at Amateur level the away side outscored the home side by 4.67 goals per match on all three seeds.)

**Human-path parity (the same AI driving one side through the human code paths, against a CPU side of the same level; ratio = human-path side / CPU side, both orientations pooled):**

| | 5v5 Professional | 5v5 World Class | 11v11 Professional | 11v11 World Class |
|---|---:|---:|---:|---:|
| shots | **3.70** (41.3 v 11.2) | **6.05** (42.3 v 7.0) | **6.24** (26.0 v 4.2) | **2.60** (18.2 v 7.0) |
| shots on target | 4.19 | 6.55 | 5.30 | 1.85 |
| goals | 1.38 | 3.11 | 3.00 | **0.20** (0.67 v 3.33) |
| xG | 2.63 | 5.17 | 3.58 | 0.86 |
| possession | 1.36 (58%) | 1.43 (59%) | 1.46 (59%) | 1.86 (65%) |
| tackles won | 3.28 | 2.90 | 4.32 | 2.04 |
| interceptions | 1.55 | 1.87 | 1.32 | 1.08 |
| contact episodes it initiates | 3.78 | 3.93 | 2.34 | 1.88 |
| contact episodes on its own carrier | **0.14** | 0.20 | 0.27 | 0.38 |
| contact episodes of its controlled player | 1.06 | 1.11 | 1.12 | 1.05 |

The human-path side takes 2.6-6.2 times the shots, wins 2-4.3 times the tackles, runs into opponents 1.9-3.9 times as often and has its own carrier touched only 0.14-0.38 times as often as the CPU side. The one exception in outcome is 11v11 World Class, where it holds 65% of the ball and 2.6 times the shots but concedes 3.33 goals against 0.67 scored on near-equal xG (1.59 against 1.84): the CPU side's fewer chances are better ones. This is the report's divergence row 1 in numbers, now at both levels and in both orientations.

**Out of band (per team, 10-minute match; full per-config tables in each preset's file):**

- **Too many shots almost everywhere**: every side of every same-level CPU-vs-CPU match is above the band, 24-41 shots in 5v5 against 8-12 and 7.3-25 in 11v11 against 4-7 (Amateur 36-41 and 20-25). The only CPU-vs-CPU sides inside the band are 11v11 Professional and Legendary sides being outplayed by the Amateur CPU (4.7-7 shots). CPU sides facing an auto-piloted side take 5-13 (5v5) and 2.7-7.3 (11v11); the auto-piloted sides take 40-43 and 16-26.
- **Shots on target far too accurate**: 71 of the 76 sides of the levels, ladder and parity presets are above the band; CPU-vs-CPU 5v5 sides put 76-91% on target against 40-50%, 11v11 sides 51-89% against 45-55% (only a few World Class and Professional 11v11 sides are inside).
- **Almost no fouls and no cards**: CPU sides commit 0-0.67 fouls per match (band 0.3-2.0), with 0 in 44 of the 60 same-level and ladder rows below the band, and there was **one yellow card in 180 CPU-vs-CPU team-matches**. Only auto-piloted sides reach 0.67-1.67 fouls and 0.33 yellows. No red card and no penalty in any of the 114 distinct matches.
- **Pass completion** is inside the band for Professional and World Class 5v5 (85.8-89.4%) but mostly high for the Amateur CPU (89-93% in 5v5, up to 93% in 11v11); 11v11 Professional and World Class sit at the band's floor (77.6-80.8%, several just below 78), and auto-piloted matches drag both sides to 70-79%.
- Not banded but notable: 55-72% of Professional and World Class shots come from outside the box (the keeper report's band is 10-25% in 5v5 and 20-35% in 11v11), and keepers hold the ball in their hands for at most 2.5 s, never near the six- or eight-second limits.

## How to rerun and compare

```sh
cd sim
cargo build --release -p psfc-replay
# each preset: 3 seeds x 10 minutes from seed 1; --jobs 2 on the shared 4-core machine
./target/release/psfc-replay analyze --preset levels --seeds 3 --seed-base 1 --minutes 10 --jobs 2 \
    --json /tmp/after-levels.json --md /tmp/after-levels.md \
    --compare ../docs/match-analytics-r6-baseline-levels.json
# same for --preset baseline | ladder | parity (or --preset levels,ladder,parity in one run:
# configs shared by two presets run once)
# recompute summaries of saved reports without re-running matches, e.g. one combined summary:
./target/release/psfc-replay summarize --json ../docs/match-analytics-r6-baseline-levels.json \
    --json ../docs/match-analytics-r6-baseline-ladder.json --md /tmp/levels-ladder.md
```

`--compare` pairs reports by config id and prints a before/after table of every teams-mean metric plus whether the final hashes are identical; older `easy`/`normal`/`hard` ids now pair with `amateur`/`professional`/`world_class`, so `docs/match-analytics-fifa-calibration.json` and earlier baselines still compare. Results do not depend on `--jobs`.

Wall times on the shared 4-core machine with `--jobs 2` while other agents were building: baseline 100 s (15 matches), levels 270 s (30), ladder 530 s (60), parity 189 s (24), 18 minutes for all four; the committed files come from an identical re-run under heavier load (149, 376, 748 and 397 s, 28 minutes; the wall time is recorded in each JSON). One 10-minute match costs about 8 s of CPU in 5v5 and 17 s in 11v11.

## Files

| file | contents |
|---|---|
| `docs/match-analytics-r6-baseline-baseline.{json,md}` | the unchanged `baseline` preset (5 configs) with the new metrics |
| `docs/match-analytics-r6-baseline-levels.{json,md}` | CPU vs CPU, same level both sides, all five levels, 5v5 and 11v11 (10 configs) and the level-distinctness summary |
| `docs/match-analytics-r6-baseline-ladder.{json,md}` | each adjacent pairing and Legendary vs Amateur, both orientations, both formats (20 configs) and the ladder summary |
| `docs/match-analytics-r6-baseline-parity.{json,md}` | auto-piloted Professional and World Class against the CPU at the same level, and the mirror, both formats (8 configs) and the parity summary |

Each `.json` keeps every seed's metrics (`per_seed`), the summaries (`summary`) and the definitions; each `.md` starts with the summaries, then the per-config tables, the reference bands with their sources, and the definition of every metric.

## What is measured (round 6)

All per side, exact definitions in each file's "Metric definitions":

- `def.*`: tackle attempts (tackle and slide onsets plus the AI's action-less step-in wins) and tackles won, interceptions (an opponent's open-play pass whose next owner, or first-time kicker, is this side) and the sim's own interception events.
- `press.*`: closing-down time from an opponent's reception to the first tick one of this side's players is within 2 m of the carrier (mean, median, share of receptions released before anyone got there) and the pressure share of opponent carrier ticks.
- `pass.*`: the open-play pass mix by the passer's kick kind (ground, through, lofted), StatsBomb switches (at least half the pitch width across), forward share (within 75 degrees of the attacking direction), intended length, completion overall and by type, clearances and restart passes.
- `shot.*`: shots, SoT%, shot distance, share from outside the box, xG per shot and per side from the Soccermatics distance/angle logistic model fitted on Wyscout's public Premier League 2017/18 data (penalties 0.8), goals per shot.
- `punish.*`: turnovers won in the opponent's half and the shots and goals within 10 s of them.
- `ref.*`: fouls by kind, yellow and red cards, fouls per yellow, penalties awarded and conceded, advantages, from the existing events. The kind comes from `foul_kind` in `analytics.rs` (challenge, double touch, other); new referee event kinds are added there.
- `contact.*`: opponent pairs closer than 0.82 m counted once per episode, split by carrier and off-ball, by which side's body closed faster, and by whether the controlled player was involved.
- `gk.hands.*`: the keeper's ball-in-hands holds (count, mean, maximum, longer than 6 s and 8 s).

## Caveats

- Three seeds per configuration. With 24 signature metrics a two-standard-error test flags about one metric by chance, so 2 of 24 (Professional to World Class in 11v11) is not evidence of a difference.
- In same-level matches the pressing metrics mix both sides' levels: a team that passes quickly lets more receptions go "unpressed" whatever the defence does, which is why the pressure share falls with level while closing down gets faster. The ladder and parity presets separate attack from defence.
- The xG model is fitted on real Premier League shots; it rates headers like foot shots and is clamped beyond 40 m. It measures shot quality, not the sim's finishing, so goals per shot against xG per shot shows how far finishing and keeping are from real football.
- A pass deflected by a defender on its way to a team-mate counts as completed (the next owner decides), and pass length is to the intended target.
- Contact episodes include legal shoulder contact (a mutual jostle rests at 0.58 m); they measure how often bodies meet, not fouls.
