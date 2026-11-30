# Human / CPU parity: decisions and input (report row 5, last step)

Report row 5 (`reports/Football laws and FIFA engine design.md`): the same AI, run on the human
code path, must play like the CPU. The bodies are already one model (`docs/body-contact-and-jostling.md`,
"One body"); this step is the decision and input code. The test is the `parity` preset of
`psfc-replay analyze`: one side is `SideController::Human` fed `ai::suggest_cpu_input` every tick
(the auto-pilot, which is also the WASM "sim to end"), the other a CPU side of the same level, both
orientations pooled, 3 seeds x 10 minutes. Ratios are human-path side / CPU side. The judgement is
at Professional: in the World Class columns the human side's AI teammates and keeper still play at
`HUMAN_SIDE_AI_LEVEL` (Professional) and only the CPU side carries the level's execution error,
both FIFA's design (`docs/cpu-difficulty-levels.md`), so they are reported for information.

Code: `ai::update_team_plan`, `ai::elect_chaser`, `ai::assign_move_classes`, `ai::cover_point`,
`ai::generate_cpu_input` (the CPU's virtual user), `ai::user_chase_contestable`,
`ai::suggest_cpu_input`, `ai::carrier_unpressured`, `input::RESERVED_VIRTUAL_USER_FLAG`, the keeper
and intent branches of `MatchSimulation::step_all_players`. Tests:
`sim/psfc-sim/tests/human_cpu_parity.rs`.

## FIFA's rule: one AI-teammate logic, two kinds of user

- The non-controlled players of both teams run the same AI-teammate logic; the CPU is a user. EA:
  "The term CPU AI here is referring to the virtual user controlling the team you're playing against
  in offline matches", updated to "switch players on defense more often" ([EA FC 26 November
  update](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-feedback-update-november));
  "the CPU now powers up shots and passes the same way human players do" ([EA FC 26 Gameplay Deep
  Dive](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-gameplay-deep-dive)).
  The research notes (`research_notes/Football laws and FIFA engine design/fifa_engine_ai_and_player_model.md`,
  sections 2 and 5) read FIFA as two layers: shared player AI for every non-controlled player, and a
  virtual user that controls the CPU team's active player the way a person does.
- **A second defender joins the user's player only on the button.** FIFA 12 Tactical Defending:
  "'Teammate Contain' allows you to call a teammate to mark the dribbler, but they will only launch
  a tackle when the opportunity is right" ([FIFA 12 PC manual](https://eaassets-a.akamaihd.net/eahelp/manuals/fifa-12-manuals_PC.pdf)).
  Without it the teammate keeps his own job: "you're containing him with one of your centre-backs.
  The other centre-back is automatically tracking the run of his strike partner. As the player with
  the ball gets closer to your goal you panic and hold secondary contain, and so your other
  centre-back comes across to help out" ([EA Backpage, FIFA 12 "Slow Down. Win More"](https://www.ea.com/en-au/news/backpage-fifa12-back-to-basics)).
  More pressure is a team tactic, not an automatic second presser: "High Pressure is a style of
  play ... Team Pressing is more contextual and will encourage your team-mates to get closer to the
  ball over a shorter period of time" ([EA Backpage, Tactical Defending Help, 27 Sep 2011](https://www.ea.com/en-gb/news/the-backpage-tactical-defending-help)).
  The CPU's virtual user presses the same button: in FC 26 the CPU "will know better when and how
  to defend, press the player, stay back, or use double contain" (EA FC 26 Gameplay Deep Dive).
  So the answer to "does an AI teammate press alongside the user's player automatically?" is no,
  on either side: the second engager is the teammate-contain mate, and the sim's counter-press
  lane closers and press-trigger second man are the team-pressing tactic, the same for both teams.
- **AI defenders take the carrier on their own when they, not the user's player, are on him**: FC 26
  tuned "the reaction times of AI defenders when marking the ball carrier" ([EA FC 26 TU
  1.4.0](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-title-update-1-4-0)).
  The sim's single AI presser (committed only when an AI teammate is clearly faster to the carrier
  than the controlled player) is that, kept for both sides.

## What changed

