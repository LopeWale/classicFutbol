# Shot volume and on-target share on the one player model

Status: implemented on top of the one player model (`098e3ee`), in four steps, each a format-free
rule or a `LevelProfile` value, and a fifth that restored the two thin ladder steps (Legendary v
World Class, Professional v Semi-Pro; [step 5](#step-5-the-two-thin-ladder-steps-legendary-v-world-class-professional-v-semi-pro)). Nothing branches on the head count, the pitch size or the rule
book; `tests/one_model.rs::no_format_branch_in_sim_source` still passes. The diagnosis behind it is
[`shot-volume-diagnosis.md`](shot-volume-diagnosis.md); this file is what was done about it.

Bands (per team, 10-minute match, `docs/cpu-difficulty-levels.md`): 5v5 8-12 shots and 40-50% on
target; 11v11 4-7 shots and 45-55% on target. FIFA's own top levels finish about equally well, at
about 50-60% on target (FIFA 17 CPU against CPU, one match per level: Legendary 50-62%, World
Class about 60%; FIFA 14 CPU 52% over 110 games; `research_notes/Football laws and FIFA engine
design/fifa_controls_and_difficulty.md`, Key Question 6, and `research_notes/FIFA keeper recovery
contact and flow/match_flow_and_shot_selection.md`, Key Question 7).

## What changed and why

### 1. Patience per chance, not a dice roll per frame (`ai.rs`, `sim.rs`, `state.rs`, `input.rs`)

The diagnosis found that volume was set by how many possessions reach a chance at the gate, not by
the gate or the take rate, because the patience roll was redrawn on every decision beat: a
possession that reached the gate got two to three chances, so about two thirds of them ended in a
shot at any take rate (`shot-volume-diagnosis.md`, findings 1 and 2).

FIFA's team tactic Chance Creation: Shooting describes the behaviour the CPU needs: "Little - The
team will be patient, and only shoot if the opportunity is extremely good, opting to keep
possession. Long shots will be rare" (FIFA 09 manual text, unchanged in the FIFA 10-12 tactics
screen; [The Game Reviews, FIFA 09 Custom Tactics](https://www.thegamereviews.com/article-781-fifa-09-custom-tactics.html)).
Community tuning of FIFA 12's CPU used the same lever: lower "Chance Creation - Shooting" so "the
AI try and work around the ball more" ([Operation Sports, Official FIFA 12 Custom Team Tactics
Thread](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/449270-official-fifa-12-custom-team-tactics-thread)).
In FIFA 14 the CPU was "programmed to not shoot unless it has no one to pass to or the ball is
going in the back of the net" ([Operation Sports, CPU Shot frequency](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/667041-cpu-shot-frequency-ps4)).

The rule: when the virtual user passes up a chance at the gate (the level's patience roll), its
team keeps the ball and takes only a sure chance (`shot_sure_quality_pm`) until the ball has gone
back out of shooting range, or until `SHOT_PATIENCE_BEATS` of the virtual user's own decision beats
have gone by. A sure chance is still taken; anything less is recycled like any declined chance,
by the safest square or backward pass. The window is counted in decision beats, so a level that
decides more slowly waits longer in time.

- **Shooting range** is goal-relative: the ball beyond the CPU's 30 m limit, or where even an
  open, unpressured shot (`ai::goal_mouth_quality_pm`, the goal-mouth angle part of
  `shot_quality_pm`) would be worth less than half the level's gate (`SHOT_PATIENCE_RANGE_PM`).
  For Professional that is about 23 m out centrally. The goal frame is the same in every format,
  so this is one rule; the shorter Rush pitch keeps more of the ball's travel inside it.
- **State** is `MatchState::shot_patience` (per side: `0` none, `k >= 1` patient with `k - 1`
  beats gone). Serialized with `#[serde(default)]`, hashed only when non-default.
- **Who writes it.** The virtual user cannot keep memory: `ai::suggest_cpu_input` (the auto-pilot,
  "sim to end") restores the AI memory after every call. So the virtual user reports what its
  patience did in bits 8-9 of its frame's `reserved` word (arm, beat, end;
  `input::RESERVED_PATIENCE_*`), and `MatchSimulation::update_shot_patience` writes the state
  inside the tick, for a CPU side and an auto-piloted human side alike. The bits travel with a
  recorded frame, so replays reproduce them. A person's frame is ignored. A side that loses the
  ball, or whose opponent restarts play, is no longer patient.

### 2. AI teammates on the carrier challenge him in their own third (`ai.rs`, `sim.rs`)

Only the controlled player (a person's or the virtual user's) started a tackle; an AI teammate won
the ball only when a carrier dribbled it into his feet (`docs/cpu-difficulty-levels.md`,
follow-ups). FIFA 12's Teammate Contain mate "will only launch a tackle when the opportunity is
right" ([FIFA 12 PC manual](https://eaassets-a.akamaihd.net/eahelp/manuals/fifa-12-manuals_PC.pdf)),
and FIFA 12's containing player waits "to intercept potential passes or pick up a ball that the
dribbler's given a bad touch" (Aaron McHardy, [GamingBolt, 2011](https://gamingbolt.com/fifa-12-mega-interview-with-lead-gameplay-director-aaron-mchardy)).

The rule (`ai::ai_teammate_challenge`): an AI engager already on the carrier (the team plan's
committed presser or the Teammate Contain mate), while the ball is within a third of the pitch
length of his own goal line, starts the controlled player's standing tackle (`Tackling`, 13 ticks)
on the same reading the virtual user's defender uses: the ball four ticks ahead will sit within the
level's `tackle_window_mm` of his boot, he faces it, and he is not behind the carrier. Resolution
and refereeing are the shared contact model. Only existing engagers may challenge, so the engager
cap (one presser plus at most one contain man) and the recovery line are untouched. The level is
the side's AI level, so a human side's AI teammates challenge as a Professional CPU side does.

Measured, the rule fires rarely, because AI engagers are seldom within reach of the ball: with the
opponent's carrier in the defenders' own third (5v5 Professional, seeds 1-3), an AI presser is
committed in 9% of the ticks and his boot is within 0.5 m of the ball four ticks ahead in under 1%
of those; the controlled player is the engager most of the time. With and without the rule
(everything else equal, seeds 1-3) tackles won moved by less than three a match either way and
shot volume stayed within the seed noise. Two stronger forms were tried and dropped: letting any AI
outfielder challenge added nothing measurable, and closing the engagers to the level's contain
distance in the own third added 3-6 tackles a match at Professional and Legendary but raised 5v5
Legendary's three-engager ticks from 0.05% to 0.29% of carrier ticks. So the cut in volume comes
from patience, and this rule only gives the AI engagers the same timed challenge the controlled
player has. `defending.rs::teammate_contain_never_yields_three_engagers` still counts zero
three-engager ticks.

### 3. Top-level execution closer to Professional, finishing through placement; headers carry the level's error (`ai.rs`, `sim.rs`)

World Class and Legendary finished with far less error than Professional (shot error 750 / 480
against 1000, mis-hit share 250 / 170 against 300), which put 60-64% of their 5v5 shots and 64%
of 11v11 Legendary's on target. FIFA's top two levels finish about equally well, at about 50-60%
on target (FIFA 17 CPU against CPU, 15-minute halves: Legendary shot accuracy 50-62%, World Class
on target in 3-10 of 5-16 shots, Professional 1-9 of 6-16, [Operation Sports, FIFA 17 CPU vs CPU
sliders](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-sliders/823047-fifa-17-cpu-vs-cpu-sliders)),
and FIFA 14's CPU put 52% on target over 110 games (`match_flow_and_shot_selection.md`, Key
Question 7). FIFA keeps finishing error apart from the decision to shoot: the CPU Shot Error slider
"Increases/reduces the amount of error applied to a ... team's normal shots" (EA's slider text,
FIFA 12 onward), and setting it to 0 did not make the FIFA 14 CPU shoot more ([Operation Sports,
CPU Shot frequency](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/667041-cpu-shot-frequency-ps4)).
FIFA 14's CPU, "when the CPU does shoot they are highly likely to score" (same thread): a good
finisher beats the keeper, he does not just hit the target.

