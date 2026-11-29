# Body contact and jostling (round 5, Agent Q)

Research: `research_notes/FIFA PES keeper dives and contact/player_contact_and_jostling.md` and the
synthesis `reports/FIFA PES keeper dives and contact.md` ("Contact is a force-versus-resistance
contest and the carrier is not exempt", "Contact word, jostle state and outcome ladder for Agent Q").
Renderer interface: `docs/round5-sim-renderer-contract.md` §3.2. Code: `sim/psfc-sim/src/avoidance.rs`
(solver, constants), `resolve_player_separation` / `resolve_body_contacts` / `deoverlap_restart_placement`
in `sim/psfc-sim/src/sim.rs`, `ContactInfo` and the new `PlayerState` fields in `sim/psfc-sim/src/state.rs`,
the contact-word array in `sim/psfc-wasm/src/lib.rs`. Tests: `sim/psfc-sim/tests/contact.rs`,
`sim/psfc-sim/tests/avoidance.rs`, `sim::tests::restart_placements_never_overlap`.

## The problem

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
| jostle `JOSTLE_RADIUS_MM = 290` | 0.58 m | shell of an open side-by-side jostle pair: the shoulders meet | report, ANSUR II bideltoid 50.9 cm |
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

### Jostle state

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

(This is the CPU ladder; the human-controlled player's tiers are in "Human-controlled player: the
steering-authority rule" below.) Evaluated per body against an opponent on a **torso impact**: a tick on which the hard core (0.50 m)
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

## Human-controlled player: the steering-authority rule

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
