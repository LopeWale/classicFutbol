# Goalkeeper dive lifecycle (round 5, Agent P)

Problem (replay video): after a goal the keeper lay frozen in the dive pose beside the near post for
the whole celebration, and the dive looked stiff. Causes: `Diving` only ended once `z <= 40 mm` with
`ticks_left` clamped at 1 (the renderer's progress saturated), and `MatchPhase::GoalScored` returned
before any action tick-down, so a player mid-action stayed frozen until `arrange_kickoff`.

Sources: `research_notes/FIFA PES keeper dives and contact/goalkeeper_dive_lifecycle.md` and the
synthesis `reports/FIFA PES keeper dives and contact.md` (sections "Both studios commit to a save
clip and warp it onto the intercept", "Landing, get-up and the conceded goal need their own exits",
"Dive lifecycle constants for Agent P"). The shared render interface is
`docs/round5-sim-renderer-contract.md` §2 and §3.1.

## How FIFA / PES do it (what the sim copies)

- A save is a committed, play-to-completion clip chosen at commit time from a library keyed on ball
  height, lateral distance and time to arrival, then warped so the hands meet the predicted
  intercept at the intercept time (EA GDC 2010 "Animation Warping for Responsiveness"; GDC 2023
  motion-matching "Match Node ... play the asset from selected frame to completion"). The clip is
  never re-chosen in flight (FIFA 22 TU1 calls a wrong-looking dive "a visual issue only").
- Fall, landing, slide and get-up are separate states with their own exits; the patch record of both
  studios (eFootball v2.0.0 "may not get on his feet after performing a save", FIFA 22 TU1/TU4,
  FC 25 TU3 "stuck around their goal posts") turns into hard rules: every grounded state exits by
  timeout, contact never cancels a save, a keeper carrying the ball does not slide over the line,
  a keeper landing on a post is pushed off it.
- After a goal the celebration is in-engine (FIFA 11+), the beaten keeper finishes his fall and
  gets up, then the game hard-cuts to the kick-off.

## State machine

```
Normal --(AI commit: schedule_dive -> Commit)--> Diving{ticks_left = TOTAL[k] - offset, dir, kind k, burst}
Diving  --(every tick: ticks_left -= 1; at 0, z = vz = 0)--> GettingUp{GETUP[k], dir, k}
GettingUp --(every tick: ticks_left -= 1; at 0)--> Normal
```

- Pure tick timeouts: no exit reads `z` or the ball. `ticks_left` can never exceed the table value
  (`min(total)` on every step), so no dive or get-up outlives its total.
- Diving: `can_control_ball()` stays true (the swept torso-to-glove capsule in
  `resolve_ball_contacts` is unchanged and covers the whole dive). A parry/tip/punch made in a dive no
  longer replaces the dive with `Cooldown` (`gk_post_save_recovery`): the dive plays through its
  landing and get-up. No re-jump (header/claim) from inside the dive.
- GettingUp: cannot act (`can_control_ball()` false), velocity forced to 0, facing held. A keeper who
  caught the ball in the dive keeps it; `gk_hold_ticks` does not count down (so he cannot
  auto-distribute while lying down) until he is back to Normal.
- Keeper carrying the ball in a dive: position held `DIVE_BALL_LINE_MARGIN_MM = 600` in front of
  the goal line. Keeper in a dive or get-up within `DIVE_POST_CLEARANCE_MM = 350` of a post is
  pushed radially off it.
- `Cooldown` keeps all its other users (tackles, kicks, non-dive saves).

## Timing table (60 Hz ticks, elapsed from launch)

| kind | role | launch ends | hand contact | ground contact | total (`DIVE_TOTAL_TICKS`) | get-up (`GETUP_TOTAL_TICKS`) | max launch compression |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | low collapse | 21 | 30 | 39 | **57** (0.95 s) | **54** (0.9 s) | 3 |
| 2 | mid-height | 25 | 37 | 52 | **76** (1.27 s) | **72** (1.2 s) | 4 |
| 3 | full extension | 31 | 46 | 66 | **96** (1.6 s) | **90** (1.5 s) | 5 |
| 4 | reflex / parry | 12 | 15 | 24 | **39** (0.65 s) | **36** (0.6 s) | 2 |

Basis: Spratford et al. 2009 (dive times initiation to contact about 0.52 / 0.61 / 0.67 s low / mid
/ high, derived from the quoted non-preferred-side lags), Ibrahim et al. 2019 (reaction 211 ± 25 ms,
contralateral push-off 480 ms, ipsilateral 400 ms; flight 0.1-0.4 s, most of a dive is push-off),
coaching practice for the get-up (second-save drill: set again 2 s after hitting the ground; 0.75 s
side-lying collapse to 2 s full extension). The edges are stored as ticks, so the renderer's
`1 - ticks_left / DIVE_TOTAL_TICKS[kind]` lands on exact phase edges. Constants:
`psfc_sim::state::{DIVE_TOTAL_TICKS, DIVE_LAUNCH_END_TICKS, DIVE_CONTACT_TICKS, DIVE_GROUND_TICKS,
GETUP_TOTAL_TICKS, DIVE_LAUNCH_COMPRESS_MAX_TICKS, DIVE_CONTACT_TOLERANCE_TICKS}`.

Kinematics inside the dive:
- Vertical: on the turf through launch; take-off at the launch edge with `vz = g·(ground − launch)/2`
  so the flight lands on the ground-contact edge (apex 0.11 / 0.25 / 0.42 / 0.05 m; low dives are
  nearly ground-hugging, Ibrahim: about 30 kg·m/s vertical momentum). A high intercept (> 0.88 m)
  raises the take-off to the pre-round-5 height mapping (2.15 m/s at 0.88 m up to 4 m/s), capped
  at `g·(total − launch)/2` so the body is down by the end of the dive (no snap into GettingUp).
- Lateral: the warped burst `burst_mm_s` (constant) through launch and airborne up to the contact
  tick, linear decay to 20 % at ground contact, then to zero at the end of the slide; zero in
  GettingUp.

## Commit: kind selection and backward scheduling (`psfc_sim::ai`)

Shot reaction hold: `max(clamp(13 − gk/20, 7, 12) + difficulty adjust, DIVE_REACTION_FLOOR_TICKS = 10)`
ticks (+3 when screened); the floor follows Ibrahim's 211 ms with no attribute effect. No pre-shot
commit path exists in this sim's keeper AI, so the report's pre-commit variant (kind 3 launch
+12-15 ticks, +0.3-0.4 m reach, zero reaction) is not implemented.

After the hold, every tick the AI integrates the free ball (`step_free_ball_kinematics`) until it
reaches the keeper's hands plane (`DIVE_HAND_LEAD_MM = 700` in front of the body, where the glove
capsule meets a shot) to get the arrival tick `Ta` and the intercept `(y, z)`. A dive is considered
when the lateral gap is `> 480 mm` and `<= 1.85 + 0.012·goalkeeping m` (`schedule_dive`):