So execution moved toward Professional's and the top levels finish better through placement:

| knob | Professional | World Class before → after | Legendary before → after |
|---|---:|---:|---:|
| `shot_err_pm` (lateral error, permille of Professional's) | 1000 | 750 → 800 | 480 → 600 |
| `shot_sky_pm` (mis-hit over the bar, permille) | 300 | 250 → 260 | 170 → 250 |
| `shot_aim_pm` (aim point, permille of the goal half-width) | 780 → 800 | 810 → 870 | 830 → 900 |

With a uniform lateral error E at the goal line and the aim point a gap g inside the post, a shot
is on target laterally with probability about 0.5 + g / 2E. Moving the aim toward the post shrinks
g as the error shrinks, so the top levels' on-target share stays close to Professional's while
their on-target shots sit nearer the post, where the keeper saves fewer. Every axis is still
monotone (`level_profiles_are_indexed_by_level_and_monotone_on_every_axis`).

Headers carried no CPU error at all (`hdr_on_target` in `sim.rs`), so the many 11v11 headers were
finished alike at every level. A header's own attribute aim error (14 mm per point of Shooting
below 110, at the target) is now scaled by the level's shot error relative to Professional
(`ai::header_error_pm`, `shot_err_pm` permille): Professional and the auto-pilot head as before,
Amateur misses 1.6 times as wide and Legendary 0.6 times. The foot shot's calibration base (9x
the attribute error, `CPU_SHOT_ERR_BASE_PM`) and its distance growth are not applied: Professional's
headers were already on target less often than its foot shots (11v11, seeds 1-3, patience only:
about 3 of 11 headers against 16 of 25 foot shots, blocks included), and applying the 9x base put
11v11 Amateur at 17% on target in a trial run. A person's header carries
none, as a person's shot carries none.

### 4. Take rate, gate and patience window recalibrated for both formats together (`LevelProfile`)

With patience a decision per chance, the take rate and gate no longer need to fall with the level
to hold volume down, and the top levels' old values (which leaned on the leaking per-frame roll)
left 11v11 World Class and Legendary below four shots a match once patience held. One set of values
for both formats, through `LevelProfile`:

| knob | Amateur | Semi-Pro | Professional | World Class | Legendary |
|---|---:|---:|---:|---:|---:|
| `shot_take_at_gate_pm` | 300 → 250 | 250 → 200 | 200 | 180 → 200 | 160 → 200 |
| `shot_min_quality_pm` (gate) | 60 | 75 | 90 | 105 → 90 | 120 → 90 |
| `shot_sure_quality_pm` | 300 | 300 | 320 | 340 → 280 | 360 → 280 |
| `shot_aim_pm` | 700 → 680 | 740 → 720 | 780 → 800 | 810 → 870 | 830 → 900 |
| `shot_err_pm` | 1600 | 1400 → 1450 | 1000 | 750 → 800 | 480 → 600 |
| `SHOT_PATIENCE_BEATS` (all levels) | 16 | 16 | 16 | 16 | 16 |
| shooting range for the window (all levels) | half the gate | | | | |

- Amateur stays the least patient level (take 250), as FIFA's low levels shoot on sight; from
  Semi-Pro up one take rate, 200. The monotone test allows equal neighbours.
- World Class and Legendary keep Professional's gate and take a clear chance (xG proxy 0.28 and
  up) without hesitating. FIFA 14 players: "Bump up the difficulty to legendary, believe me
  they'll shoot" (Operation Sports, CPU Shot frequency). Their selectivity now comes from the
  patience window: a passed-up chance is followed only by a sure one.
- The window: 16 decision beats (Amateur 336 ticks, Professional 144, Legendary 32 at their base
  decision intervals) and the ball back out of range below half the gate. Measured on the levels
  preset (seeds 1-3, 5v5 shots per team from Amateur to Legendary, old take rates and gates): 12
  beats with the range at the gate gave 18.8 / 15.7 / 13.3 / 8.0 / 6.8; 20 beats 19.5 / 18.2 /
  13.0 / 5.8 / 8.7 (the window mostly ended on range first); the range at half the gate gave
  14.0 / 12.0 / 11.2 / 7.5 / 7.7. 11v11 hardly moved with either: at 11v11 Semi-Pro every window
  ended on range or a lost ball before its twelfth beat. The committed values are the ones that
  kept every ladder step the right way up on both seed sets (below).
