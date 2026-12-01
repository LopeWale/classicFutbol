# Round 6, final: every level against the round-6 baseline

"Before" is the round-6 baseline (`docs/match-analytics-r6-baseline-*`, commit `11c87ab`, taken before any
gameplay change of round 6). "After" is the branch with all of it merged: five difficulty levels, one body
for all 22 players, the referee and Laws, and human / CPU parity (`docs/human-cpu-parity.md`). Every run is
`psfc-replay analyze --preset <p> --seeds 3 --seed-base 1 --minutes 10 --jobs 4 --compare
docs/match-analytics-r6-baseline-<p>.json`; the full reports are `docs/match-analytics-r6-final-{levels,ladder,parity,baseline}.{json,md}`.
Per team, per 10-minute match, 3 seeds. Three seeds move a ratio or a goal difference a lot; treat a
single cell as a sign, not a value.

## Do the five levels play differently? (CPU vs CPU, same level both sides)

Before: Semi-Pro played exactly the same match as Amateur, and Legendary exactly the same as World Class
(identical final hashes). After: no two levels play the same match.

| signature metrics past 2 standard errors of seed noise (of 24) | 11v11 before | 11v11 after | 5v5 after |
|---|---|---|---|
| Amateur to Legendary | n/a (three distinct levels) | 16 | 15 |
| Amateur to Semi-Pro | 0 (identical) | 13 | 10 |
| Semi-Pro to Professional | 15-16 | 8 | 7 |
| Professional to World Class | 2 | 6 | 4 |
| World Class to Legendary | 0 (identical) | 4 | 1 |

Tackle attempts, tackles won, interceptions, pass volume, through-ball share and counter-pressing all rise
from Amateur up in both formats. World Class to Legendary is the weakest step, and in 5v5 it is almost
invisible.

## Ladder (CPU vs CPU at different levels, the higher level's W-D-L and goal difference per match)

| pairing | 5v5 before | 5v5 after | 11v11 before | 11v11 after |
|---|---|---|---|---|
| Semi-Pro v Amateur | 3-0-3, 0.00 (same match) | **4-2-0, +3.67** | 3-0-3, 0.00 (same match) | **4-1-1, +1.00** |
| Professional v Semi-Pro | 0-0-6, **-5.33** | 3-1-2, +0.17 | 0-0-6, **-3.00** | **3-2-1, +0.50** |
| World Class v Professional | 3-2-1, +0.83 | **5-0-1, +2.00** | 2-4-0, +0.33 | 3-1-2, 0.00 |
| Legendary v World Class | 3-0-3, 0.00 (same match) | 3-0-3, 0.00 | 1-4-1, 0.00 (same match) | 2-0-4, 0.00 |
| Legendary v Amateur | 0-0-6, **-6.00** | **6-0-0, +8.50** | 1-0-5, **-3.00** | **4-0-2, +1.00** |