| split | before | now | source |
|---|---|---|---|
| the controlled player in the team plan (`update_team_plan`) | CPU side: an ordinary plan member (the cover when an AI presser was committed, a marker); human side: never planned for | **no role on either side** (never the presser, second man, closer or cover, marks nobody) | one AI-teammate logic for both teams; the CPU is a virtual user (EA FC 26). The plan cannot command a person: a human made "cover" while an AI teammate presses leaves no cover when he presses too |
| loose-ball chaser (`elect_chaser`) | human: never elected but counted as the chaser within 6 ticks of the best AI teammate or while closing, with no hysteresis; CPU: an ordinary candidate with a 4-tick bonus | **one rule**: the controlled player of either side is a candidate with a 6-tick preference (`USER_CHASE_PREF_TICKS`, the human rule's margin) under the same contest gate and GRF hysteresis, and keeps the role while closing unless clearly beaten | the exclusivity layer's own rules; the human rule without hysteresis flipped the role with the auto-switch (33 chaser switches under 8 ticks apart in `exclusivity_metrics_5v5_hard`) |
| teammate contain (`update_team_plan` 4) | honoured on a human side only | honoured on either side (the CPU's virtual user does not press it today; a CPU frame that does gets the same second engager) | FIFA 12 manual; EA Backpage; FC 26 "double contain" |
| the virtual user when an AI teammate presses (`generate_cpu_input`, `cover_point`) | the plan made the CPU's controlled player the cover | the virtual user stands off at the cover point; the plan reads a controlled player standing there (within 3 m) as the cover, whoever drives him, and elects no AI cover | a user drops off when a teammate presses; the AI teammates plan around where the user's player is |
| the virtual user's loose-ball chase (`user_chase_contestable`) | the plan's election decided for the CPU's controlled player | the virtual user goes when he is the chaser **and** the chase passes the agent2d gate (`t <= 18` or `t < t_opp + contest`), keeping an incumbent chase until beaten by 30 ticks | the plan's own gate: a person decides for himself, the virtual user like a sensible one |
| movement class of the controlled player (`assign_move_classes`) | human: class 1 always; CPU: the plan's class | **no class of his own** (0 with the ball or as the chaser, 2 otherwise) | parity; the human-only class 1 applied to the CPU made AI teammates yield to him and raised CPU-v-CPU side flips 7-13 % in 5v5 |
| run trigger (`carrier_unpressured`) | no defender within 4.6 m of a human carrier, 1.85 m of a CPU carrier | **1.85 m for every carrier** | one AI-teammate logic (the runner reads the carrier, not who controls him); the value every CPU-v-CPU measurement and the difficulty calibration were made with |
| keeper on the ball with the button already held (`step_all_players`) | a charge needed a rising edge: a keeper who gathered the ball at his feet in a dive while his user (person or virtual) held pass never distributed (13 606 ticks with the ball in one 5v5 seed, 76 % "possession") | a keeper on the ball and free to act (Normal) takes a held charge button as a press | the outfield pre-contact buffer ("preload a first-touch pass", `docs/03-fifa-controls-and-kick-physics.md` 3.1); FC 26: "ensuring that all inputs are processed immediately" ([EA, FC 26 responsiveness](https://www.ea.com/en/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-gameplay-responsiveness-update)) |
| the virtual user's stick while powering up (`generate_cpu_input`) | left stick = a glide steered away from the nearest opponent, aim only in the right-stick slot | **the left stick holds the aim**, as a pad user's does | a person aims with the left stick, re-read until the kick (Pass Receiver Lock "Late": "you retain the flexibility to adjust your passing direction until just before kicking the ball", [FIFAUTeam FC 25 settings](https://fifauteam.com/fc-25-controller-settings)); "the CPU now powers up shots and passes the same way human players do". On the human path the old frame aimed every auto-piloted pass and shot along the glide |
| the virtual user's planned power (`cpu_target_charge`) | stored for CPU sides only: the auto-pilot released every pass at a fixed 9-unit charge, and the assisted pass then picked the receiver for that power | stored for either side | the virtual user's own plan (`suggest_cpu_input` can keep no memory); a person's release decides his power and the plan is never read for him |
| the virtual user's intent layer (`RESERVED_VIRTUAL_USER_FLAG`) | the auto-pilot's frames were taken for a person's stick: no AI command filter, bounded avoidance | `suggest_cpu_input` tags its frame (reserved bit 10, recorded with the frame); the sim then drives the controlled player through the virtual user's own layer (AI command filter, full avoidance), as on a CPU side. A person's stick (untagged) is never filtered | the CPU AI is a virtual user: its movement is the AI's whichever side it drives. Diagnostic: the same AI through the stick layer out-shot itself 2-3 x (shots 1.5-2.5, SoT 2.5-4.0 at Professional) |

Kept, by FIFA's design: a person's stick authority (bounded `human_adjust`, no filter), auto-switch,
input buffering, super cancel, right-stick flicks and switches, shot and pass assistance (they
filter only a person's input), CPU-only execution error (`cpu_side_profile`) and
`HUMAN_SIDE_AI_LEVEL`.

## Measured (`psfc-replay analyze`, 3 seeds x 10 min, `--jobs 2`)

"Before" is the merged head `4c770c9` (one body, five levels, referee). Files:
`docs/match-analytics-human-cpu-parity-{parity,ladder,baseline}.{json,md}` (with `--compare`
against `docs/match-analytics-one-body-parity.json`, `docs/match-analytics-r6-difficulty-ladder.json`
and `docs/match-analytics-one-body-baseline.json`).

**Parity** (ratio human-path side / CPU side; possession = the human-path side's share):

| metric | 11v11 Professional | 11v11 World Class | 5v5 Professional | 5v5 World Class |
|---|---|---|---|---|
| shots | 0.62 -> **1.50** | 0.28 -> 0.97 | 0.80 -> **1.02** | 0.81 -> 1.03 |
| shots on target | 0.89 -> **1.65** | 0.19 -> 1.38 | 1.11 -> **1.55** | 0.93 -> 1.38 |
| goals | 1.50 -> **1.00** | 0.24 -> 0.22 | 0.62 -> **0.70** | 0.60 -> 0.53 |
| xG | 0.55 -> 1.30 | 0.17 -> 0.88 | 0.79 -> 1.09 | 0.55 -> 0.99 |
| possession % | 57.6 -> **51.7** | 59.3 -> 47.7 | 52.8 -> **50.2** | 59.8 -> 49.3 |
| tackles won | 1.94 -> **0.91** | 1.91 -> 0.91 | 2.38 -> **0.91** | 2.08 -> 1.05 |
| fouls | 1.12 -> 1.25 | 1.00 -> 1.00 | 2.00 -> 0.40 | 2.00 -> 1.33 |
| interceptions | 1.05 -> 1.09 | 0.84 -> 1.01 | 0.81 -> 1.11 | 0.75 -> 0.93 |
| contact it initiates | 1.90 -> **0.98** | 2.74 -> 1.06 | 3.23 -> **0.97** | 4.44 -> 0.95 |
| contact on its own carrier | 0.31 -> 0.91 | 0.13 -> 0.87 | 0.16 -> 1.02 | 0.13 -> 0.91 |
| contact of its controlled player | 1.05 -> 1.00 | 1.01 -> 0.99 | 1.04 -> 1.04 | 1.03 -> 0.99 |

The same build on seeds 4-6, pooled with 1-3 (six matches per orientation): 11v11 Professional
shots 1.04, on target 1.16, goals 0.56, xG 0.91, possession 50.4 %, tackles won 1.10, fouls 0.82,
contact it initiates 1.00, on its carrier 0.94; 5v5 Professional shots 1.04, on target 1.37, goals
0.66, xG 1.08, possession 50.4 %, tackles won 0.83, fouls 0.50, contact 0.97 / 0.98. Seeds 4-6
alone gave 11v11 shots 0.79 and on target 0.85 against 1.50 and 1.65 on seeds 1-3: three seeds
move a ratio by +-40 % here, and goals are 1-4 per side per match.

Fouls (the coordinator's six-seed count before: the 5v5 auto-pilot about 3.3 per match against the
CPU's 1.2, mostly in tackles): 0.6 against 1.2 per 10 minutes now (six seeds, 5v5 Professional;
about 3 and 7 fouls in all, too few for a ratio); 11v11 Professional 0.8 against 0.9.

Reading. At Professional shots, xG, possession, tackles won, interceptions and every contact
measure are within 25 % of parity (six seeds). The human path's double press is gone: contact it
initiates fell from 1.9-4.4 x to 0.95-1.06 x and its own carrier is contacted as often as the CPU's.
The shot gap of 0.6-0.8 x (and the 2-3 x with the auto-pilot's stick unfiltered) was the auto-pilot
aiming along its glide and passing at a fixed power. Two measures stay off, both FIFA's design:

- **Shots on target 1.16-1.37 x**: the human side's kicks carry no CPU execution error
  (`cpu_side_profile`). Diagnostic (not committed): with the CPU's Professional error applied to
  the auto-pilot's kicks too, on target goes 1.52 -> 0.74 (5v5) and 2.53 -> 1.50 (11v11, on the
  build before the last two changes).
- **Goals 0.56-0.66 x with xG 0.91-1.08 x and more shots on target**: the human side's on-target
  shots score half as often (goals per shot on target 0.20 against 0.41-0.43, six seeds). A
  person's shot goes through Shot Assistance, which reads the stick as a tilt across the goal frame
  (`execute_kick`), while the virtual user aims a world-space ray at the corner it picked; read as a
  tilt, a ray at the far corner from 12 m lands about 1.1 m off centre instead of 2.85 m. The
  auto-pilot does not tilt the stick the way a person with Assisted shooting would (see Not done).

**Ladder** (`--preset ladder`, higher level / lower level; goal difference per match and the higher
level's shot share; before -> after):

| pair | 5v5 | 11v11 |
|---|---|---|
| Semi-Pro / Amateur | +1.00, 58.3 % -> +3.67, 61.9 % | +0.83, 44.5 % -> +1.00, 54.5 % |
| Professional / Semi-Pro | +1.33, 57.0 % -> +0.17, 55.3 % | 0.00, 48.4 % -> +0.50, 41.8 % |
| World Class / Professional | +2.00, 58.9 % -> +2.00, 65.1 % | +1.17, 65.6 % -> 0.00, 46.7 % |
| Legendary / World Class | +1.00, 50.9 % -> 0.00, 49.9 % | +0.17, 49.4 % -> 0.00, 56.1 % |
| Legendary / Amateur | +5.00, 60.2 % -> +8.50, 57.6 % | +0.83, 53.1 % -> +1.00, 47.0 % |
| aggregate | +2.07, 57.1 % -> +2.87, 58.0 % | +0.60, 52.2 % -> +0.50, 49.2 % |

Seeds 4-6, the same two builds: 5v5 Legendary / World Class 0.67, 44.9 % -> 0.00, 48.9 %, every
other 5v5 pair ahead on both (after: +2.50 to +7.17, 53.9-62.8 %); 11v11 aggregate +0.73, 53.7 %
-> +0.70, 49.7 %.

Reading. 5v5 stays right-way-up on goals and shots for every pair but Legendary / World Class,
which is level on goals in both seed sets (+1.00 and +0.67 before) with 49.9 % and 48.9 % of the
shots (50.9 % and 44.9 % before: the merged head had it upside down on shots on seeds 4-6). 11v11
stays ahead on goals in aggregate (+0.50, +0.70) but its aggregate shot share is just under half
(49.2 %, 49.7 %; 52.2 %, 53.7 % before). Both are the top of the ladder and 11v11, where three
seeds give 1-2 goals a match (seeds 4-6 were run for this note and not saved); no change here
touches the level profile.

**CPU versus CPU and the auto-pilot configs** (`--preset baseline`, teams mean, before -> after):

| metric | 5v5 World Class | 5v5 Professional | 11v11 Professional | 5v5 auto-pilot WC | 11v11 auto-pilot Pro |
|---|---|---|---|---|---|
| move.side_flips_per_player_min | 35.4 -> 35.9 | 33.8 -> 33.5 | 17.5 -> 17.7 | 53.8 -> 35.8 | 27.0 -> 17.6 |
| move.side_flips_schmitt_per_player_min | 43.8 -> 45.2 | 41.9 -> 43.8 | 35.9 -> 36.3 | 39.1 -> 45.0 | 33.5 -> 36.7 |
| move.side_flips_speed_lt3_per_player_min | 14.0 -> 15.0 | 13.2 -> 14.1 | 10.6 -> 11.0 | 14.5 -> 14.4 | 10.9 -> 11.3 |
| trans.pct_outfield_behind_ball_at_3s | 68.5 -> 65.7 | 66.1 -> 65.3 | 74.1 -> 72.1 | 68.6 -> 65.9 | 75.5 -> 73.7 |
| shape.defending.swarm2_pct | 0.43 -> 0.54 | 1.14 -> 0.52 | 0.29 -> 0.37 | 1.46 -> 0.84 | 0.85 -> 0.36 |
| collisions.depth.max_cm | 0.12 -> 0 | 0.22 -> 0.33 | 15.2 -> 0 | 7.33 -> 14.7 | 7.33 -> 15.0 |
| match.shots | 14.7 -> 17.5 | 19.8 -> 18.3 | 7.2 -> 7.8 | 14.5 -> 16.3 | 7.5 -> 6.0 |
| match.goals | 2.33 -> 3.83 | 3.00 -> 2.67 | 0.67 -> 1.17 | 4.33 -> 2.33 | 1.33 -> 0.50 |

Reading. CPU-versus-CPU movement is within a few per cent of the merged head: raw side flips
-1 % to +2 %, Schmitt-band weaving +1 to +5 %, flips below 3 m/s +3 to +7 %, the share of
outfielders goal-side 3 s after a turnover 1-3 points lower. The auto-pilot side, now moved by the
virtual user's own intent layer, lost its stick weave: side flips -33 % and -35 % (the auto-piloted
side alone 76 -> 36 per player-minute in 5v5), Schmitt weaving +7 to +15 %, the level of the CPU
side. On seeds 4-6 the same comparison gave raw flips -6 % to +2 % and Schmitt +1 to +4 %.

## Tests

`sim/psfc-sim/tests/human_cpu_parity.rs`:

- `team_plan_treats_the_controlled_player_alike_on_both_sides`: three defending situations (the
  controlled player on the carrier, an AI teammate clearly faster, a loose ball) on a person's side
  driven by the CPU's own frame and on a CPU side: identical presser, lane closers, cover, marks,
  chaser and contain mate; the controlled player is never the presser, second man, closer or cover
  and marks nobody.
- `keeper_distributes_after_gathering_at_his_feet_with_the_button_held`: a keeper getting up with
  the ball at his feet while pass is held distributes once up, for a person (who lets go after),
  for a CPU side and for the auto-pilot.
- `virtual_user_holds_the_aim_on_the_left_stick_while_powering_up`: the virtual user's left stick
  holds the pass aim during the charge, not the glide, on either side.
- `auto_piloted_pass_goes_to_the_teammate_the_cpu_pass_goes_to`: the same pass decision through the
  human path and the CPU path picks the same receiver.
- `virtual_user_frame_moves_the_controlled_player_like_the_cpu`: from the identical state the
  auto-pilot's tagged frame moves the controlled player bit-identically to the CPU path.

Changed to the new rules: `tests/round5_regressions.rs::human_and_cpu_bodies_get_identical_physics_in_the_identical_situation`
strips the virtual-user tag, so the "pad" in it stays a person's pad;
`tests/transition.rs::turnover_forwards_sprint_back_and_one_low_dwr_forward_holds_high` accepts an
episode that ends in the home side's regain while the forward is still sprinting back at 7 m/s or
more (the player who lost the ball now counter-presses as his user decides and won it back after
71 ticks; the forward was at 9.4 m/s); `psfc-wasm` `contact_words_trail_the_elev_words` samples
every tick of its 40 s instead of once a second (the auto-pilot's players now avoid bodies like the
CPU's, so a contact is rarer at any one sampled instant).

## Not done

- **Assisted shooting for the auto-pilot.** To shoot like a person, the virtual user on a human
  side would have to invert Shot Assistance (`execute_kick`: frame tilt x 0.82 + ray x 0.18) and
  tilt the stick toward the corner instead of pointing at it. That is the remaining goals gap.
- **The virtual user's off-ball memory on the human path.** `suggest_cpu_input` restores the AI
  memory, so the auto-pilot's controlled player has no target smoothing, recovery latch or support
  memory between ticks and his committed runner is released by the pass launch, not 3 ticks before
  it (`run_release`); on a CPU side these persist.
- The CPU's virtual user never presses Teammate Contain; FC 26's CPU "double contain" is not
  modelled (the plan honours the button on both sides).