- Amateur, Semi-Pro and Professional aim 680 / 720 / 800 and Semi-Pro's shot error rose to 1450,
  so the finishing steps up the ladder stay even after the top levels' change. Professional's
  aim is the only Professional value that moved; the human side's AI teammates do not shoot
  through it (it is the virtual user's aim).

## Before and after

Measured with `psfc-replay analyze --preset levels|ladder|parity|baseline --seeds 3 --seed-base N
--minutes 10 --jobs 4`, compared with `--compare` against the one-model files
(`match-analytics-one-model-*.json`, commit `098e3ee`, "before"). After:
`match-analytics-shots-{levels,ladder,ladder-seeds4-6,parity,baseline}.{json,md}`. CPU against CPU,
same level both sides, 10-minute matches, values per team. On-target shares are pooled (on-target
shots over all shots) and xG per shot is total xG over total shots.

### Same-level matches (levels preset, seeds 1-3)

| format | level | shots | on target | goals | xG per shot | fouls | tackles won |
|---|---|---:|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 22.8 → **10.5** | 34% → **37%** | 3.00 → 1.50 | 0.175 → 0.193 | 0.67 → 0.33 | 4.5 → 5.2 |
| 5v5 | Semi-Pro | 21.3 → **11.3** | 36% → **50%** | 4.00 → 3.33 | 0.201 → 0.290 | 0.83 → 0.83 | 9.2 → 12.2 |
| 5v5 | Professional | 17.3 → **12.5** | 50% → **52%** | 3.50 → 3.83 | 0.199 → 0.249 | 0.33 → 0.67 | 13.0 → 18.7 |
| 5v5 | World Class | 10.0 → **9.8** | 60% → **61%** | 2.50 → 2.67 | 0.194 → 0.228 | 1.00 → 0.83 | 25.0 → 27.2 |
| 5v5 | Legendary | 7.3 → **7.7** | 64% → **50%** | 2.67 → 1.33 | 0.215 → 0.217 | 1.67 → 1.67 | 25.5 → 31.0 |
| 11v11 | Amateur | 7.7 → **6.0** | 33% → **33%** | 0.67 → 0.50 | 0.149 → 0.193 | 0.33 → 1.50 | 3.3 → 2.7 |
| 11v11 | Semi-Pro | 7.2 → **6.2** | 35% → **46%** | 1.50 → 1.50 | 0.220 → 0.237 | 1.33 → 1.17 | 8.5 → 9.3 |
| 11v11 | Professional | 8.7 → **5.3** | 37% → **50%** | 1.17 → 1.33 | 0.172 → 0.235 | 1.50 → 2.00 | 10.0 → 11.8 |
| 11v11 | World Class | 4.0 → **3.7** | 50% → **55%** | 0.67 → 1.33 | 0.231 → 0.256 | 2.00 → 2.00 | 13.3 → 13.2 |
| 11v11 | Legendary | 4.7 → **2.3** | 64% → **71%** | 0.83 → 1.33 | 0.166 → 0.318 | 1.83 → 1.33 | 18.2 → 18.0 |

Against the bands (5v5 8-12 shots and 40-50% on target; 11v11 4-7 and 45-55%), 11 of the 20
values are inside after, against 5 before, and three more are within one unit of the edge (5v5
Professional 12.5 shots and 52% on target, 5v5 Legendary 7.7 shots). Seeds 1-6 pooled (seeds 4-6
run with the same command, not saved): 5v5 shots 11.6 / 11.7 / 12.3 / 9.2 / 7.5 from Amateur to
Legendary at 39 / 50 / 58 / 57 / 48% on target; 11v11 6.2 / 6.2 / 5.2 / 3.8 / 3.5 at 40 / 43 / 50 /
58 / 67%.

What moved, beyond the counts:

- **The formats now differ the right way without a format branch.** The same rules cut 5v5 shots
  from Amateur to Professional by 28-54% and 11v11 by 14-39%: 5v5 attacks spend more of their time
  in shooting range, where a passed-up chance holds the team back for longer.
- **Shots are better.** xG per shot rose at every level (5v5 Professional 0.199 → 0.249, 11v11
  0.172 → 0.235; 5v5 Legendary barely, 0.215 → 0.217), and goals moved less than shots: 5v5
  Professional scores 3.83 a team from 12.5 shots, against 3.50 from 17.3.
- **Possessions are longer.** 5v5 pass attempts per 10 minutes rose (Amateur 129 → 164, Semi-Pro
  160 → 184, World Class 200 → 218), FIFA's CPU "spam of passes" (`fifa_controls_and_difficulty.md`,
  Key Question 6). Pass completion did not move (5v5 86-89% before, 87-89% after; 11v11 78-84% and
  79-81%).
- **World Class and Legendary finish about alike, and place it.** 5v5 on target 61% and 50%, 11v11
  55% and 71% on seeds 1-3 (57 / 48% and 58 / 67% on seeds 1-6), against 60% and 64% in 5v5 and
  50% and 64% in 11v11 before.
- **Fouls** stay within 0.3-2.0 a team in every config (11v11 Professional 1.50 → 2.00).

### Ladder (higher level's point of view, both orientations pooled)

W-D-L, goal difference per match, shot share and xG share over 6 matches per cell. Goal difference
at or below zero would be in bold; there is none.

| format | pairing | seeds 1-3 before | seeds 1-3 after | seeds 4-6 before | seeds 4-6 after |
|---|---|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 4-1-1, +1.00, 54%, 53% | 3-1-2, +0.67, 65%, 69% | 3-1-2, +0.33, 46%, 50% | 3-2-1, +0.17, 55%, 65% |
| 11v11 | Professional v Semi-Pro | 3-1-2, +0.17, 47%, 45% | 1-3-2, +0.17, 44%, 50% | 2-2-2, +0.17, 42%, 40% | 3-0-3, +0.33, 53%, 43% |
| 11v11 | World Class v Professional | 3-1-2, +0.33, 63%, 68% | 4-1-1, +0.83, 70%, 72% | 5-0-1, +0.83, 58%, 62% | 5-1-0, +1.50, 76%, 79% |
| 11v11 | Legendary v World Class | 3-2-1, +0.50, 61%, 64% | 3-3-0, +0.83, 59%, 58% | 3-2-1, +0.17, 48%, 52% | 3-2-1, +0.67, 45%, 46% |
| 11v11 | Legendary v Amateur | 6-0-0, +2.67, 72%, 81% | 3-2-1, +1.33, 72%, 69% | 5-1-0, +2.00, 78%, 75% | 5-1-0, +1.50, 65%, 73% |
| 5v5 | Semi-Pro v Amateur | 5-0-1, +2.00, 49%, 56% | 4-2-0, +1.83, 54%, 66% | 5-0-1, +3.67, 50%, 56% | 5-1-0, +2.17, 52%, 67% |
| 5v5 | Professional v Semi-Pro | 3-3-0, +1.00, 57%, 56% | 4-1-1, +0.83, 62%, 61% | 4-0-2, +1.17, 53%, 55% | 4-1-1, +1.17, 48%, 46% |
| 5v5 | World Class v Professional | 5-0-1, +3.00, 65%, 68% | 4-2-0, +2.50, 74%, 77% | 6-0-0, +4.83, 60%, 65% | 6-0-0, +2.00, 60%, 61% |
| 5v5 | Legendary v World Class | 3-0-3, +1.83, 54%, 57% | 4-0-2, +1.83, 61%, 62% | 5-0-1, +2.00, 46%, 42% | 4-1-1, +0.83, 53%, 48% |
| 5v5 | Legendary v Amateur | 6-0-0, +9.67, 73%, 78% | 6-0-0, +3.67, 73%, 75% | 6-0-0, +10.50, 66%, 74% | 6-0-0, +3.83, 63%, 65% |

Every adjacent pairing is ahead on goal difference in both formats on both seed sets. The thinnest
cells are 11v11 Professional v Semi-Pro (+0.17 and +0.33; before +0.17 and +0.17) and 11v11
Semi-Pro v Amateur on seeds 4-6 (+0.17). Legendary v Amateur wins by less than before in both
formats (5v5 +3.67 / +3.83 against +9.67 / +10.50), because both sides take fewer shots.

