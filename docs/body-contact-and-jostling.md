# Body contact and jostling (round 5, Agent Q; one-body round)

Research: `research_notes/FIFA PES keeper dives and contact/player_contact_and_jostling.md` and the
synthesis `reports/FIFA PES keeper dives and contact.md` ("Contact is a force-versus-resistance
contest and the carrier is not exempt", "Contact word, jostle state and outcome ladder for Agent Q").
Renderer interface: `docs/round5-sim-renderer-contract.md` §3.2. Code: `sim/psfc-sim/src/avoidance.rs`
(solver, constants), `resolve_player_separation` / `resolve_body_contacts` / `deoverlap_restart_placement`
in `sim/psfc-sim/src/sim.rs`, `ContactInfo` and the new `PlayerState` fields in `sim/psfc-sim/src/state.rs`,
the contact-word array in `sim/psfc-wasm/src/lib.rs`. Tests: `sim/psfc-sim/tests/contact.rs`,
`sim/psfc-sim/tests/avoidance.rs`, `sim::tests::restart_placements_never_overlap`.

## One body for all 22 players (current model)

Source: `reports/Football laws and FIFA engine design.md`, divergence rows 1-5, and its notes
`research_notes/Football laws and FIFA engine design/fifa_physical_contact_and_referee.md`
(KQ1-KQ3, KQ6), `fifa_engine_ai_and_player_model.md` (sections 4-5) and
`fifa_controls_and_difficulty.md`; `reports/FIFA keeper recovery contact and flow.md` (recs 13-20).
This section supersedes the CPU-only jostle state and the human-only steering-authority rule further
down, which are kept as history.

FIFA 10-12 runs one simulation fed by two kinds of user. Its Player Impact Engine covers "every
interaction on the pitch" and "every point of contact on a player's body" (EA, 2011), FIFA 12
removed FIFA 11's paired lock ("momentum-breaking glitches, where a player gets stuck in a little
animation cycle against another player", Rutter), attributes act on whoever controls the body
(Acceleration "is purely about how long it takes a player to reach his top speed", Stamina sets
"fatigue during a game", EA FIFA 12 attributes guide), and no FIFA 10-12 source describes any
user/CPU asymmetry in collisions, locomotion or reach. EA keeps three things apart: contact physics
(every body), physical actions (shield, push-pull: a button for the user, an AI decision for the
CPU) and steering (the stick for the user, the AI's target for the CPU). The sim now does the same:
the controller decides only where a body's intent comes from.

### Controller audit (`side_is_cpu`, `is_cpu()`, `human`, `is_controlled`, `controlled_idx`, `is_manual_*`)

| where | branch (before) | kind | now |
|---|---|---|---|
| `avoidance.rs` `Body::human`, `resolve_player_separation` jostle gate | jostle lock (60 ticks, 0.58 m, friction 0.4) for CPU pairs only | physics | **removed for everyone**; legacy `jostle_partner` / `jostle_ticks` stay 0 |
| `avoidance::human_contact_project` (step and separation) | contact velocity projected onto the stick for the human only (forward >= 90 %) | physics | **`contact_project` for every body** onto its own command |
| `resolve_player_separation` outcome ladder | CPU stumble = `Stumbled` (no steering) 7-21 ticks, CPU fall drops the ball; human stumble 18-60 ticks steering, never floored | physics | **one ladder**: stumble 18-60 ticks with steering for all, fall = `Stumbled` + ball released for all |
| `Body::balance` | `ai::agility` proxy | physics | `PlayerAttributes::balance()` |
| shell push-out shares | team-plan class (the human is always class 1) also between opponents | physics | opponents share by effective mass; teammates keep class shares |
| `stamina_scale` | 1.0 for the human | fatigue | `0.76 + 0.24 x stamina` for every body |
| `base_accel` vs `avoidance::motion_step` | human 14.4 + 0.095 acc m/s^2 (x1.25 start), CPU off-ball 8.8 + 0.012 acc | locomotion | **one `locomotion_step`** for every outfield body |
| `ai::limit_turn_rate(.., human)` | human grip x1.6, free below 4.5 m/s; CPU free below 1.2 m/s | locomotion | one grip (the human's) and one threshold |
| facing: `limit_facing_turn` (AI off-ball) vs `dyn_turn` | different pivots by controller and format | locomotion | one facing model (`limit_facing_turn`) |
| `human_shield_contact` (`!side_is_cpu`) | FIFA 14 brake and FIFA 13 facing lock for the human only | physics of an action | any body protecting the ball or jockeying in contact |
| `resolve_tackles` step-in 515 vs 285 mm (`!def_is_cpu`) | manual step-in only for a human side's controlled player | reach | 515 mm active step-in for the controlled player of either side holding Jockey/Contain (the CPU's virtual user presses them); 285 mm passive claim for every other body |
| stand-tackle boot 640 vs 590 mm | human bonus (FC 27 Competitive) | reach | one boot reach, scaled by Standing Tackle |
| interception 630 vs 465 mm | human bonus (FC 27 Competitive) | reach | one reach, scaled by defensive reading |
| `step_all_players` `stick_driven` (was `human_driven`) | the stick gets the bounded `human_adjust` avoidance and no AI command filter | intent | **kept**: the stick is the controlled player's intent |
| input handling in `tick` and `step_all_players` | auto-switch mode (human setting vs `AssistedBall`), input buffer, super-cancel, fake shot, right-stick flick / knock-on, aerial preference for the pressing user, `resolve_kick_aim` and the shot-aim assist (`kicker_is_cpu`), CPU charge targets (`cpu_target_charge`), settings frames | control / assist | **kept**: FIFA's assistance filters only the human's input; the CPU is a virtual user |
| `ai.rs` team plan and levels | `assign_move_classes` gives the human's controlled player class 1; `side_difficulty` runs a human side at Professional | AI decision (not this area) | reported, not changed here; the plan split was removed in the parity round (`docs/human-cpu-parity.md`), the level kept |

### Contact

- **No lock** for any pair. The shell (0.81 m) and the hard core (0.50 m) are the same for every
  pair; an open side-by-side contest settles at the shell, shoulders touching.
- **Non-penetration** (`contact_constrain`) applies to every body in free movement (Normal,
  Cooldown, Charging), the human included: nobody drives into a body it already touches faster
  than that body recedes. The FC 26 "slippery" slide is kept.
- **Steering authority for every body** (`contact_project(cmd, v)`): after the constraint and after
  the hard-core response (mass-shared closing removal + friction), the velocity's component along
  the body's own command (`PlayerState::contact_cmd`, transient: its velocity after its own motion
  limits) is clamped to `[0, |cmd|]` and the lateral component to 30 % of `|cmd|`. Contact can slow
  any body (a head-on block stops it) but never adds more than 30 % of the command sideways,
  never reverses it and never pushes it past its own command. The human's old 90 % forward floor let him
  push through bodies that stopped every CPU body; it is gone with the asymmetry.
- **One outcome ladder** (torso impact: the core was reached, or a new contact with an empty
  Balance budget; the loser by inverse effective mass; `closing x share` against
  `T1 = 2.0 m/s + 20 x resist`, resist from Strength head-on, `balance()` glancing):

| tier | condition | every body |
|---|---|---|
| light | closing < 1 m/s, not the loser, or no torso impact | nothing beyond the bounded constraint |
| stumble | absorbed >= T1, or Balance budget empty at a new contact | velocity x (1 - 20..40 %) once; `contact_stumble_ticks` (24..48) x (1.5 - Agility/100) clamped 18-60; top speed x 0.8 -> 0.6; action stays `Normal`, steering (stick or AI) stays live; a carrier keeps the ball and takes a forced touch 0.3-0.6 m off the line he ran in on |
| fall | absorbed >= T1 + 2 m/s | `Stumbled` for 24 x (1.5 - Agility/100) ticks clamped 12-36; a carrier releases the ball (FIFA 12: "both or just one of you may end up in a heap") |

  In free movement the non-penetration constraint stops bodies at the shell, so torso impacts come
  from lunges, slides and pile-ups, as before for CPU bodies.
- **Shield brake and facing lock** (FIFA 14 / FIFA 13) for any body on protect with the ball or
  jockeying with an opponent in contact.
- Effective mass, kinetic shielding, the Balance budget and the forced touch are unchanged.

### Locomotion and fatigue: one model (`avoidance::locomotion_step`, `ai::limit_turn_rate`, `ai::limit_facing_turn`)

FIFA 10-12 locomotion is one warped-animation model fed by a desired direction (GDC 2010, "Animation
Warping for Responsiveness in FIFA Soccer"); pre-FIFA 14 players "could start and stop on a dime"
(McHardy) and "were able to change directions almost instantaneously, and were limited to turns
within 23 degrees" at a sprint (EA, FIFA 14 Precision Movement). The model is the controlled
player's existing response, unchanged for him, and every CPU body now gets it.

| quantity | value | source / check |
|---|---|---|
| top speed | `5.45 + 0.026 pace` m/s, x 1.22 sprint (x 1.205 in 5v5): 7.9 / 8.9 / 9.5 / 9.8 m/s at pace 40 / 70 / 90 / 99 | real professionals peak at 8.36 / 8.81 / 9.71 m/s (10th / 50th / 99th pct, Haugen et al. 2013, n = 628); FIFA 19 test 8.5-9 m/s for a 90/90 player |
| acceleration | `14.4 + 0.095 acc` m/s^2 (5v5 `17.8 + 0.105 acc`), x 1.25 from rest below 3.2 m/s, x 0.82 running away from the facing: 21.1 m/s^2 (26.3 from rest) at 70 | the controlled player's response since round 4 ("start on a dime"); Acceleration sets time to top speed (EA FIFA 12 guide) |
| braking / cutting | `base x (1.14 + 0.002 balance)` (1.24 x base at Balance 50, the old human value): 8.9 m/s to rest in about 0.33 s | Balance governs 180-degree stops (FIFA 19 test) |
| turn limit | lateral grip `17.6 + 0.128 agility` m/s^2 above 4.5 m/s, free below (walk and jog), up to 30 % speed bleed past the cap | the human's old grip; at 8.9 m/s a 23-degree sprint re-aim takes 8 ticks |
| facing | moving 21.4 -> 11.5 deg/tick (0 -> 8.5 m/s); standing at most 3.5 deg/tick; 4 / 1 deg dead band | the human's 11v11 pivot (his faster 5v5-only pivot is dropped: the format does not change the body); the standing pivot is the AI's anti-twitch pivot (a stick push from rest passes 0.5 m/s within 2 ticks) |
| fatigue | top speed x `0.76 + 0.24 stamina`, every body | -2.6 % at the 11v11 10-minute stamina of 0.89 (Mohr et al. 2010: -2.6 % repeated sprint after a match); -10 % at the 5v5 floor of 0.58 (-10 % after a peak period, Vigh-Larsen et al. 2025; -11 % in extra time, Mohr et al. 2022) |

Straight sprint from rest, 11v11, Acceleration = Pace (float model of the fixed-point code):

| attributes | 99 % of top | 10 m | 20 m | 30 m |
|---|---|---|---|---|
| 40 / 40 | 0.40 s | 1.45 s | 2.72 s | 3.98 s |
| 70 / 70 | 0.40 s | 1.32 s | 2.43 s | 3.57 s |
| 90 / 90 | 0.38 s | 1.23 s | 2.28 s | 3.33 s |
| old CPU off-ball (`motion_step`) 70 / 70 | 1.15 s | 1.63 s | 2.75 s | 3.88 s |

Real professionals: 10 m 1.60 / 1.52 / 1.40 s, 20 m 2.89 / 2.76 / 2.58 s (10th / 50th / 99th pct).
The model is about 13 % quicker than a median professional over 10-20 m, as FIFA 10-13 was quicker
than reality (FIFA 14 made "the pace slower and much more realistic", Doskov), and inside the 1.5 s
time-to-top bound of the keeper-recovery report (rec 18). For a CPU body off the ball the first step
is 2.7 times quicker and a 10 m burst 0.3 s shorter. A slower high-speed regime (eFootball's
officially described two-regime shape, gain `2.5 + 0.05 acc` m/s^2 above 7 m/s) was tried: top
speed in 0.7-1.0 s, but it made the controlled player slower than he has ever been and left AI
recovery runs behind `ai::estimate_ticks_to_point`, which plans with near-instant acceleration.

The keeper and scripted states (lunges, slides, dives, skill bursts, falls) keep the plain capped
response toward their scripted velocity, for every controller.

### Steering: what the shared body exposed in the AI's command (`ai::filter_velocity_command`)

The AI command filter is intent, not body (the stick is never filtered). The old CPU off-ball body
was a heavy low-pass (8.8 m/s^2, a 13 m/s^2 heading cap); on the shared responsive body two things in
the AI's command showed:

- **Reversal arcs.** The direction spring swept a reversal through 150-170 degrees at nearly full
  speed (the old motion step hid it by braking any command more than 90 degrees off): wide 3 m/s arcs
  (`tests/transition.rs`, a forward turning back needed 34 ticks to reach 7 m/s). A sustained
  reversal (smoothed direction more than 90 degrees off the wanted one, filter already turning
  toward it) now snaps the command to the wanted direction and the body brakes through zero and
  re-accelerates, as it does for a reversed stick. One-tick reversals are still absorbed.
- **Weave.** The AI's target weave passed through (5v5 World Class on the old 0.15 s smoothing:
  side flips +5 %, Schmitt-band weaving +19 %, flips below 3 m/s +27 %). The direction smoothing
  time is 0.20 s for off-ball moves (was 0.15 s, and 0.09 s below 2.5 m/s); carrier, receiver and
  avoidance steering keep 0.09 s. 0.25 s damped the weave further but left forwards late on a
  turnover (`tests/transition.rs`); switching to the short time for re-targets over 45 degrees
  overshoots (the spring's rate state carries over). Diagnostic runs (not committed) separate the
  cause: a 0.4 x acceleration for every body takes 5v5 World Class side flips from 37.9 to 21.8 and
  Schmitt weaving from 47.5 to 31.7, while freeing the turn below 1.2 m/s instead of 4.5 m/s, or a
  longer smoothing at low speed only, changes nothing. The weave is the AI's intent seen through a
  responsive body; it belongs to the AI's targets (`ai.rs` decisions), the filter only damps it.

### Reach: one per action

Reach belongs to the body and the action. FIFA 10-12 has no user reach bonus; FC 27's manual-vs-AI
reach split applies only to its Competitive mode. Attribute scaling follows FIFA 22 ("Attributes
determining how far players can reach to intercept") and FC 26 (stand-tackle animations gated by
Standing Tackle); `sim::defensive_reach_mm(base, attr) = base x (0.82 + 0.002 attr)` (1.0 at 90,
0.96 at 70, 0.90 at 40) [the 10 % span is an estimate].

| action | base | attribute |
|---|---|---|
| active step-in (side's controlled player holding Jockey/Contain, either controller) | 515 mm | Standing Tackle |
| passive claim (an unshielding carrier dribbles into the body) | 285 mm | none |
| standing-tackle boot (boot point 0.55 m ahead to ball) | 590 mm | Standing Tackle |
| interception of a ball not for your team | 465 mm | (tackling + positioning) / 2 |
| intended receiver / teammate of a pass in flight | 680 / 600 mm | none (role) |

AI teammates still never start a step-in tackle themselves (FIFA 12 Teammate Contain tackles "only
when the opportunity is right"); that is decision gating, not reach.

### Measured (`psfc-replay analyze`, 3 seeds x 10 min, `--jobs 2`)

Files: `docs/match-analytics-one-body-baseline.{json,md}` and `docs/match-analytics-one-body-parity.{json,md}`
(after the merge of the five-level difficulty work, `e5c4884`). "Before" for movement, collisions
and keepers is `docs/match-analytics-r6-difficulty-baseline.json` (the same AI on the old bodies),
so the table isolates this change; parity is against `docs/match-analytics-r6-baseline-parity.json`
as the round asks, and against the difficulty work's own autopilot numbers.

**Parity** (`--preset parity`: autopilot-L vs L and its mirror; ratio = human-path side / CPU side,
both orientations pooled; target about 1.0 +-25 %):

| metric | 5v5 Professional | 5v5 World Class | 11v11 Professional | 11v11 World Class |
|---|---|---|---|---|
| shots | 3.70 -> **0.86** | 6.05 -> 0.68 | 6.24 -> 0.64 | 2.60 -> 0.47 |
| shots on target | 4.19 -> 1.27 | 6.55 -> 0.71 | 5.30 -> 0.70 | 1.85 -> 0.26 |
| goals | 1.38 -> 0.67 | 3.11 -> 0.44 | 3.00 -> **0.79** | 0.20 -> 0.37 |
| possession | 1.36 -> 1.34 | 1.43 -> 1.51 | 1.46 -> 1.49 | 1.86 -> 1.43 |
| tackles won | 3.28 -> 2.80 | 2.90 -> 1.80 | 4.32 -> 1.54 | 2.04 -> 1.56 |
| contact episodes it initiates | 3.78 -> 4.49 | 3.93 -> 4.04 | 2.34 -> 2.24 | 1.88 -> 2.89 |
| contact episodes on its own carrier | 0.14 -> 0.13 | 0.20 -> 0.14 | 0.27 -> 0.17 | 0.38 -> 0.16 |
| contact episodes of its controlled player | 1.06 -> 1.02 | 1.11 -> 1.01 | 1.12 -> 1.01 | 1.05 -> 1.03 |

The same run before the difficulty merge (this change alone on `91f1d7f`): shots 1.32 / 1.56 /
1.27 / 0.90, on target 1.35 / 1.44 / 1.12 / 0.71, goals 0.96 / 0.46 / 0.70 / 0.36. The baseline
preset's two autopilot configs: 5v5 World Class shots 41.3 : 9.0 (r6) and 23.7 : 6.3 (difficulty
work) -> 9.0 : 22.3; 11v11 Professional 25.7 : 2.7 and 14.7 : 4.0 -> 8.0 : 9.0 (0.89), on target
6.0 : 5.7.

Reading. The physical advantages are gone: the 2.6-6.2 x shot lead of the human path is now 0.5-0.9
x, and the controlled players of both sides are in contact equally often (1.01-1.03). What remains
is not physics (`human_and_cpu_bodies_get_identical_physics_in_the_identical_situation` shows the
bodies bit-identical): see "Remaining non-physics causes" below. Goal counts are 1-7 per side over
three seeds, too few for a ratio inside +-25 %.

**CPU-versus-CPU and the autopilot configs** (`--preset baseline`, teams mean, old body -> one body):

| metric | 5v5 World Class | 5v5 Professional | 11v11 Professional | 5v5 autopilot-WC | 11v11 autopilot-Pro |
|---|---|---|---|---|---|
| collisions.depth.max_cm | 6.03 -> 0 | 1.77 -> 0 | 1.72 -> 0 | 12.2 -> 7.33 | 22.3 -> 0.21 |
| collisions.depth.ticks_gt5cm_per_10min | 2 -> 0 | 0 -> 0 | 0 -> 0 | 1 -> 0.67 | 2.33 -> 0 |
| collisions.depth.jostle_pair_ticks_per_10min | 836 -> 0 | 688 -> 0 | 759 -> 0 | 317 -> 0 | 381 -> 0 |
| move.side_flips_per_player_min | 41.4 -> 36.7 | 38.3 -> 34.6 | 23.0 -> 17.5 | 56.9 -> 54.0 | 33.2 -> 26.4 |
| move.side_flips_schmitt_per_player_min | 41.9 -> 44.2 | 40.2 -> 43.4 | 34.6 -> 35.8 | 40.3 -> 39.9 | 33.6 -> 33.0 |
| move.side_flips_speed_lt3_per_player_min | 14.4 -> 14.5 | 12.2 -> 13.4 | 11.6 -> 11.3 | 16.1 -> 15.0 | 13.0 -> 9.9 |
| move.reversals_per_player_min | 0.01 -> 0.01 | 0.01 -> 0.02 | 0.01 -> 0.01 | 0.03 -> 0.01 | 0.01 -> 0.01 |
| trans.pct_outfield_behind_ball_at_3s | 62.7 -> 67.2 | 63.4 -> 66.2 | 67.5 -> 74.6 | 58.3 -> 59.5 | 68.7 -> 73.0 |
| trans.time_to_shape_s | 0.90 -> 0.63 | 0.86 -> 0.74 | 1.23 -> 0.95 | 0.55 -> 0.62 | 0.80 -> 1.13 |
| trans.forward / mid recovery speed 0-5 s | 6.46 / 6.26 -> 6.36 / 6.31 | 6.38 / 6.31 -> 6.42 / 6.38 | 7.05 / 6.60 -> 7.05 / 6.48 | 6.48 / 6.34 -> 6.39 / 6.44 | 7.07 / 6.47 -> 7.17 / 6.47 |
| gk.catch_share_pct | 42.8 -> 54.4 | 46.9 -> 31.0 | 50.0 -> 37.8 | 56.8 -> 58.5 | 38.5 -> 48.6 |
| gk.rebound_goals_conceded | 0.17 -> 0 | 0 -> 0.17 | 0 -> 0 | 0 -> 0 | 0.17 -> 0 |
| match.shots | 16.8 -> 16.5 | 16.0 -> 17.3 | 5.5 -> 6.8 | 15.0 -> 15.7 | 9.3 -> 8.5 |
| match.goals | 2.83 -> 1.33 | 1.00 -> 2.67 | 0.67 -> 1.33 | 4.33 -> 6.50 | 4.00 -> 2.67 |

Reading. The deeper overlaps the difficulty work's tighter CPU contain and timed tackles produced
(5v5 World Class 6 cm, 11v11 autopilot 22 cm) are gone; the one remaining is a 7 cm shell overlap
(centres 0.73 m, the 0.50 m torso core untouched) in 5v5 autopilot. Raw side flips are 5-24 % lower,
Schmitt-band weaving 4-8 % higher in the CPU-only configs and 1-2 % lower in the autopilot ones (see
"Steering"); the share of outfielders goal-side 3 s after a turnover is up in every config. Keeper
catch share moves both ways on 1-12 saves a match. The controlled player in contact (autopilot side):
`human.contact.forward_kept_mean` 0.975 -> 0.951 and 0.973 -> 0.941, heading change mean 2.9 -> 3.1
and 3.4 -> 4.7 deg (p95 18.4 -> 19.8 and 26.5 deg: the slide along a body he runs into head-on,
lateral at most 30 % of his command), 0 reversals.

### Remaining non-physics causes (not changed here, evidence)

Addressed in the parity round, `docs/human-cpu-parity.md`: causes 1 (team plan), 3 (keeper
deadlock) and the intent layer of the auto-pilot (4); 2 is FIFA's design and kept.

1. **The team plan treats a human side differently** (`ai.rs` `update_team_plan` / `elect_chaser` /
   `assign_move_classes`, every `cpu_side` branch): on a human side the controlled player is never
   planned for, so an AI presser is elected besides him and both engage; on a CPU side the
   controlled player is the presser. With the same AI driving the controlled player (autopilot),
   the human-path side presses with two bodies. A diagnostic run on `91f1d7f` with the plan's
   `side_is_cpu` forced true for both sides (not committed) took "contact episodes it initiates"
   from 2.96 / 3.05 / 3.73 / 4.24 to 1.32 / 1.84 / 1.71 / 2.26 and "contact on its own carrier" from
   0.20 / 0.16 / 0.16 / 0.19 to 0.51 / 0.24 / 0.58 / 0.27 (11v11 Pro / 11v11 WC / 5v5 Pro / 5v5 WC);
   shots swung to 0.25 / 0.36 / 0.83 / 0.60, so the plan is not the only remaining cause.
2. **A human side's AI teammates and keeper play at `HUMAN_SIDE_AI_LEVEL` (Professional)** and only
   CPU sides carry the level's execution error (`ai::side_ai_level`, `ai::cpu_side_profile`): in the
   World Class parity configs the autopilot side is a Professional team with a World Class
   controlled player against a World Class team (shots 0.47-0.68 against 0.64-0.86 at
   Professional).
3. **A keeper distribution deadlock on the human path**: a keeper who owns the ball at his feet
   after a dive (`gk_hold_ticks` 0) while the CPU's virtual user (`ai::generate_cpu_input`, keeper
   branch) already holds the distribution button never sees a rising edge after the dive (the
   `gk_human_distribute` branch in `step_all_players` needs one), so he stands with the ball for
   the rest of the half. Before the difficulty merge it gave 64-98 % "possession" in three autopilot
   seeds; not emitting the keeper's button during the dive lifecycle removed it (parity shots 0.98 /
   0.76 in the two baseline autopilot configs, diagnostic, not committed).
4. **Intent layer** (kept by design, listed for completeness): the autopilot's controlled player is
   stick-driven (no AI command filter, bounded `human_adjust` avoidance, the right stick read as
   flicks and switches, the human shot-aim assist), while the CPU's controlled player is
   AI-filtered with full avoidance.

### Tests

`tests/round5_regressions.rs`: `human_and_cpu_bodies_get_identical_physics_in_the_identical_situation`
(the same torso impact with the home side on the pad and on the CPU, the pad sending the CPU's own
frame: position, velocity, contact word, stumble, Balance budget, action and ball bit-identical over
a stumble, a fall, a glancing and a side contact); `human_controlled_player_keeps_steering_authority_in_contact`
(two 9 000-tick driven matches: no jostle partner for any of the 10 players, every contact tick
keeps the command's heading: forward >= 0, lateral <= 30 %, never past the command);
`controlled_player_steers_out_of_side_contact_immediately` (stick swung away from an opponent held
0.7 m alongside: the turn is >= 90 % of the free run's on every tick);
`torso_impact_stumbles_the_human_carrier_without_taking_the_stick`;
`hard_torso_impact_floors_the_human_carrier_like_any_body`; `stamina_lowers_the_controlled_players_top_speed`
(0.904 of fresh at stamina 0.6, just above the 5v5 floor); `interception_reach_is_the_same_for_the_human_and_the_cpu`;
`every_body_is_unpinned_and_its_contact_response_is_projected_onto_its_own_command`.
`tests/contact.rs::match_contact_state_is_consistent_and_round_trips` asserts that no jostle lock
opens in 100 s of CPU-versus-CPU World Class play. Changed to the new behaviour: the round-5 human
tests (exempt from jostle, projection with a 90 % forward floor, never floored) now assert the
one-body rules; `tests/team_shape.rs` movement-model unit test (one turn limit and facing
signature); `tests/transition.rs` staging clears a pass the home side had in flight at the staged
turnover (the quicker settle left one, which made a forward a stale "intended receiver");
`psfc-replay/tests/round5_metrics.rs` (a match with no overlapping pair-tick at all).

### Not done

- The ladder still fires only on torso impacts (core reached) or an empty Balance budget; a hard
  head-on block at the shell slows both bodies but does not stumble them. An onset-based ladder
  (closing speed removed by the non-penetration constraint) is the natural next step if play needs
  more contact consequences.
- The non-physics parity causes above belong to the AI and control layers (`ai.rs` decisions,
  keeper input), outside this area.
- `host/psfc_host/web/static/wasm/psfc_wasm.wasm` is not rebuilt here (the packed layout and the
  contact word are unchanged); rebuild it once the round's lanes are merged.

## Round 5 (history below: the problem and the original model)

### The problem

In a replay a shoulder-to-shoulder challenge showed the two torsos passing through each other for
several frames. Three causes, all in the round-3 push-out:

1. The carrier was class 0, which the push-out never moves (the FIFA 10/11 rule EA abandoned in
   FIFA 12). Against a carrier, the defender alone absorbed the correction, capped at 3 cm per tick
   (6 cm when deeper than 10 cm).
2. That cap is 3-5x tighter than any production default (PhysX sample 5 m/s = 8.3 cm/tick, Unity
   10 m/s = 16.7 cm/tick, Box2D 20 cm/step). Two joggers at 3 m/s close 10 cm per tick.
3. Restart placements put teammates on top of each other (same centre in every 11v11 match) and the
   KickOff / SetPiece phases return before the push-out runs, so those overlaps entered open play
   at up to 80 cm deep. That was 84-94 % of the deep-overlap ticks in the round-4 baseline.

## Model

### Two radii

| radius | centre distance | role | source |
|---|---:|---|---|
| shell `BODY_RADIUS_MM = 405` | 0.81 m | personal space; avoidance and the default push-out | round 3 |
| (jostle `JOSTLE_RADIUS_MM = 290`) | (0.58 m) | removed in the one-body round: no pair is locked any more | - |
| core `CORE_RADIUS_MM = 250` | 0.50 m | the torso; never penetrated beyond the 1 cm slop | report / note Q3 anthropometry |

### Per tick (after integration, i.e. on the predicted positions `x + v dt`)

1. **Soft shell** (`shell_pass`): Jacobi-averaged projection, relaxation `PUSH_RELAX_MILLI = 700` x
   `PUSH_ITERS = 4` (DetourCrowd 0.7 x 4), slop `PUSH_SLOP_MM = 10`, cap `PUSH_CAP_MM = 80` per body per
   tick (4.8 m/s), growing by the extra depth beyond 10 cm up to `PUSH_CAP_DEEP_MM = 150` (9 m/s) so deep
   overlaps clear in <= 2 ticks. Shares: priority class / mass as in round 3 (class 0 = scripted
   action, pass receiver, keeper never moves), except that a **carrier touching an opponent shares by
   effective mass** (below). Stuck pairs (> `STUCK_TICKS = 10`) keep the 15 mm lateral nudge (FC 26).
2. **Hard core** (`core_pass`): projection toward 0.50 m, `CORE_RELAX_MILLI = 700` x `CORE_ITERS = 4`
   (residual 0.8 %), slop `CORE_SLOP_MM = 10` (pairs settle >= 0.49 m), depenetration cap
   `CORE_DEPEN_MM_S = 5000` (PhysX sample) = `CORE_CAP_MM = 83` mm per body per tick. Everyone shares by
   effective mass, the carrier included; a diving keeper is pinned. The core also returns a velocity
   response: the closing component of the relative velocity is removed (restitution 0, Kim et al.)
   and shared by the same inverse effective masses, plus tangential friction
   `CORE_FRICTION_MILLI = 300` (Weiss et al.). Pairs still in the core with the shell stuck counter
   above `CORE_DETACH_TICKS = 3` get a 20 mm/tick sideways detach push (FC 26, DetourCrowd).
3. The velocity response is applied to players in free-moving states (Normal, Cooldown, Charging,
   Stumbled); scripted lunges keep their velocity but are still displaced.

The solver never writes `Body::vel`; it returns `ContactResult { disp, dvel, core, nearest }`.

### Effective mass and the contest

`m_eff = (68 + 0.3 S) x (1 + 0.5 (S - 50) / 50) x fatigue x shield` (report formula), with
`S` = `PlayerAttributes::strength`, `fatigue = 0.8 + 0.2 x stamina`, the round-3 human shielding
bonus (+8-16 kg while holding pace control / jockey) inside the mass proxy, and **kinetic shielding**
(FC 24): a carrier slower than `SHIELD_SPEED_MM_S = 1000` against an opponent gets
`x clamp(1.5 + 0.025 (S_carrier - S_other), 1, 3)`. Displacement is shared by `1 / m_eff`.

The round-3 side-by-side shoulder challenge (`resolve_body_contacts`) now scales the carrier's
off-balance time by `strength_contest_milli(S_def - S_carrier)`, a smoothstep from 0 at a difference
of 0 to 1 at 16 (0.5 at the old hard step of 8).

**Balance.** The snapshot has no Balance attribute; the sim derives it as `ai::agility` =
`(acceleration + dribbling) / 2`, which tracks FIFA's Balance (small agile players rate high,
Messi 95 / Kompany 42 in FIFA 17). Strength resists head-on contact, Balance glancing contact
(`resist = (2 S + B) / 3` head-on, `(S + 2 B) / 3` glancing).

### Jostle state (removed in the one-body round)

History: FIFA 12 removed FIFA 11's paired lock for every player, so since the one-body round no
jostle opens for any pair and the fields below stay 0 (see "One body" above).


Opens for a mutually-nearest opponent pair in contact (< 0.82 m) in open play when both move faster
than `JOSTLE_MIN_SPEED_MM_S = 2000`, their velocities are within 30 deg of parallel and the contact
normal within 50 deg of square to travel (the existing side-by-side gate). While open (up to
`JOSTLE_MAX_TICKS = 60`, then a `JOSTLE_COOLDOWN_TICKS = 30` cooldown; closes when contact is lost):
the pair's shell radius is `JOSTLE_RADIUS_MM = 290` (centres settle 0.56-0.62 m),
`contact_constrain` lets them close to it and applies tangential friction
`JOSTLE_FRICTION_MILLI = 400` toward the partner's sliding velocity so they run locked. An open jostle
is never a from-behind foul candidate. Head-on, crossing, from-behind and teammate contacts keep 0.81 m.

Release (merge fix): when the jostle times out the pair distance does not snap back to the shell. Over
the 30-tick cooldown `avoidance::jostle_pair_dist_mm(ticks)` ramps it linearly from 0.58 m to 0.81 m,
so the lock lets go over half a second (about 0.46 m/s of separation) instead of the shell popping the
bodies 23 cm apart in three ticks. The solver, the analytics (`collision.*`, `collisions.depth.*`) and
the tests judge a mutual jostle pair against that ramped distance. The contact solver only runs in
`OpenPlay`; in every other phase (kick-off and set-piece walks, goal celebration, half time) `tick()`
clears every player's contact word and jostle lock first, rather than letting last tick's values go
stale and point at bodies that have walked away.

### Outcome ladder

(History: this was the CPU ladder of round 5; since the one-body round every body uses the ladder
in "One body" above, whose stumble keeps steering and whose fall floors any body.) Evaluated per body against an opponent on a **torso impact**: a tick on which the hard core (0.50 m)
was reached, or a new contact (`in_contact` rising edge) once the Balance budget is empty. Only for
players in `Normal` in open play, never keepers, and only for the loser (the body whose inverse-mass
share is >= 0.5). `closing` = max(start-of-tick velocity closing, centre approach rate);
absorbed = closing x share. Shell contact alone (0.81 m: personal space, the torsos have not
touched) never knocks anyone over.

| band | condition | result |
|---|---|---|
| jostle | closing < `JOSTLE_CLOSING_MM_S = 1000` | nothing beyond friction |
| stumble | absorbed >= `T1 = STUMBLE_BASE_MM_S (2000) + 20 x resist` mm/s, or Balance budget empty | speed x (1 - 20..40 %); non-carrier `Stumbled` 14 x (1.5 - agility/100) ticks; carrier keeps the ball, push/pull slow-down for the same ticks |
| fall | absorbed >= `T1 + FALL_EXTRA_MM_S (2000)` | 40 % speed loss, `Stumbled` 24 x (1.5 - agility/100) ticks; a carrier releases the ball |

Balance budget (`PlayerState::balance_budget`, 0..=1000): drains on every opponent-contact tick the
body loses by `(6 + closing_mm_s / 40) x (1.5 - Balance/100)` (min x0.5), refills 11 per tick out of
opponent contact (about 1.5 s from empty), resets to >= 500 after a stumble. Fouls and the referee are
untouched (no path from the ladder to `handle_foul`).

Tuning: with the ladder evaluated at shell contact, `STUMBLE_BASE_MM_S` 2.0 / 3.0 / 4.0 m/s gave
15 / 9 / 4.7-6.7 stumbles per 10 min in 5v5 (CPU head-on meetings at 6-9 m/s each, 0.8 m apart).
Gating on the torso core keeps the report's 2.0 m/s base (resist 50 -> 3.0 m/s absorbed, about
5-6 m/s closing between equal bodies) and makes open-play stumbles rare (0 per 10 min, table below).

### Restart placement de-overlap

`deoverlap_restart_placement` runs after `arrange_kickoff`, after `setup_set_piece`, and after every
`step_set_piece_movement` tick (players walking to shared marks). Pairs in ascending flattened index
(home 0..n, away 0..n), up to 6 sweeps; the later player moves (the earlier one when the later takes
the restart). Candidates, first legal one wins: along the formation's lateral axis (pitch y, x kept, so
halves and offside lines do not change) on the side the player leans to, then the other side, then
straight away from the ball. Legal = on the pitch, not closer to the ball than before (keeps the
10-yard exclusion, the kick-off circle and penalty-area / arc clearance), not onto a player already
settled in the sweep. Free-kick wall members keep their 0.58 m spacing. Fixed point, idempotent on an
overlap-free placement.