The inverted bottom of the ladder is fixed: Amateur no longer beats every higher level. **Still wrong:**
Legendary v World Class is level in both formats (in 11v11 Legendary loses 4 of 6 while taking 56% of the
shots and 55% of the xG), and 11v11 World Class v Professional is level. The parity step moved CPU-v-CPU play
(the CPU's controlled player no longer takes a plan role), and on the PR #30 build the 5v5 top was 5-1-0 for
Legendary and 4-0-2 for World Class; this is the next fix.

## Human path against the CPU (the same AI on the human code path; ratio human side / CPU side, 1 = parity)

| metric | 5v5 Pro | 5v5 WC | 11v11 Pro | 11v11 WC |
|---|---|---|---|---|
| shots | 3.70 -> **1.02** | 6.05 -> **1.03** | 6.24 -> 1.50 | 2.60 -> **0.97** |
| goals | 1.38 -> 0.70 | 3.11 -> 0.53 | 3.00 -> **1.00** | 0.20 -> 0.22 |
| possession (human side's share) | 58% -> **50%** | 59% -> **49%** | 59% -> **52%** | 65% -> **48%** |
| tackles won | 3.28 -> **0.91** | 2.90 -> **1.05** | 4.32 -> **0.91** | 2.04 -> **0.91** |
| contact it initiates | 3.78 -> **0.97** | 3.93 -> **0.95** | 2.34 -> **0.98** | 1.88 -> **1.06** |
| contact on its own carrier | 0.14 -> **1.02** | 0.20 -> **0.91** | 0.27 -> **0.91** | 0.38 -> **0.87** |

Pooled over six seeds the 11v11 Professional shot ratio is 1.04 (seeds 4-6 alone gave 0.79). Goals stay
under parity because the auto-pilot points its shots at a corner instead of tilting the stick the way Shot
Assistance reads a person's stick (`docs/human-cpu-parity.md`, "Not done"); a person's own shots are not
affected.

## Match numbers against FIFA's bands (CPU vs CPU, per team)

| | band | 5v5 before (Am / Pro / WC / Leg) | 5v5 after | 11v11 band | 11v11 before | 11v11 after |
|---|---|---|---|---|---|---|
| shots | 8-12 | 38.2 / 27.2 / 25.5 / 25.5 | 18.7 / 18.3 / 17.5 / 15.8 | 4-7 | 22.8 / 11.3 / 9.0 / 9.0 | 7.8 / 7.8 / 5.5 / 4.7 |
| on target % | 40-50 | 83 / 79 / 84 / 84 | 36 / 51 / 46 / 53 | 45-55 | 78 / 65 / 65 / 65 | 44 / 45 / 61 / 51 |
| goals | | 16.3 / 1.3 / 1.8 / 1.8 | 2.0 / 2.7 / 3.8 / 3.0 | | 4.8 / 0.5 / 0.2 / 0.2 | 1.3 / 1.2 / 0.8 / 1.2 |
| fouls | 0.3-2.0 | 0 / 0 / 0.17 / 0.17 | 0.33 / 1.0 / 1.5 / 2.0 | 0.3-2.0 | 0 / 0.17 / 0.17 / 0.17 | 1.0 / 1.0 / 1.8 / 2.5 |
| pass completion % | 79-90 | 92 / 87 / 88 / 88 | 84 / 85 / 87 / 88 | 78-91 | 91 / 79 / 78 / 78 | 79 / 74 / 74 / 76 |

11v11 shots are in band from Professional up and on-target shares are close to FIFA's ~50% (11v11 World
Class at 61% is three seeds of five-odd shots). 5v5 shot volume is halved but still about 1.5x the band.
Fouls are now judged and sit in band; 11v11 Legendary (2.5) is just above it. 11v11 pass completion at
Professional and above (74-76%) is a little under the band.

## Movement (CPU vs CPU)

Side flips per player-minute: 5v5 Professional 34.3 -> 33.5, World Class 36.1 -> 35.9; 11v11 Professional
21.7 -> 17.7, World Class 22.4 -> 17.4. The auto-piloted side, now moved by the virtual user's own layer:
5v5 56.5 -> 35.8, 11v11 31.9 -> 17.6. Maximum overlap depth in the CPU-v-CPU configs is 0-7 cm; the
auto-pilot configs reach 15 cm (8-11 cm before).

## Open

- Legendary v World Class level in both formats; 11v11 World Class v Professional level.
- Auto-pilot shooting (goals ratio 0.5-0.7 at equal shots and xG).
- 5v5 shot volume about 1.5x the band; 11v11 pass completion at Professional and up a few points under it.
- Not modelled: injuries, the handball option, Rush's running penalty.

## Update: the top of the ladder and the auto-pilot

After this summary was written, two more changes landed (`docs/cpu-difficulty-levels.md`, "The top of
the ladder"; `docs/human-cpu-parity.md`, the two follow-ups): from World Class the CPU's virtual user
calls Teammate Contain near its own goal (World Class its own third, Legendary its own half; two
thirds of that in 5v5), and the auto-pilot shoots through Shot Assistance like a person, carrying the
human side's AI execution error. Levels below World Class replay identically. Ladder, seeds 1-3
(`docs/match-analytics-ladder-top-ladder.md`; seeds 4-6 in `docs/cpu-difficulty-levels.md`):

| pairing | 5v5 r6-final | 5v5 now | 11v11 r6-final | 11v11 now |
|---|---|---|---|---|
| Semi-Pro v Amateur | 4-2-0, +3.67 | 4-2-0, +3.67 | 4-1-1, +1.00 | 4-1-1, +1.00 |
| Professional v Semi-Pro | 3-1-2, +0.17 | 3-1-2, +0.17 | 3-2-1, +0.50 | 3-2-1, +0.50 |
| World Class v Professional | 5-0-1, +2.00 | 4-1-1, +1.83 | 3-1-2, 0.00 | **4-2-0, +1.17** |
| Legendary v World Class | 3-0-3, 0.00 | **5-1-0, +1.33** | 2-0-4, 0.00 | **4-1-1, +0.67** |
| Legendary v Amateur | 6-0-0, +8.50 | 6-0-0, +8.00 | 4-0-2, +1.00 | 5-0-1, +1.50 |

Over seeds 1-6 Legendary v World Class is 10-1-1 (+1.25 goals a match) in 5v5 and 6-4-2 (+0.42) in
11v11, and every pairing is ahead on goal difference. Still thin at six matches: 5v5 World Class v
Professional on seeds 4-6 (-0.17 goals with 63 % of the shots), 11v11 Professional v Semi-Pro's shot
share on seeds 1-3 (41.8 %). World Class to Legendary now differs in 4 of 24 signature metrics in both
formats (5v5 was 1); Professional to World Class in 5v5 in 9 (was 4).

Same-level CPU vs CPU, per team: 5v5 shots World Class 13.2 and Legendary 9.3 (from 17.5 and 15.8;
Legendary now in the 8-12 band), on target 61 % and 77 % (above the 40-50 % band); 11v11 shots 6.2
and 5.3 (in band). Fouls: 5v5 Legendary 2.7 per team (above the 2.0 band edge), 11v11 Legendary 1.8.

Parity at Professional (human-path side / CPU side): 11v11 over 12 seeds shots 1.14, goals 0.79,
xG 0.99, possession 50.1 %, tackles won 0.96, contact 0.95 / 0.95; 5v5 over six seeds shots 1.10,
goals 1.05, xG 1.10, possession 49.7 %, tackles won 1.04, contact 0.99 / 1.15.

Open: 5v5 shot volume at Amateur to Professional (about 18 per team, 1.5x the band) and the 5v5 World
Class and Legendary on-target share; the auto-pilot's set pieces still aim the CPU's ray; the
auto-pilot keeps no off-ball memory between ticks.
