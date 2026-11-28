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

## Live-ball scramble (regression fix after the round-5 merge)

The get-up budget above (`GETUP_TOTAL_TICKS`, from coaching practice after a save) applied to every
dive, so after a parry the keeper lay on the turf for 1.4-2.3 s while the ball was loose next to
him, and attackers walked rebounds in from a keeper who, in the renderer, looked as if he had the
ball in his hands. A real keeper pops up for the second save. `scramble_for_live_ball` in `sim.rs`
now runs before the lifecycle step on every tick: when the phase is `OpenPlay`, the ball is not in
the keeper's hands and it is within `SCRAMBLE_BALL_RANGE_MM = 4 m`, a grounded dive (past
`DIVE_GROUND_TICKS`, body on the turf) is cut to `SCRAMBLE_SLIDE_TICKS = 2` remaining ticks and
`GettingUp` is capped at `SCRAMBLE_GETUP_TICKS = 20` (a third of a second: the keeper acts from his knees, as FIFA keepers do on rebounds). A keeper who
caught the ball, or whose save is dead (ball out, goal, far away), keeps the full budget. The
renderer sees `ticks_left` jump down once; its progress is derived from the counter every frame, so
it lands on the kneel of the get-up. The renderer also only plays the gather-to-chest arm pose when
the sim says the keeper owns the ball; without it the top arm reaches toward the ball.

Metrics for this: `gk.rebound_goals_conceded` (goals within 2 s of the keeper's own parry) and
`gk.dive.live_ball_down_ticks_per_10min` (grounded ticks with a live ball within 4 m).