## Contact word (contract §3.2)

`ContactInfo::pack_word()`: bits 0..=15 `contact_dir_bam` (to the nearest body within 0.82 m, 0 if
none), 16..=25 `contact_strength_permille = clamp(closing / 6 m/s) x 1000` at onset, then
`max(now, previous x 0.92)` while the contact persists, 0 when not in contact; bit 26 `in_contact`,
27 `other_is_carrier`, 28 `yielded_this_tick` (solver moved the body > 1 mm), 29..=31 reserved 0.
`sim_pack_render_state` appends one word per player after the elev words, in `st.players` order.

**Sim state, not renderer-only.** The ladder reads the previous tick's `in_contact` to detect onset, and
the budget and jostle fields drive the solver, so `contact`, `balance_budget`, `jostle_partner`,
`jostle_ticks` are serialized (`serde(default)`; old snapshots load as no contact, full budget) and
hashed — only when any of them is non-default, so contact-free states hash exactly as before round 5
(test `contact_free_state_hash_is_unchanged_by_round5_fields`).

## Not done / deviations

- The report's "bad touch" for a stumbling carrier is modelled since the steering-authority round:
  a stumbling carrier (CPU or human) keeps the ball but it is pushed 0.3-0.6 m off his line (see
  "Outcome ladder for the human" below); a CPU fall still releases the ball.