Held-out seeds 7-12 (after; `match-analytics-shots-ladder-seeds7-9` and `-seeds10-12`):

| format | pairing | seeds 7-9 | seeds 10-12 | seeds 7-12 pooled |
|---|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 4-1-1, +0.83, 55%, 63% | 4-2-0, +1.17, 59%, 63% | 8-3-1, +1.00 |
| 11v11 | Professional v Semi-Pro | 1-3-2, **+0.00**, 45%, 44% | 2-2-2, +0.33, 49%, 53% | 3-5-4, +0.17 |
| 11v11 | World Class v Professional | 3-1-2, +0.67, 75%, 64% | 4-2-0, +1.00, 64%, 69% | 7-3-2, +0.83 |
| 11v11 | Legendary v World Class | 3-3-0, +0.67, 62%, 74% | 4-2-0, +1.00, 70%, 72% | 7-5-0, +0.83 |
| 11v11 | Legendary v Amateur | 5-0-1, +2.33, 69%, 69% | 6-0-0, +2.17, 72%, 63% | 11-0-1, +2.25 |
| 5v5 | Semi-Pro v Amateur | 3-1-2, +1.33, 53%, 59% | 4-2-0, +1.67, 62%, 72% | 7-3-2, +1.50 |
| 5v5 | Professional v Semi-Pro | 3-1-2, **+0.00**, 47%, 48% | 3-1-2, +0.83, 55%, 55% | 6-2-4, +0.42 |
| 5v5 | World Class v Professional | 5-0-1, +3.00, 67%, 66% | 2-2-2, +0.17, 62%, 61% | 7-2-3, +1.58 |
| 5v5 | Legendary v World Class | 3-0-3, **-0.17**, 58%, 55% | 1-0-5, **-0.83**, 49%, 44% | 4-0-8, **-0.50** |
| 5v5 | Legendary v Amateur | 6-0-0, +5.17, 68%, 72% | 6-0-0, +3.67, 75%, 76% | 12-0-0, +4.42 |

On the held-out seeds four cells are not ahead: 11v11 and 5v5 Professional v Semi-Pro on seeds 7-9
(level), and 5v5 Legendary v World Class on both sets (-0.17 and -0.83). Before this change three
held-out cells were level or behind (`one-player-model.md`: 11v11 Professional v Semi-Pro 0.00,
11v11 Legendary v World Class -0.17, 5v5 Legendary v World Class -0.50). Over seeds 1-12 every
pairing is ahead in both formats: 11v11 Semi-Pro v Amateur 14-6-4, +0.71; Professional v Semi-Pro
7-8-9, +0.21; World Class v Professional 16-5-3, +1.00; Legendary v World Class 13-10-1, +0.79; 5v5
Semi-Pro v Amateur 16-6-2, +1.75; Professional v Semi-Pro 14-4-6, +0.71; World Class v Professional
17-4-3, +1.92; Legendary v World Class 12-1-11, +0.42. The 5v5 Legendary v World Class step is the
one this change thinned (15-1-8, +1.12 over seeds 1-12 before): Legendary's lower finishing error
was most of its edge over World Class, and FIFA's two top levels finish about alike.

### Parity at Professional (auto-piloted human path / CPU)

Ratios on the parity preset (seeds 1-3), before → after; outside ±25% marked (!).

| format | level | shots | goals | xG | tackles won | contact initiated | carrier contact |
|---|---|---|---|---|---|---|---|
| 11v11 | Professional | 0.87 → **0.69** (!) | 0.75 → **0.50** (!) | 0.87 → **0.59** (!) | 0.97 → **1.39** (!) | 0.95 → **0.96** | 0.99 → **0.94** |
| 11v11 | World Class | 1.52 → **1.29** (!) | 2.00 → **2.00** (!) | 1.60 → **1.43** (!) | 0.79 → **0.86** | 1.06 → **0.97** | 1.15 → **1.19** |
| 5v5 | Professional | 1.09 → **0.94** | 1.00 → **0.68** (!) | 1.05 → **0.81** | 0.87 → **1.10** | 0.87 → **1.10** | 0.86 → **1.24** |
| 5v5 | World Class | 0.77 → **1.07** | 0.73 → **0.50** (!) | 0.72 → **0.94** | 0.80 → **0.82** | 0.91 → **0.96** | 0.90 → **1.04** |

| format | level | shots human / CPU | goals human / CPU | xG human / CPU |
|---|---|---|---|---|
| 11v11 | Professional | 4.50 / 6.50 | 0.83 / 1.67 | 0.98 / 1.67 |
| 11v11 | World Class | 5.17 / 4.00 | 1.00 / 0.50 | 1.11 / 0.78 |
| 5v5 | Professional | 11.17 / 11.83 | 2.17 / 3.17 | 2.64 / 3.27 |
| 5v5 | World Class | 7.83 / 7.33 | 1.00 / 2.00 | 1.60 / 1.70 |

On the preset's three seeds, 11v11 Professional is outside ±25% on shots, goals, xG and tackles
won, and 5v5 Professional on goals. With 4.5-6.5 shots and 1-2 goals a side a match, six matches
cannot resolve 25%: the same build gives 11v11 Professional shot ratios of 0.69 on seeds 1-3, 2.19
on seeds 4-6 and 1.32 on seeds 7-12. Pooled over seeds 1-24 (`match-analytics-shots-parity`,
`-parity-seeds4-6`, `-parity-seeds7-12`, `-parity-seeds13-24`; 48 matches per format and level,
each file weighted by its seed count), every Professional ratio is inside ±25%:

| format | level | shots | goals | xG | tackles won | contact initiated | carrier contact |
|---|---|---:|---:|---:|---:|---:|---:|
| 11v11 | Professional | 1.21 | 1.15 | 1.15 | 1.09 | 0.99 | 0.92 |
| 11v11 | World Class | 1.02 | 1.29 | 0.97 | 1.01 | 1.02 | 1.06 |
| 5v5 | Professional | 1.07 | 1.13 | 1.00 | 0.99 | 0.90 | 1.04 |
| 5v5 | World Class | 1.08 | 0.62 | 0.95 | 0.91 | 0.96 | 0.95 |

For scale, the code before this change gives over seeds 1-12 an 11v11 Professional shot ratio of
0.83 (goals 0.87, xG 0.78, tackles won 0.95) and 5v5 Professional 1.05 (0.93, 0.98, 0.92). The
patience state is written by the sim for the CPU's frame and the auto-pilot's frame alike, and the
auto-pilot's patience fires as often as the CPU's: 11v11 Professional, seeds 1-6 both orientations,
85 passed-up chances against 70, with 52% of the possession. The World Class rows are outside ±25%
in places, as they were before (the auto-pilot plays World Class decisions with Professional's
execution error, `ai::execution_profile`).

### Movement (levels preset, and the baseline preset's auto-pilot configs)