1. Geometric class `select_dive_kind(gap, z)`: height band low `< 0.6 m`, mid `0.6-1.5 m`, high
   `> 1.5 m`; lateral offset collapse `<= 1.0 m`, mid `1.0-2.0 m`, full extension `> 2.0 m`; the
   larger class wins.
2. If `Ta <= 20` ticks the only candidate is the reflex parry (kind 4); otherwise the candidates are
   the geometric class and the faster kinds below it (3 → 2 → 1).
3. For the slowest candidate: if `Ta > contact + 2` → **Wait** (stay set, shuffle toward the
   intercept, re-plan next tick). If `contact − compress − 2 <= Ta <= contact + 2` → **Commit** with
   `start_offset = clamp(contact − Ta, 0, compress)`, so hand contact lands within ±2 ticks of
   arrival. If `Ta` is below that window, try the next faster kind. `compress` is the report's ~15 %
   (`DIVE_LAUNCH_COMPRESS_MAX_TICKS = [0, 3, 4, 5, 2]`) except for the reflex parry, which on a late
   reaction may start anywhere in its 12-tick push-off (`DIVE_REFLEX_LATE_COMPRESS_MAX_TICKS = 12`,
   see "Deviation" below).
4. Warp: `burst = (gap − 1.0 m glove offset) / (contact − offset + 1 ticks)`, between 0.6 m/s and the
   keeper's legacy peak burst (`3.55 m/s + 8 mm/s·gk + 0.6 m/s`). If even the edge of the glove
   capsule (radius `440 + 2·gk` mm, as in the contact check) cannot reach the intercept at that peak,
   the intercept is beyond reach → **NoDive**.