- The report's mass-weighted sharing of the closing-velocity removal inside `contact_constrain`
  (per-agent, frame based) is not done; the hard core does the mass-weighted removal instead.
- A pair of an open jostle can come closer than 0.81 m; `avoidance.rs` and `psfc-replay` contact
  metrics judge such a pair against its jostle distance (see "Release" above), and
  `collisions.depth.jostle_pair_ticks_per_10min` reports how many pair-ticks that excluded.

## Measurements

Same seeds and presets as `docs/match-analytics-round4.md` (`--preset baseline`: 10 min x seeds 1-3,
five configurations). "Before" = round-4 head `eeccc24`.

### Contact harness (`contact_measure`, `tests/contact.rs`)

| config | torso < 0.47 m pair-ticks (before -> after) | core team pair-ticks / 10 min | stuck > 15 t @ < 0.5 m/s | longest deep overlap (ticks) | stumbles / 10 min | fouls / match |
|---|---|---|---|---|---|---|
| 5v5 hard | 47 -> 0 | 16.7 -> 0 | 0 -> 0 | 8 -> 1 | 0 -> 0 | 0 -> 0.33 |
| 5v5 normal | 51 -> 0 | 18.3 -> 0 | 0 -> 0 | 11 -> 1 | 0 -> 0 | 0.67 -> 0.33 |
| 11v11 normal | 57 -> 0 | 22.0 -> 0 | 0 -> 0 | 8 -> 1 | 0 -> 0 | 0 -> 0 |
| 5v5 autopilot-hard | 70 -> 0 | 23.7 -> 0 | 0 -> 0 | 12 -> 1 | 0 -> 0 | 1.00 -> 3.00 |
| 11v11 autopilot-normal | 70 -> 0 | 28.4 -> 0 | 0 -> 0 | 11 -> 1 | 0 -> 0 | 0 -> 1.33 |