| config | side flips / player-min | overlap depth mean / max (m) | three-engager ticks (% of carrier ticks) |
|---|---|---|---|
| 5v5 amateur vs amateur | 23.96 → 26.16 | 0.00 / 0.00 → 0.00 / 0.00 | 0.02 → 0.00 |
| 5v5 semi_pro vs semi_pro | 27.86 → 29.68 | 0.00 / 0.00 → 0.08 / 0.08 | 0.00 → 0.02 |
| 5v5 professional vs professional | 30.33 → 31.73 | 0.00 / 0.00 → 0.00 / 0.00 | 0.00 → 0.02 |
| 5v5 world_class vs world_class | 34.25 → 36.29 | 0.05 / 0.15 → 0.07 / 0.07 | 0.19 → 0.12 |
| 5v5 legendary vs legendary | 37.52 → 37.47 | 0.06 / 0.08 → 0.00 / 0.00 | 0.09 → 0.09 |
| 11v11 amateur vs amateur | 13.10 → 12.85 | 0.05 / 0.07 → 0.05 / 0.07 | 0.05 → 0.00 |
| 11v11 semi_pro vs semi_pro | 14.37 → 15.07 | 0.00 / 0.00 → 0.03 / 0.07 | 0.15 → 0.05 |
| 11v11 professional vs professional | 15.35 → 15.94 | 0.05 / 0.07 → 0.06 / 0.15 | 0.04 → 0.00 |
| 11v11 world_class vs world_class | 16.95 → 17.26 | 0.00 / 0.00 → 0.00 / 0.00 | 0.16 → 0.25 |
| 11v11 legendary vs legendary | 17.70 → 17.33 | 0.03 / 0.07 → 0.00 / 0.00 | 0.04 → 0.14 |
| 5v5 autopilot-world_class vs world_class | 34.97 → 36.27 | 0.15 / 0.15 → 0.07 / 0.07 | 0.19 → 0.17 |
| 11v11 autopilot-professional vs professional | 16.34 → 15.06 | 0.09 / 0.15 → 0.03 / 0.07 | 0.05 → 0.01 |

- **Overlap depth** stays at or under the before maximum of 0.15 m in every config. Its maximum
  fell in five configs and rose in three (5v5 Semi-Pro 0 → 0.08 m, 11v11 Semi-Pro 0 → 0.07 m,
  11v11 Professional 0.07 → 0.15 m).
- **Side flips per player-minute** moved by -8% to +5% in 11v11 and rose by 4-9% in 5v5 from
  Amateur to World Class (Legendary unchanged). The rise follows the longer possessions: 5v5 pass
  attempts rose 4-27% in the same configs, and per pass attempted side flips held or fell (5v5
  Amateur 0.186 → 0.160, Semi-Pro 0.175 → 0.161, Professional 0.159 → 0.159, World Class 0.171 →
  0.167). The added flips are in the "desired" (intent) and "filter" causes at 3 m/s and above,
  players re-targeting during build-up; the limiter and sampler causes moved by at most 0.3 a
  minute. Patience alone (step 1, before any recalibration) already raised 5v5 Semi-Pro to World
  Class by 2-8%.
- **Three-engager ticks** fell or held in 5v5 and rose in 11v11 World Class and Legendary (0.16 →
  0.25% and 0.04 → 0.14% of carrier ticks), below the 0.26% and 0.70% before the recovery line.

## Tests

`cargo test --workspace --release --no-fail-fast` from `sim/`: **195 passed, 0 failed, 5 ignored**,
as before. `cargo clippy --workspace --all-targets`: the same 11 warnings as before (a loop index in
`MatchSimulation::tick` and ten digit groupings in `sim.rs` tests). No test bound was changed and no
test skipped. `tests/one_model.rs::no_format_branch_in_sim_source` passes: the new code reads the
goal frame, a fraction of the pitch length and `LevelProfile`, nothing else. The level-profile tests
(monotone on every axis; World Class keeps the old Hard values it pins) pass with the new values.
`autopilot_replay.rs::auto_piloted_human_side_replays_to_identical_hashes` passes with the patience
bits in the recorded auto-pilot frames, and `psfc-sim` stays fixed-point only.

## Still outside the bands, and why

- **11v11 World Class and Legendary shoot too little** (3.7 and 2.3 a team on seeds 1-3, 3.8 and
  3.5 on seeds 1-6; band 4-7). Two top-level sides that both call the second man rarely reach a
  chance, and after one passed-up chance only a sure one is taken. FIFA's own top levels look the
  same CPU against CPU: FIFA 17 World Class 5-16 and Legendary 10-16 shots a team over 30 minutes
  (1.7-5.3 a team per 10 minutes), and FIFA 14 Legendary CPU against CPU "9 out of 10 times, the
  game will finish 0-0" (`fifa_controls_and_difficulty.md`, Key Question 6). A take rate above
  Professional's would break the monotone axis, and a gate below Professional's would make the top
  levels shoot from distance, which FIFA's do not. Left as it is.
- **11v11 Legendary's on-target share is high on few shots** (71% of 14 shots on seeds 1-3, 67% on
  seeds 1-6); 5v5 Legendary sits at 50% and 48%. More seeds are needed before tuning it.
