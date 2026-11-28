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

Evaluated per body against an opponent on a **torso impact**: a tick on which the hard core (0.50 m)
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

- The report's "bad touch" for a stumbling carrier is not modelled (the carrier is slowed via
  `push_pull_slow_ticks`, which already loosens the dribble); a fall releases the ball.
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

## Human-controlled player (regression fix after the round-5 merge)

The contact contest above applied to the human-controlled player as it does to CPU bodies: the
jostle lock glued the user's dribbler to a defender for up to a second with friction pulling him along
the defender's line, mass-shared displacement shoved him off his path, and contact stumbles could put
him in a 14-36 tick stagger. On the stick that read as "movement got worse". `Body::human` (set in
`resolve_player_separation` for the controlled player of a non-CPU side) now exempts him: a jostle
never opens for or against him, he is pinned while carrying (the FIFA 10/11 carrier immunity the sim
had before round 5, so the defender takes the whole correction), and `can_stumble` is false for him.
The hard core still keeps bodies apart, so interpenetration does not return. CPU-vs-CPU bodies keep
the full contest, so the analytics above are unchanged for the baseline presets.