Jostle centre distance (pair-ticks with an open jostle, `<0.50 | 0.50-0.56 | 0.56-0.62 | 0.62-0.70 |
0.70-0.80 | >=0.80`): 5v5 hard `[0, 1, 1122, 353, 716, 372]`, 11v11 normal `[0, 0, 1338, 439, 812, 440]`,
5v5 autopilot-hard `[0, 0, 2933, 1028, 1525, 589]` — the mode is 0.56-0.62 m as the report asks; the
0.7-0.8 m tail is the closing-in and the release after `JOSTLE_MAX_TICKS`.

Per opponent contact episode (5v5 hard, after): side-by-side 51 episodes, closing 1.38 m/s, mean
centre distance 0.711 m; head-on 52, 5.54 m/s, 0.795 m; crossing 103, 4.62 m/s, 0.791 m; from
behind 34, 2.07 m/s, 0.800 m. The stronger player is the one displaced less in 57-88 % of episodes.
All configurations: run the harness.

Stumbles: no open-play contact reaches the torso core in CPU or autopilot play (the 8 cm shell and
`contact_constrain` stop every running contact by 0.56 m), so the ladder fires only on genuine
torso impacts (scripted lunges, pile-ups) and the Balance budget never empties in these matches.
An earlier variant that evaluated the ladder at shell contact (0.81 m, where the torsos have not
touched) gave 15 stumbles / 10 min at a 2 m/s threshold, 9 at 3 m/s and 4.7-6.7 at 4 m/s.