- **5v5 Professional and World Class finish above 50%** (52-58% and 57-61%). One finishing model
  puts the closer 5v5 shots on target more often (5v5 Professional's mean shot is 9.7 m out, 11v11's
  11.5 m), while the bands ask for 5v5 to sit lower (40-50% against 45-55%, futsal's 35% pulled
  toward FIFA's 50%). Only a format-specific error could do both. Professional sits at the centre of
  the 11v11 band (50%).
- **Amateur misses too much** (5v5 37%, 11v11 33% on seeds 1-3; 39% and 40% on seeds 1-6). Amateur
  shoots on sight, 12-13 m out on average and 59% of its 5v5 shots from outside the Rush box, with
  the largest error; more accuracy there would thin the Semi-Pro v Amateur step.
- **5v5 Professional takes 12.5 shots** (12.3 on seeds 1-6), at the top of the 8-12 band, and 5v5
  Legendary 7.7 (7.5), at the bottom.
- **5v5 top levels shoot from outside the Rush box more** (World Class 20 → 42%, Legendary 12 →
  26%) at the same mean distance (10.4 and 10.3 m): the gate is the same goal-relative chance in
  both formats, and the Rush box is 11.5 m deep against 16.5 m.
- **The 5v5 Legendary v World Class step is thin on held-out seeds** (-0.17 and -0.83 on seeds 7-9
  and 10-12; +0.42 over seeds 1-12). A larger seed set would give the top-level tuning a steadier
  target than six matches a cell.

## Step 5: the two thin ladder steps (Legendary v World Class, Professional v Semi-Pro)

After steps 1-4 two adjacent steps were thin over seeds 1-12 (both orientations, 24 matches a cell):
5v5 Legendary v World Class 12-1-11, +0.42 (seeds 7-12: 4-0-8, -0.50), and 11v11 Professional v
Semi-Pro 7-8-9, +0.21. The target is each adjacent step clearly ahead (wins well above losses,
goal difference about +0.5 or more) on seeds 1-12 pooled, with seeds 13-24 held out. Professional
and World Class are not touched (Professional is the parity reference); the changes are two
`LevelProfile` values per level, every axis still monotone.

### What FIFA's top levels do better

- FIFPlay's per-level table (FIFA 19-23, the only quantified one): World Class 75 / 75 / 80 / 80%,
  Legendary 90 / 90 / 90 / 90% on attacking intelligence, defending intelligence, reaction speed,
  and marking and space (`fifa_controls_and_difficulty.md`, Key Question 4).
- FIFA 12 players: from World Class up "a small increase in CPU interceptions, tighter marking and an
  increase in ... the 'punishment rate'"; on Legendary the CPU is "too deadly on the offensive ...
  with open shots, corners and headers -- they're almost automatic"; a lower-league CPU on
  Legendary plays "possession football, accurate passes, super timed tackles"
  (`fifa_controls_and_difficulty.md` Key Questions 3 and 4, `match_flow_and_shot_selection.md`
  Key Question 1).
- FIFA 14's CPU "flat out refuses to shoot unless the conditions are all met and the shot is
  perfection", and on Legendary "about half of the CPU's shots end up in the back of the net"
  (`match_flow_and_shot_selection.md`, Key Question 2). FIFA 21's Legendary-only Competitor Mode
  "will constantly look to create better scoring opportunities" (same, Key Question 2).

Reactions, interception reading, pass accuracy, positioning and pressing are already Legendary's
and at or near their end stops: decision interval 2 ticks against 5, interception read 26 against
24, pass error 500 against 750, positioning error 140 against 550, tackle cadence 7 against 12.
The knock-out runs in `cpu-difficulty-levels.md` ("The top of the ladder") found each of them
inside the noise. What the head-to-head shows instead is chance selection.

### Legendary v World Class: Legendary took worse chances, it did not aim worse

5v5 head to head, seeds 1-12 (24 matches, `match-analytics-shots-ladder*` files): Legendary took
9.5 shots a match against World Class's 8.2, with 50% on target against 57%, at 0.212 xG per shot
against 0.243; it scored 0.48 goals per shot on target against 0.41. So Legendary placed its
on-target shots better (aim 900 against 870) but shot more often at worse chances. In same-level
matches over seeds 1-12 the gap was noise: 5v5 Legendary 55% on target, World Class 53%
(`match-analytics-shots-levels` and `-levels-seeds4-12`); the 50% against 61% on seeds 1-3 does
not hold. The cause is the patience window: it is counted in decision beats, and with the same take
rate and gate Legendary's 2-tick interval spends a 16-beat window in 32 ticks where World Class
spends 80, so it re-rolls a marginal chance about 2.5 times as often.

The fix is attacking intelligence, not a finishing gap: **Legendary's gate 90 → 100** (World Class
90). Legendary now waits for the better chance, as FIFA's Legendary does. Candidates screened on
5v5 Legendary v World Class, seeds 1-12 (screening rows ran through a temporary environment
override of `LevelProfile`, reverted and not committed; the "none" and kept rows are reproduced by
the committed files):

| Legendary's change | W-D-L | goal difference | shot share | xG share |
|---|---|---:|---:|---:|
| none (before) | 12-1-11 | +0.42 | 54% | 51% |
| patience window 40 beats (80 ticks, World Class's) | 12-4-8 | +0.50 | 49% | 51% |
| take rate 160 | 11-5-8 | +0.58 | 52% | 50% |
| gate 105 | 14-0-10 | +0.67 | 55% | 56% |
| gate 100 and take 180 | 13-5-6 | +0.92 | 50% | 52% |
| **gate 100** | **13-3-8** | **+1.12** | **52%** | **53%** |
| gate 100 and window 40 beats | 13-6-5 | +1.25 | 52% | 54% |

Gate 100 alone was kept: one value, on an existing axis. It was then checked on seeds 25-48, which
played no part in the choice (48 matches, `match-analytics-*-seeds25-48-5v5-*`): 18-9-21, +0.35
before, **30-4-14, +1.23** after. Head to head (seeds 1-12) Legendary now takes 9.3 shots at 65% on
target and 0.247 xG per shot, against World Class's 8.4 at 52% and 0.245, and scores 2.96 a match
against 1.83. Aim 900 was not too wide for Legendary's error: with execution unchanged, its
on-target share rose by 15 points once it chose better chances. In 11v11, Legendary v World Class held (seeds 1-12: +0.79 → +0.75; seeds 13-24: +0.33 →
+0.58).

### Professional v Semi-Pro: Semi-Pro passes and controls less cleanly

FIFA 12 players: "Semi-Pro to Pro is the biggest jump. The CPU starts to intercept, accurately man
mark, play inventive passes and close down far more on Pro", and "After Pro and up, nothing
significant changes, simply the pass/tackle/shot %s increase" (`fifa_controls_and_difficulty.md`,
Key Question 4). Only Semi-Pro may move. 11v11 Professional v Semi-Pro on 24 matches has a standard
error of about 0.3 goals, so the candidates on seeds 1-12 could not be told apart (before +0.21;
interception reading and lane leash toward Amateur +0.21; closing down toward Amateur +0.21;
marking toward Amateur +0.33; vision 400 +0.29; take rate 250 0.00; patience window 8 beats +0.04).
Screening moved to seeds 25-48 (48 matches; the same temporary override; the "none" and kept rows
are the committed `match-analytics-*-seeds25-48-11v11-*` files):

| Semi-Pro's change (seeds 25-48, 11v11 Professional v Semi-Pro) | W-D-L | goal difference |
|---|---|---:|
| none (before) | 23-9-16 | +0.23 |
| keeper latency 1 → 2 ticks (the axis line value) | 21-14-13 | +0.31 |
| **pass error 2200, pace error 210, first touch -5500 mm/s** | **27-7-14** | **+0.60** |
| the same, shot error 1550 and mis-hit 345 | 25-12-11 | +0.48 |
| the same, interception reading, lane leash, shape reaction and marking toward Amateur | 27-9-12 | +0.52 |
| the same, keeper latency 2 and marking toward Amateur | 20-12-16 | +0.21 |
| the same, tackle window 200, interception reading and shape toward Amateur | 21-12-15 | +0.17 |
| the same, decision interval 19 ticks and counter-press reaction 17 | 22-7-19 | +0.10 |

Kept: **Semi-Pro pass error 1900 → 2200, pace error 180 → 210, first touch -4000 → -5500 mm/s**,
toward Amateur (2500, 250, -7000). Semi-Pro's passes go astray and its touches run further, so it
keeps the ball less against Professional's interceptors. Seeds 25-48 are the screening set here, so
for this step only seeds 13-24 are held out.

### Ladder