5. **NoDive** (too late for even the reflex, or out of reach): no futile dive; the keeper shuffles
   toward the intercept and watches (the existing non-dive branch).

The outcome is fixed by the committed trajectory (direction and speed never change in flight); the
save itself is still resolved by the unchanged contact geometry.

### Deviation from the report: late reflex parry

With the report's 15 % bound everywhere, a ball arriving fewer than 11 ticks after the 10-tick
reaction hold (most 5v5 shots: 17-20 m at 22-27 m/s reach the keeper in 20-25 ticks) gets no dive at
all, and in the 5v5 normal preset goals went from 5.7 to 26 per match. The reflex parry is hands
only and its 12-tick push-off is the floor for a full dive, not for a parry (Dicks et al.: keepers
start 50-350 ms before contact; PES 2017 "instant reaction to shot to the side they are not
expecting"), so for kind 4 alone the launch may be compressed to its take-off edge. Hand contact is
still scheduled within ±2 ticks of arrival.

## Celebration (`MatchPhase::GoalScored`)

- `CELEBRATION_TICKS = 300` (5 s, was 90; report range 300-480 ticks, FIFA 11-13 interactive window).
  The match clock (`clock_ticks`) does not run during it, so per-10-minute analytics are not diluted.
- Every tick: `step_dead_ball_bodies` runs gravity (`z`, `vz`) and the action timers of every player
  (Diving → GettingUp → Normal, Sliding/Tackling → Cooldown → Normal, Stumbled/Cooldown → Normal,
  Charging/SkillMove → Normal). A Diving body keeps its own dive velocity profile (momentum
  preservation, FC 24); a GettingUp body lies still. `step_celebration_drift` never moves a body in
  the dive lifecycle.
- Choreography: the scorer runs toward the corner flag and slows on arrival; his teammates jog after
  him; the conceding keeper, once Normal, walks to the ball; the conceding outfielders slow down and
  walk back toward their own half.
- The restart is a hard cut to `arrange_kickoff` when the timeout expires. If a player is still in
  the dive lifecycle then (cannot happen with 300 ≥ 96 + 90, kept as a guard) the cut waits for him;
  that wait is bounded by the dive and get-up timeouts. No skip button was added (no existing input
  maps to it cleanly).

## Tests

`sim/psfc-sim/tests/goalkeeper_dive_lifecycle.rs`: table values, backward scheduling (every commit
within ±2 ticks), every kind ending on its timeout with `z` held at 0.9 m, Diving → GettingUp →
Normal with no movement while getting up, a goal scored against a keeper mid-dive (he is Normal with
`z = 0` before the celebration ends; nobody grounded at the restart), old-format `Diving` without
`kind` loading, the kind hashed, and a 216-shot save-rate guard (saves must not fall below the
round-4 value of 148; hand contact within 2 ticks of arrival on ≥ 95 % of dives; keeper upright at
every restart).

## Measurement (round-4 baseline procedure, `psfc-replay analyze --preset baseline --seeds 3 --seed-base 1 --minutes 10`)

Teams mean per match; before = round-4 head `eeccc24` (hashes match `docs/match-analytics-round4.md`),
after = this branch. Save % = `gk.saves / match.shots_on_target` (teams mean). The match clock does
not run in `GoalScored`, so `open_play_minutes` stays 10.00 and the longer celebration only adds dead
ticks (`ticks_simulated`), it does not shift per-10-minute rates.

| preset | goals/match before → after | gk.saves | gk.parries | gk.catches | save % |
|---|---|---|---|---|---|
| 5v5 hard | 11.33 → 5.33 | 19.17 → 20.00 | 17.33 → 17.17 | 1.83 → 2.83 | 79.9 → 89.6 |
| 5v5 normal | 5.67 → 7.33 | 20.33 → 21.83 | 19.17 → 18.33 | 1.17 → 3.50 | 88.4 → 86.2 |
| 11v11 normal | 4.33 → 1.67 | 8.00 → 7.83 | 6.33 → 7.17 | 1.67 → 0.67 | 80.0 → 90.4 |
| 5v5 autopilot-hard | 8.67 → 10.33 | 17.33 → 14.67 | 14.33 → 12.33 | 3.00 → 2.33 | 96.3 → 89.8 |
| 11v11 autopilot-normal | 8.00 → 4.00 | 8.17 → 10.50 | 7.50 → 8.67 | 0.67 → 1.83 | 69.0 → 94.0 |

Three seeds per preset, so single-preset moves of one or two goals are within noise. The extra goals
in the two 5v5 presets that got worse were not classified one by one; in the goals inspected, one was
a rebound conceded while the keeper was still getting up (0.6-1.5 s on the turf where the old code
stood him up 0.2 s after landing), which is the expected cost of a realistic get-up. The constructed 216-shot
battery (first shot only) goes from 148 saves / 68 goals to 204 / 12.

## Live-ball branch (replaces the round-5 "live-ball scramble" stop-gap)

Spec: `reports/FIFA keeper recovery contact and flow.md`, sections "FIFA 10-14 keepers caught most
saves...", "When the ball does stay live...", "Where the round-5 numbers were misapplied" and
recommendations 1-7. Tags as in the report: **[FIFA: demonstrated]** an EA / Konami statement, manual
or patch note establishes the behaviour; **[Inferred]** reconstructed from such statements;
**[Estimate]** a number chosen because no franchise publishes it. Ticks at 60 Hz.

The get-up budget above (`GETUP_TOTAL_TICKS`) came from a dead-ball reset drill and was applied to
every landing, so after a parry the keeper lay on the turf for 1.4-2.3 s beside a loose ball. The
PR #28 stop-gap (`scramble_for_live_ball`) only modelled "stand up, then act". FIFA's patch record
describes a branching post-save state machine instead (FIFA 18 TU 1.06, FIFA 19 TU2, FIFA 20 TU4,
FIFA 21, FIFA 22 TU1, FC 26 October update). `gk_live_ball_branch` in `sim.rs` runs it on every
open-play tick on which the keeper is **grounded** (Diving past `DIVE_GROUND_TICKS` with the body
down, or GettingUp) and does **not** hold the ball, before his lifecycle step. Exit (d) also covers
a held ball, a dead ball and every phase other than OpenPlay. The branch lives in
`PlayerState::gk_recovery { branch, chain, gather_ticks }` (serde default, hashed only when
non-default, reset once he is Normal). **[FIFA: demonstrated]** for the four exits; tick values
**[Estimate]**.

| branch (`GK_BRANCH_*`) | condition | what happens | values |
|---|---|---|---|
| (a) GatherFromGround (1) | loose ball, `z <= 0.9 m`, inside his own box, not a deliberate back pass, within reach now **and** where the free-ball model puts it at hand contact | from Diving he goes to GettingUp at full budget; the get-up counter is **held** while his hands go to the ball; at hand contact, if the ball is still loose and within reach + 0.15 m, he holds it (`owner`, `gk_hold_ticks = 105`, offside cleared) and the get-up counter restarts at `GETUP_TOTAL_TICKS[kind]`: the dead-ball budget, run with the ball safe. If an attacker reaches the ball first (by tick), the branch is re-evaluated. | reach = glove capsule `440 + 2·gk` mm + `GATHER_SWEEP_MM = 600` (1.20 m at gk 82, 1.22 m at 88; report 1.0-1.3 m) **[Estimate]**; hands arrive `12 + 12·d/reach` ticks after the decision, `GATHER_MIN_TICKS..=GATHER_MAX_TICKS = 12..=24` **[Estimate]**, bounded by the 0.40 s single-limb push-off. Branch **[Inferred]** (FIFA 18 TU 1.06, FIFA 19 TU2; Law 12: a save is not control, so re-handling is legal). |
| (b) Chained re-dive (2) | `chain < GK_MAX_CHAIN = 1`; an opponent's ball moving at his goal (`> 5.2 m/s`; a live shot at least `DIVE_REACTION_FLOOR_TICKS = 10` ticks old, or `> 9 m/s` without a shot flag) reaching his hands plane within `|y| <= goal_hw + 0.5 m`, `z <= REDIVE_MAX_Z_MM = 1.0 m`, lateral gap `<= REDIVE_REACH_PERMILLE = 50 %` of the standing dive reach `1.85 + 0.012·gk` m, arriving within the reflex window (`<= DIVE_CONTACT_TICKS[4] + 2 = 17` ticks) | `Diving { kind: 4 }` from the turf, scheduled backward like a late reflex parry (start offset up to 12, hand contact within ±2 ticks), burst capped at half the standing maximum; the contact check limits the ball height to 1.0 m. The chain count survives his landing, so a third dive needs him to stand first. | 15 ticks to hand contact (`DIVE_CONTACT_TICKS[4]`); reach fractions **[Estimate]**; chained saves with the first constraining the second **[FIFA: demonstrated]** (FIFA 21). |
| (c) ScrambleUp (3) | live ball (loose or carried by anyone but him) within `SCRAMBLE_BALL_RANGE_MM = 4 m`, none of the above | slide cut to `SCRAMBLE_SLIDE_TICKS = 2`, get-up entered or capped at `SCRAMBLE_GETUP_TICKS = 20`; facing turns toward the ball during the get-up (turn-rate limited as usual), then normal locomotion | 22 ticks from the grounded decision to Normal, inside the report's 18-30 band **[Estimate]**; face-the-ball **[FIFA: demonstrated]** (FIFA 11 "urgency", FC 26 October update). |
| (d) Dead-ball budget (0) | ball held, dead or far, or not OpenPlay | the unchanged `GETUP_TOTAL_TICKS = [0, 54, 72, 90, 36]` | cause-specific get-up **[FIFA: demonstrated]** (FIFA 22 TU1). |

The airborne phase (launch, flight, landing up to `DIVE_GROUND_TICKS`) is never cut: the keeper is
committed to the clip. A gather in progress when play stops is abandoned (dead-ball budget).

### Catching (recommendation 6)

FIFA 10-14 keepers "would catch most balls they touched" (EA, FIFA 15 keeper rewrite) and Handling
sets catch-versus-parry frequency **[FIFA: demonstrated]**. In `resolve_ball_contacts`:

- any keeper contact at or below `GK_CERTAIN_CATCH_MM_S = 9 m/s` is a clean catch (was 12.8 + 0.044·gk
  m/s, 11.5 + 0.030·gk inside 7.2 m) **[Estimate]**;
- up to the torso limit `GK_TORSO_CATCH_BASE_MM_S + GK_TORSO_CATCH_PER_POINT_MM_S·gk = 6.0 + 0.2·gk
  m/s` (20 m/s at 70, 24 m/s at 90; report: about 20 and 24) the catch is a roll on the match's
  deterministic RNG with P = 1 for a ball meeting the torso (gap from the body centre to the ball
  path `<= GK_TORSO_GAP_MM = 0.6 m`, `<= GK_TORSO_MAX_Z_MM = 1.6 m` above him), falling linearly to
  half at full extension (`GK_CATCH_FULL_EXTENSION_LOSS_PERMILLE = 500`; full reach 1.05 m + glove
  capsule in a dive, `0.53 + 0.002·gk` m standing; height over 0.7 m above the torso band), ×0.6
  with an opposing outfielder within `GK_CATCH_CONTEST_RANGE_MM = 1.2 m` of the ball (report: about
  40 % less), ×(1 − 0.15 at the limit speed) (`GK_CATCH_SPEED_LOSS_PERMILLE = 150`), ×0.85 for a
  strike inside 7.2 m, ×`min(1, 0.70 + 0.004·gk)` for handling. All numbers **[Estimate]**;
- faster shots, crowded high crosses and shots meeting him under the bar (the existing tip-over
  test) are never caught.

Measured catch share of saves in the baseline presets: 59-73 % pooled per preset (report target
55-70 %), was 9-20 %.

### Deflections and the lying body (recommendation 5)

- **Parry steering**: every parry is run forward through the spin-free free-ball model
  (`gk_deflection_is_safe`, up to 4 s). If it would go into his goal or come to rest (below 1 m/s on
  the turf) in the central channel `GK_CENTRAL_CHANNEL_DEPTH_MM = 6 m` in front of the goal line
  between the posts, `steer_gk_deflection` turns it toward the planned touchline in four steps (30°
  into the pitch down to straight at the touchline), then the other touchline, and pushes a soft
  deflection harder (×1.5, ×2.2, ×3, at most 9 m/s) until one is safe. Steering rule **[FIFA:
  demonstrated]** (FIFA 20 TU2, FC 25 TU4, FC 26 Deflection Control); channel **[Estimate]**. In the
  baseline presets the existing parry vector already passed the check on every save, so the
  steering is a guard rather than a change there; it acts on body blocks and soft deflections.
- **Grounded torso collider**: a keeper in GettingUp is a capsule `GK_BODY_HALF_LEN_MM = 0.9 m`
  either side of his centre along the lying direction, radius `GK_BODY_RADIUS_MM = 0.25 m` (+ ball
  radius), for balls up to `GK_BODY_MAX_Z_MM = 0.5 m` moving into him (`resolve_grounded_keeper_body`,
  run before the normal contact candidates). The ball keeps 45 % of its pace (2.5-11 m/s), is
  steered like a parry, and counts as a save (Save event "blocks it with his body") when it was a
  shot. A keeper still in Diving is covered by the existing swept glove capsule. Body as collider
  **[FIFA: demonstrated]** (FIFA 18 TU3, FIFA 21, FIFA 22 TU4); capsule **[Estimate]**.

### Renderer

No new action code. ScrambleUp and GatherFromGround are GettingUp (code 8), the re-dive is Diving
kind 4. The contact render word carries `gk_recovery.branch` in bits 29..=30
(`docs/round5-sim-renderer-contract.md` §2 and §3.2); the renderer reads 1 (gather) to keep its
stalled-dive detector from advancing the get-up pose while the counter is held. The gather-to-chest
arm pose still plays only when the keeper owns the ball; until then the top arm reaches toward it
(PR #28 behaviour, recommendation 12 **[Inferred]**). The bundled `psfc_wasm.wasm` was not rebuilt in
this change.

### Not done here

Recommendation 7 (a `gk_ability` 0-100 multiplier on reaction delay and deflection softness) is not
implemented.

### Measurement (`psfc-replay analyze --preset baseline --seeds 3 --seed-base 1 --minutes 10 --per-seed`)

Teams mean per match, before = `docs/match-analytics-round5-fix.json` (the PR #28 head), after =
this change.

| metric | 5v5 hard | 5v5 normal | 11v11 normal | 5v5 autopilot-hard | 11v11 autopilot-normal |
|---|---:|---:|---:|---:|---:|
| gk.rebound_goals_conceded | 0 → 0.17 | 0.50 → 0 | 0 → 0 | 0.33 → 0 | 0.33 → 0 |
| gk.goals_conceded | 2 → 2.17 | 2.83 → 1.17 | 0.50 → 0.33 | 3.50 → 2.50 | 2.17 → 1.67 |
| gk.dive.live_ball_down_ticks_per_10min | 389.83 → 261.17 | 447.50 → 283.14 | 154.33 → 85.32 | 343.17 → 246.50 | 175.81 → 96.16 |
| gk.dive.live_ball_down.gather_ticks_per_10min | n/a → 0 | n/a → 0 | n/a → 0 | n/a → 0 | n/a → 0 |
| gk.dive.live_ball_down.redive_ticks_per_10min | n/a → 0 | n/a → 0 | n/a → 0 | n/a → 1.67 | n/a → 0 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | n/a → 36.83 | n/a → 42.16 | n/a → 12.16 | n/a → 35.17 | n/a → 11.31 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | n/a → 224.33 | n/a → 240.98 | n/a → 73.16 | n/a → 209.67 | n/a → 84.85 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | n/a → 214.50 | n/a → 233.15 | n/a → 71.16 | n/a → 200 | n/a → 83.02 |
| gk.catch_share_pct | n/a → 59.29 | n/a → 59.46 | n/a → 56.98 | n/a → 45.48 | n/a → 64.62 |
| gk.parry_central_rest_pct | n/a → 5.42 | n/a → 3.52 | n/a → 0 | n/a → 0 | n/a → 8.33 |
| gk.saves | 19.17 → 20.50 | 23.17 → 21.17 | 9.33 → 6.33 | 17.83 → 18.50 | 10.67 → 7.33 |
| gk.catches | 3 → 12.17 | 3.50 → 12.67 | 0.83 → 3.83 | 2.17 → 10.83 | 2.17 → 5.33 |
| gk.parries | 16.17 → 8.33 | 19.67 → 8.50 | 8.50 → 2.50 | 15.67 → 7.67 | 8.50 → 2 |
| gk.dive.to_normal_mean_ticks | 56.25 → 62.31 | 51.15 → 63.47 | 73.66 → 75.11 | 55.07 → 62.39 | 69.34 → 89.39 |
| match.goals | 2 → 2.17 | 2.83 → 1.17 | 0.50 → 0.33 | 3.50 → 2.50 | 2.17 → 1.67 |
| match.shots | 26.33 → 25.50 | 27.83 → 27.50 | 12.67 → 9.67 | 23.50 → 23.33 | 17.33 → 13 |
| match.shots_on_target | 21 → 21.50 | 25.50 → 22 | 10.33 → 6.67 | 18 → 18.17 | 11.50 → 8.83 |

`gk.catch_share_pct` is the mean of each side's per-match share (a side with few saves weighs as
much as one with many); the pooled share (sum of catches over sum of saves) is 59 / 60 / 61 / 59 /
73 % (before: 16 / 15 / 9 / 12 / 20 %). `gk.dive.to_normal_mean_ticks` rises because most dives now end in a catch,
and a keeper holding the ball takes the full dead-ball get-up (he cannot be robbed while down), where
a parried ball used to send him into the 22-tick scramble. `live_ball_down.*` splits `gk.dive.live_ball_down_ticks` by branch: gather + redive +
scramble + dead_ball = the total, and `airborne` (the uncut dive proper) is the part of dead_ball
that remains on purpose, 95-98 % of it. No GatherFromGround occurred in the baseline matches:
parries leave at about 13 m/s and are out of reach within a tick or two, and the slow loose balls the gather
is for (body blocks, tip-downs) are rare in CPU-vs-CPU play. It is exercised by the tests. The
goal rate falls in four of five presets (5v5 hard 2 → 2.17) because rebounds vanish once most saves are caught. The report's diagnosis is that
80 % of shots are on target and 90-95 % of those are saved; that is its match-flow and
shot-selection work, not part of this change.

Metrics: `gk.rebound_goals_conceded` (goals within 2 s of the keeper's own parry),
`gk.dive.live_ball_down_ticks_per_10min` and its `gk.dive.live_ball_down.<branch>_ticks_per_10min`
split, `gk.catch_share_pct`, `gk.parry_central_rest_pct` (parries coming to rest in the 6 m central
channel, or conceded; target at or below 15 %).

Tests (`sim/psfc-sim/tests/goalkeeper_dive_lifecycle.rs`): a ball 1.0 m from the grounded keeper is
gathered in 12-24 ticks and held, with the dead-ball budget restarting; a ball 3 m away gives
ScrambleUp, Normal within 30 ticks, turned toward the ball; a held ball keeps the full dead-ball
budget; a follow-up shot gives exactly one chained reflex dive, and none once chained; a low shot
into the lying body is blocked and never goes in. `round5_regressions.rs` keeps the scramble budget
(20 + 8 ticks) unchanged. `sim.rs` unit test: unsafe soft and backward deflections are steered safe.