Fouls: the ladder has no foul path. Foul counts move because contacts happen at different ticks
and distances (the from-behind rule in `resolve_body_contacts` samples contact onsets); 3 seeds,
0-3 fouls per match, same order of magnitude as before. Open jostle pairs are excluded from the
from-behind foul.

### `psfc-replay analyze --preset baseline` (teams mean, before -> after)

| metric | 5v5 hard | 5v5 normal | 11v11 normal | 5v5 ap-hard | 11v11 ap-normal |
|---|---|---|---|---|---|
| goals | 5.67 -> 4.50 | 2.83 -> 3.33 | 2.17 -> 1.17 | 4.33 -> 4.67 | 4.00 -> 4.33 |
| passes_completed_pct | 88.98 -> 89.36 | 87.57 -> 86.18 | 82.38 -> 82.55 | 76.99 -> 78.99 | 74.68 -> 76.75 |
| collision.teammate.depth_max_m | 0.77 -> 0.00 | 0.52 -> 0 | 0.66 -> 0 | 0.75 -> 0.00 | 0.79 -> 0 |
| collision.teammate.ticks_gt1cm_per_min | 1.92 -> 0.02 | 2.00 -> 0 | 2.37 -> 0 | 2.90 -> 0.02 | 3.05 -> 0 |
| collision.any.depth_max_m | 0.79 -> 0.23 | 0.54 -> 0.23 | 0.80 -> 0.23 | 0.78 -> 0.23 | 0.80 -> 0.23 |
| collision.opponent.ticks_gt1cm_per_min (*) | 1.37 -> 69.6 | 1.00 -> 67.2 | 2.50 -> 82.8 | 1.00 -> 177 | 2.17 -> 126 |
| collision.opponent.stuck_pairs (*) | 0 -> 21 | 0 -> 21 | 0 -> 24 | 0 -> 49 | 0 -> 35.7 |
| collision.correction_vel_p99_mps | 0.00 -> 0.00 | 0.00 -> 0.00 | 0.00 -> 0.00 | 0.00 -> 0.00 | 0.00 -> 0.00 |
| collision.correction_vel_corrected_p99_mps | 11.55 -> 12.95 | 10.64 -> 12.07 | 9.36 -> 9.25 | 12.53 -> 12.98 | 9.33 -> 11.21 |
| coord.dual_chaser_ticks_per_min | 385.4 -> 384.1 | 406.6 -> 411.9 | 350.3 -> 352.5 | 384.2 -> 390.1 | 378.1 -> 346.4 |
| coord.engagers3_pct_of_carrier_ticks | 0.00 -> 0.02 | 0.05 -> 0.09 | 0 -> 0.09 | 0.08 -> 0.10 | 0.18 -> 0.09 |
| move.side_flips_per_player_min | 36.06 -> 38.24 | 35.49 -> 35.63 | 22.10 -> 22.69 | 56.72 -> 58.91 | 32.17 -> 32.08 |
| move.reversals_per_player_min | 0.02 -> 0.01 | 0.02 -> 0.02 | 0.01 -> 0.00 | 0.03 -> 0.04 | 0.01 -> 0.01 |