All ten cells over seeds 1-12 and the held-out seeds 13-24
(`match-analytics-ladder-fix-ladder-seeds1-12` and `-seeds13-24`; before: the four
`match-analytics-shots-ladder*` 3-seed files and `match-analytics-shots-ladder-seeds13-24`). W-D-L,
goal difference per match, shot share, xG share:

| format | pairing | seeds 1-12 before | seeds 1-12 after | seeds 13-24 before | seeds 13-24 after |
|---|---|---|---|---|---|
| 11v11 | Semi-Pro v Amateur | 14-6-4, +0.71, 58%, 65% | 15-3-6, +0.79, 44%, 49% | 15-5-4, +0.71, 51%, 62% | 16-7-1, +1.08, 44%, 52% |
| 11v11 | Professional v Semi-Pro | 7-8-9, +0.21, 48%, 47% | 8-9-7, +0.25, 53%, 53% | 10-5-9, +0.38, 55%, 54% | 13-5-6, +0.38, 54%, 58% |
| 11v11 | World Class v Professional | 16-5-3, +1.00, 71%, 71% | 16-5-3, +1.00, 71%, 71% | 15-6-3, +0.96, 64%, 66% | 15-6-3, +0.96, 64%, 66% |
| 11v11 | Legendary v World Class | 13-10-1, +0.79, 59%, 62% | 12-11-1, +0.75, 70%, 73% | 6-15-3, +0.33, 55%, 53% | 12-9-3, +0.58, 61%, 64% |
| 11v11 | Legendary v Amateur | 19-3-2, +1.83, 69%, 69% | 19-4-1, +1.92, 68%, 69% | 20-3-1, +1.79, 71%, 69% | 19-4-1, +1.83, 75%, 77% |
| 5v5 | Semi-Pro v Amateur | 16-6-2, +1.75, 55%, 66% | 18-2-4, +1.75, 54%, 61% | 19-1-4, +1.62, 56%, 64% | 15-5-4, +1.21, 55%, 61% |
| 5v5 | Professional v Semi-Pro | 14-4-6, +0.71, 53%, 52% | 19-4-1, +2.04, 55%, 55% | 15-5-4, +1.38, 54%, 54% | 17-5-2, +1.62, 53%, 50% |
| 5v5 | World Class v Professional | 17-4-3, +1.92, 66%, 66% | 17-4-3, +1.92, 66%, 66% | 17-2-5, +2.00, 62%, 65% | 17-2-5, +2.00, 62%, 65% |
| 5v5 | Legendary v World Class | 12-1-11, +0.42, 55%, 52% | 13-3-8, +1.12, 52%, 52% | 10-5-9, +0.29, 52%, 52% | 11-3-10, +0.17, 50%, 51% |
| 5v5 | Legendary v Amateur | 24-0-0, +4.08, 70%, 72% | 24-0-0, +5.33, 73%, 78% | 23-1-0, +6.38, 72%, 73% | 23-0-1, +5.25, 73%, 77% |

Over seeds 1-12 every adjacent step is ahead in both formats. 5v5 Legendary v World Class is
13-3-8, +1.12 (was 12-1-11, +0.42). 11v11 Professional v Semi-Pro is 8-9-7, +0.25 (was 7-8-9,
+0.21): **still short of the +0.5 target**. 5v5 Professional v Semi-Pro widened to 19-4-1, +2.04.

On the held-out seeds 13-24 every step is ahead, but **5v5 Legendary v World Class is thin again**:
11-3-10, +0.17 (before 10-5-9, +0.29). Over every seed run for the two steps (seeds 1-48, 96
matches; 25-48 from the files above):

| step | before | after |
|---|---|---|
| 5v5 Legendary v World Class | 40-15-41, +0.35 | 54-10-32, +0.94 |
| 11v11 Professional v Semi-Pro | 40-22-34, +0.26 | 48-21-27, +0.46 |

So the Legendary step went from level to clearly ahead on average, and seeds 13-24 are the weak set
of the four. The Semi-Pro step is ahead in each set but stays the thinnest step on the ladder:
11v11 Professional v Semi-Pro plays about 1.3 goals a side, and no Semi-Pro change that left
Semi-Pro v Amateur ahead moved it past about +0.5 on 48 matches.

### What it cost

- **Bands.** Seeds 1-3 (the levels preset): 9 of 20 values inside, against 11 before. 5v5
  Legendary's on-target share went from 50% to 63% (it chooses better chances), and 11v11
  Semi-Pro's from 46% to 40%. Over seeds 1-12 (`match-analytics-*-levels` plus `-levels-seeds4-12`):
  8 of 20, against 9 before. 5v5 Semi-Pro's shots moved into the band (12.2 → 11.5) and its
  on-target share out by a point (49% → 51%), and 11v11 Semi-Pro's on-target share left it (48% →
  43%). 5v5 Legendary sits at 64% against World Class's 53%: Legendary now finishes better than
  World Class, but above the 5v5 band and above FIFA's 50-60% for the top levels.

| format | level | shots | on target | goals | xG per shot | fouls | three-engager % | side flips |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 10.8 → 10.8 | 35% → 35% | 1.04 → 1.04 | 0.210 → 0.210 | 0.33 → 0.33 | 0.00 → 0.00 | 26.6 → 26.6 |
| 5v5 | Semi-Pro | 12.2 → 11.5 | 49% → 51% | 2.75 → 2.62 | 0.251 → 0.257 | 0.67 → 0.42 | 0.01 → 0.00 | 29.2 → 29.0 |
| 5v5 | Professional | 11.8 → 11.8 | 56% → 56% | 3.08 → 3.08 | 0.246 → 0.246 | 0.29 → 0.29 | 0.01 → 0.01 | 31.7 → 31.7 |
| 5v5 | World Class | 9.0 → 9.0 | 53% → 53% | 1.67 → 1.67 | 0.206 → 0.206 | 1.17 → 1.17 | 0.13 → 0.13 | 36.2 → 36.2 |
| 5v5 | Legendary | 7.2 → 7.5 | 55% → 64% | 1.58 → 2.62 | 0.207 → 0.265 | 1.58 → 1.58 | 0.15 → 0.17 | 37.5 → 36.1 |
| 11v11 | Amateur | 5.7 → 5.7 | 35% → 35% | 0.67 → 0.67 | 0.194 → 0.194 | 0.92 → 0.92 | 0.03 → 0.03 | 12.9 → 12.9 |
| 11v11 | Semi-Pro | 5.8 → 5.1 | 48% → 43% | 1.33 → 1.17 | 0.257 → 0.277 | 1.04 → 1.46 | 0.04 → 0.04 | 14.5 → 13.9 |
| 11v11 | Professional | 5.0 → 5.0 | 41% → 41% | 1.25 → 1.25 | 0.248 → 0.248 | 1.42 → 1.42 | 0.02 → 0.02 | 15.2 → 15.2 |
| 11v11 | World Class | 3.5 → 3.5 | 49% → 49% | 0.75 → 0.75 | 0.217 → 0.217 | 1.67 → 1.67 | 0.15 → 0.15 | 16.8 → 16.8 |
| 11v11 | Legendary | 3.8 → 3.1 | 58% → 56% | 0.83 → 0.50 | 0.214 → 0.206 | 2.25 → 2.38 | 0.15 → 0.09 | 17.2 → 17.5 |