(*) **Read with care:** the round-3/4 `collision.*` metrics count any pair closer than 0.80 m as
an overlap. An open side-by-side jostle settles at 0.58 m by design (report), so every jostle tick
reads as a 0.22-0.23 m "overlap" and every jostle longer than 10 ticks as a "stuck pair"; that is all
of the opponent increase and the 0.23 m maximum. Analytics should judge a mutually-partnered pair
(`PlayerState::jostle_partner` = partner frame id + 1, `jostle_ticks < 60`) against 0.58 m, as
`tests/avoidance.rs::contact_metrics_5v5_and_11v11` now does (5v5 hard: overlaps 0.5 pair-ticks/min,
0.40 collisions/min, 0 stuck; 11v11 normal 0.8, 0.67, 0). The new `collisions.depth.*` metrics of
the round-5 analytics branch need the same rule or the jostle will dominate them.

Goals: 3 seeds per configuration, mixed signs (two configurations down, three up); the 11v11 normal
drop (2.17 -> 1.17 per team) is the largest and is worth watching at merge with more seeds.

### Tests

`tests/contact.rs`: head-on joggers (3 m/s each, carrier vs engager, offset, tactical pair) never
closer than 0.49 m after the first contact tick (0.80 m in practice); 5 m/s closing contacts stay
within the per-tick cap with no sign flip of the separation step; strength contest (strong shielding
carrier 85 vs defender 45: carrier 0.98 m total displacement vs 4.02 m, keeps the ball; weak carrier
45 vs defender 90: carrier 3.18 m vs 1.82 m); outcome ladder bands and the contest ramp; pinned diving
keeper; contact-word round trip; match contact state consistent, saved, hashed and replayed
identically; contact-free states hash exactly as before round 5. `psfc-wasm`
`contact_words_trail_the_elev_words`: packed length `18 + 20 pps + 7 + 6 pps`, last `2 pps` words equal
`pack_word`. `sim::tests::restart_placements_never_overlap`: every restart kind, both formats, seeds
1-3, after arrangement and for 90 ticks of walking to marks, min pairwise distance >= 0.81 m (wall
excluded). Bounds moved: `tests/avoidance.rs` judges jostle pairs against 0.58 m (above);
`push_out_is_position_only_capped_and_spares_class0` checks class-0 exemption in the shell and
sharing in the core; `tests/exclusivity.rs` 11v11 nearest-teammate < 4 m bound 6 % -> 6.5 % (5.9 % ->
6.2 %).

## Human-controlled player: the steering-authority rule (history, superseded by "One body")

The projection, ladder and protect rules below were the human-only version; the one-body round
applies them, with the forward floor removed, to every body.


Source: `reports/FIFA keeper recovery contact and flow.md`, "Contact bends facing and speed; the
stick keeps the heading", "Responsiveness is immediate input…", "Where the round-5 numbers were
misapplied" and recommendations 13-17 and 25. Tags as in the report: **[FIFA: demonstrated]** an EA
or Konami statement, manual or patch note; **[Inferred]** reconstructed from such statements;
**[Estimate]** a number chosen because no franchise publishes one.

History. Round 5 applied the full contest to the controlled player (jostle lock, mass-shared carrier
displacement, contact stumbles), which read on the stick as FIFA 11's "stuck in a little animation
cycle". The first fix (PR #28) exempted him outright: no jostle, pinned while carrying, never
stumbled. That is FIFA 10/11's exempt carrier. FIFA 12-17 carriers are displaced, slowed and lose
touches; what they never lose is the heading. This section replaces the exemption.

### The rule

Contact may move the human's **position** through the shared push-out, scale his **speed** and
force a **touch**. It may never add a velocity component that turns him past a bound, hold him to a
partner, apply jostle friction to his commanded velocity, or reverse him. **[FIFA: demonstrated]**
FIFA 12 "the player can keep moving with the ball when he is not charged too hard", FIFA 13 "lock
the facing angle … move in any direction while facing any direction", FIFA 17 "you can dribble in
any direction you want" in shield battles.

- **Same body as everyone else** (rec 16, **[FIFA: demonstrated]** no physicality slider or
  difficulty column, **[Inferred]** for FIFA 10-14). The human carrier is no longer pinned: shell
  and hard core share his displacement by effective mass (Strength, kinetic shielding, fatigue)
  like any carrier. `can_stumble` no longer excludes him. The shielding mass bonus (+8-16 kg) now
  goes only to the body doing the shielding (the carrier on protect, or the side's controlled
  player on jockey), on CPU and human sides alike; before, every teammate of a side whose button
  was held got it.