- **11v11 Semi-Pro v Amateur** stays ahead on goals (seeds 1-12 +0.71 → +0.79; 13-24 +0.71 →
  +1.08), but Semi-Pro no longer out-creates Amateur: its shot share fell from 58% to 44% and its xG
  share from 65% to 49% on seeds 1-12. Looser passing costs Semi-Pro its build-up, and it wins on
  finishing.
- **Legendary scores more in its own matches**: 5v5 1.58 → 2.62 goals a team over seeds 1-12, xG
  per shot 0.207 → 0.265.
- **Parity and baseline presets are bit-identical** to before (same final hashes): only
  Professional and World Class play in them.
- **Movement.** On seeds 1-3, 5v5 Legendary's overlap maximum went from 0 to 0.15 m (at the bound)
  and its three-engager ticks from 0.09% to 0.28%. Over seeds 1-12, three-engager ticks are 0.17%
  against 0.15% (5v5 Legendary) and 0.09% against 0.15% (11v11 Legendary), and the largest per-config
  overlap (the mean of the per-match maxima) is 0.17 m, as it was before (before: 5v5 World Class, an
  unchanged config; after: 11v11 Legendary, was 0.12 m). The 0.15 m bound does not hold over twelve
  seeds before or after.

Seeds 1-3, before → after (only Semi-Pro and Legendary configs changed):

| format | level | shots | on target | goals | xG per shot | fouls | tackles won |
|---|---|---:|---:|---:|---:|---:|---:|
| 5v5 | Amateur | 10.5 → **10.5** | 37% → **37%** | 1.50 → 1.50 | 0.193 → 0.193 | 0.33 → 0.33 | 5.2 → 5.2 |
| 5v5 | Semi-Pro | 11.3 → **11.3** | 50% → **43%** | 3.33 → 3.00 | 0.290 → 0.282 | 0.83 → 0.33 | 12.2 → 11.8 |
| 5v5 | Professional | 12.5 → **12.5** | 52% → **52%** | 3.83 → 3.83 | 0.249 → 0.249 | 0.67 → 0.67 | 18.7 → 18.7 |
| 5v5 | World Class | 9.8 → **9.8** | 61% → **61%** | 2.67 → 2.67 | 0.228 → 0.228 | 0.83 → 0.83 | 27.2 → 27.2 |
| 5v5 | Legendary | 7.7 → **6.8** | 50% → **63%** | 1.33 → 2.00 | 0.217 → 0.253 | 1.67 → 1.33 | 31.0 → 25.3 |
| 11v11 | Amateur | 6.0 → **6.0** | 33% → **33%** | 0.50 → 0.50 | 0.193 → 0.193 | 1.50 → 1.50 | 2.7 → 2.7 |
| 11v11 | Semi-Pro | 6.2 → **5.0** | 46% → **40%** | 1.50 → 0.67 | 0.237 → 0.246 | 1.17 → 1.00 | 9.3 → 7.8 |
| 11v11 | Professional | 5.3 → **5.3** | 50% → **50%** | 1.33 → 1.33 | 0.235 → 0.235 | 2.00 → 2.00 | 11.8 → 11.8 |
| 11v11 | World Class | 3.7 → **3.7** | 55% → **55%** | 1.33 → 1.33 | 0.256 → 0.256 | 2.00 → 2.00 | 13.2 → 13.2 |
| 11v11 | Legendary | 2.3 → **2.5** | 71% → **67%** | 1.33 → 0.67 | 0.318 → 0.217 | 1.33 → 1.50 | 18.0 → 18.0 |

| config | side flips / player-min | overlap depth mean / max (m) | three-engager ticks (% of carrier ticks) |
|---|---|---|---|
| 5v5 amateur vs amateur | 26.16 → 26.16 | 0.00 / 0.00 → 0.00 / 0.00 | 0.00 → 0.00 |
| 5v5 semi_pro vs semi_pro | 29.68 → 29.40 | 0.08 / 0.08 → 0.04 / 0.07 | 0.02 → 0.00 |
| 5v5 professional vs professional | 31.73 → 31.73 | 0.00 / 0.00 → 0.00 / 0.00 | 0.02 → 0.02 |
| 5v5 world_class vs world_class | 36.29 → 36.29 | 0.07 / 0.07 → 0.07 / 0.07 | 0.12 → 0.12 |
| 5v5 legendary vs legendary | 37.47 → 30.23 | 0.00 / 0.00 → 0.15 / 0.15 | 0.09 → 0.28 |
| 11v11 amateur vs amateur | 12.85 → 12.85 | 0.05 / 0.07 → 0.05 / 0.07 | 0.00 → 0.00 |
| 11v11 semi_pro vs semi_pro | 15.07 → 13.80 | 0.03 / 0.07 → 0.00 / 0.00 | 0.05 → 0.07 |
| 11v11 professional vs professional | 15.94 → 15.94 | 0.06 / 0.15 → 0.06 / 0.15 | 0.00 → 0.00 |
| 11v11 world_class vs world_class | 17.26 → 17.26 | 0.00 / 0.00 → 0.00 / 0.00 | 0.25 → 0.25 |
| 11v11 legendary vs legendary | 17.33 → 17.34 | 0.00 / 0.00 → 0.04 / 0.07 | 0.14 → 0.13 |

### A defect found on the way (fixed next: `docs/loose-ball-orbit.md`)

5v5 Legendary v Legendary, seed 2: the ball lies loose at (-20.2, -3.3) m from tick 16,892 to the
final whistle (337 s of open play) while the two controlled players, both elected chasers, circle
it at 1.2-1.4 m at about 6 m/s and neither takes it. That match has 79 and 96 pass attempts per 10 minutes
against about 200 in the others, and it pulls 5v5 Legendary's side flips on seeds 1-3 from 37.5 to
30.2. The same symptom (a match with a fraction of the usual passes) appears in runs of the code
before this step: 5v5 Semi-Pro v Amateur, seed 11 (`match-analytics-shots-ladder-seeds10-12`), and
the 5v5 auto-pilot Professional config, seed 16 (`match-analytics-shots-parity-seeds13-24`). It
looks like a loose-ball chase or avoidance deadlock between two chasers of the top movement class,
outside the shot code. It was not fixed in this step, because a fix there would change every match. The cause is
the chase steering, not avoidance: the chaser sprints at a ball inside his turning circle and
orbits it. The arrive rule in `docs/loose-ball-orbit.md` fixes it.

### Tests

`cargo test --workspace --release --no-fail-fast`: 195 passed, 0 failed, 5 ignored.
`cargo clippy --workspace --all-targets`: the same 11 warnings. `no_format_branch_in_sim_source`
and the monotone level-profile test pass.