- **Velocity projection** (rec 13, **[Estimate]**, the same bounds as `human_adjust`'s avoidance).
  `step_all_players` records the human's velocity after the motion limits and before any contact
  stage (`PlayerState::contact_cmd`, transient, never serialized or hashed) and passes both
  `contact_constrain`'s output and, in `resolve_player_separation`, the hard-core response
  (closing removal + friction) through `avoidance::human_contact_project(cmd, v, stumbling)`:
  forward component kept in **[90 %, 100 %]** of the command speed (**[70 %, 100 %]** during a
  contact stumble, `HUMAN_STUMBLE_MIN_FORWARD_MILLI`), lateral **<= 30 %** of it, so the heading
  changes by at most atan(0.3/0.9) = 18.4 deg (23.2 deg in a stumble) on a contact tick and never
  reverses. A standing command (< 1 mm/s) accepts no contact velocity: the push-out moves his
  position only. CPU bodies keep the unprojected response.
- **No jostle lock** (rec 15, **[FIFA: demonstrated]** FIFA 11-12 "stall moments" removed). A
  jostle never opens on a pair that includes the human, so `JOSTLE_MAX_TICKS`, the 0.58 m radius
  and `JOSTLE_FRICTION_MILLI` never touch his velocity; the contact word still reports the
  contact, so the renderer can show the shoulder pose. CPU-versus-CPU pairs keep the jostle.
- **Protect and jockey in contact** (rec 15, **[FIFA: demonstrated]** facing lock FIFA 13, brake
  FIFA 14; **[Estimate]** multiplier). While the human holds protect with the ball, or jockey
  without it, and an opponent is within 0.82 m (`avoidance::opponent_in_contact`, start-of-tick
  frame), his top-speed multiplier is capped at `SHIELD_CONTACT_BRAKE_MILLI = 600` (protect was
  0.74-0.86, jockey 0.76-1.01): a brake, not a stop. With the ball his facing target is locked away
  from the nearest opponent at any stick deflection (before: only with the stick under 0.42);
  turn-rate limits still apply.
- **Input is never delayed** (rec 17). Nothing in the contact path queues or holds the stick: a
  contact stumble leaves the action `Normal`, the command is read on the same tick, and the human
  stays unfiltered by the steering filter as before.

### Outcome ladder for the human

Same contest inputs as the CPU ladder above (torso impact, the loser's absorbed closing speed
against `T1 = 2.0 m/s + 20 x resist`, resist from Strength head-on and Balance glancing, the
Balance budget for repeated contact). What differs is what each tier does to him (rec 14,
**[FIFA: demonstrated]** qualitatively "recover from light challenges more easily", "stumbling
dribble touches", falls by weight and speed; **[Estimate]** every number):

| tier | condition | human result |
|---|---|---|
| light | closing < 1 m/s, the loser's share < 0.5, or no torso impact | nothing beyond the bounded constraint above |
| stumble | absorbed >= T1, or Balance budget empty at a new contact | `contact_stumble_ticks` = (24 + 24 x severity) x (1.5 - Agility/100), clamped **18-60 ticks** (0.3-1.0 s); top speed x **0.8 -> 0.6** by severity for the whole stumble (`contact_stumble_speed_milli`) and the velocity scaled once by the same factor; action stays `Normal`, the stick steers throughout; a carrier keeps the ball and takes a **forced touch**: the ball is pushed **0.3 -> 0.6 m** off his line (perpendicular to travel, away from the opponent; the dribble's 0.6 m reach limit still applies) and the next stride touch waits 10 ticks |
| fall | contact alone never floors the human | the CPU fall band (absorbed >= T1 + 2 m/s) is a severity-1 stumble for him; falls come from tackles (`Stumbled` 22 ticks, ball lost) and fouls only |

Severity = position of the absorbed speed between T1 and T1 + 2 m/s (0 for a budget-empty
stumble). Balance (the sim's `agility` proxy, `(acceleration + dribbling) / 2`) decides whether
glancing or repeated contact becomes a stumble through the glancing resist and the budget drain;
Agility (the same proxy, so the two are not independent in this sim) sets the duration. Both state
fields are `serde(default)` and hashed only while a stumble runs, so states without one hash as
before. A CPU carrier that stumbles now takes the same forced touch (the round-5 "bad touch" gap);
CPU non-carriers keep `Stumbled`.

### Measured (driven-input human matches)

`psfc-replay analyze` reports for the autopilot (human-controlled) sides: `human.contact.ticks_per_10min`,
`human.contact.heading_dev_mean_deg` / `_p95_deg` (angle between the pre-contact command
`steer_debug.pre_contact` and the end-of-tick velocity on contact ticks), `human.contact.forward_kept_mean`,
`human.contact.reversal_ticks`, `human.stumbles_per_10min` (of which `human.contact_stumbles_per_10min`)
and `human.stumble_mean_ticks`. Before = the PR #28 exemption (instrumented, otherwise identical
to `docs/match-analytics-round5-fix.json`); after = this rule. Baseline preset, 3 seeds x 10 min,
human side mean.

| metric | 5v5 autopilot-hard vs hard | 11v11 autopilot-normal vs normal |
|---|---:|---:|
| human.contact.ticks_per_10min | 1236 → 1229 | 1172 → 828 |
| human.contact.heading_dev_mean_deg | 3.89 → 2.69 | 3.86 → 3.61 |
| human.contact.heading_dev_p95_deg | 20.47 → 18.43 | 17.80 → 18.43 |
| human.contact.forward_kept_mean | 0.95 → 0.98 | 0.95 → 0.97 |
| human.contact.reversal_ticks (per match) | 0.33 → 0 | 0 → 0 |
| human.stumbles_per_10min | 0 → 0.33 | 0 → 0 |
| human.contact_stumbles_per_10min | – → 0 | – → 0 |
| human.stumble_mean_ticks (mean of per-seed means) | 0 → 7.33 | 0 → 0 |
| collisions.depth.max_cm (all bodies) | 8.01 → 2.44 | 1.93 → 1.26 |
| collisions.depth.ticks_gt5cm_per_10min | 0.33 → 0 | 0 → 0 |

The CPU-only presets move slightly too (the shielding-bonus scoping and the CPU forced touch):
`collisions.depth.max_cm` 3.58 → 3.57, 2.12 → 1.79, 3.22 → 1.82 and
`collisions.depth.ticks_gt5cm_per_10min` 0.33 → 0.33, 0 → 0, 0.33 → 0 for 5v5 hard, 5v5 normal
and 11v11 normal; goals 2 → 1.67, 2.83 → 3.33, 0.50 → 0.67 (3 seeds, within noise). The hard core
holds everywhere (`collision.correction_vel_p99_mps` 0.00, no overlap deeper than 5 cm in any
human configuration).

`tests/round5_regressions.rs::human_contact_measure` (ignored; a scripted stick pattern with
protect held on alternate legs against CPU Hard, seeds 11-13, 10 min each) gives contact ticks 396 / 429 / 360, mean heading change tan 0.118 / 0.117 / 0.095 (6.7 / 6.7 / 5.4 deg), p95 0.333 (18.4 deg, the bound) on every seed, 0 reversals, 0 stumbles.

Reading: the heading change contact causes is bounded, not zero. The p95 sits exactly on the
18.4 deg bound, so on about one contact tick in twenty the non-penetration constraint or the core
response would have turned him further and the projection held it at the bound; the mean is
under 4 deg and nothing reverses. Contact stumbles stay as rare for the human as for CPU bodies
(open-play running contacts are stopped by the shell before the torsos meet), so in these matches
the stumble tier is exercised by the regression lab, not by play; the one stumble counted in 5v5
autopilot is a tackle fall (22 ticks).

Tests (`tests/round5_regressions.rs`): `human_controlled_player_keeps_steering_authority_in_contact`
(driven match, 9 000 ticks: never a jostle partner, never jostled by a CPU body, a contact stumble
never leaves `Normal`, on every contact tick the velocity keeps a positive forward component and
a heading change within the stumble bound); `torso_impact_stumbles_the_human_carrier_without_taking_the_stick`
(a 6 m/s defender into a 5 m/s human carrier, torsos 0.30 m apart: stumble 18-60 ticks at
0.6-0.8, still `Normal`, keeps the ball, ball >= 0.25 m off line, carrier displaced, and the stick
turns him to +y within 8 ticks at reduced speed); `protecting_human_carrier_in_contact_faces_away_and_is_braked`
(protect with an opponent held 0.7 m alongside: slower than protect alone by > 15 %, not a stop,
facing within 45 deg of away); `human_body_is_unpinned_and_its_contact_response_is_projected_onto_the_stick`
(core share strictly between 0 and 1; projection bounds).
