# Round 5 contract: goalkeeper dive lifecycle, contact state, render words

This file is the shared interface between the round-5 sim agents (P: dive lifecycle, Q: body contact)
and the renderer agent (R: `host/psfc_host/web/static/engine3d.js`). Agents may refine numbers from the
research report (`reports/FIFA PES keeper dives and contact.md`) but must keep the bit layouts and names
below so the three branches merge without renegotiation. Whoever changes a number updates this file.

## 1. Player action codes (`flags_stamina_charge` bits 0..=3, `sim/psfc-wasm/src/lib.rs`)

| code | state | notes |
|---:|---|---|
| 0 | Normal | |
| 1 | Charging | |
| 2 | Tackling | |
| 3 | Sliding | |
| 4 | Diving | `ticks_left` now counts down to 0 with **no clamp**; see §2 |
| 5 | Stumbled | |
| 6 | Cooldown | unchanged, still used after tackles etc. |
| 7 | SkillMove | |
| 8 | **GettingUp** (new) | grounded recovery after a dive (and, optionally, after a fall). Player cannot move; `ticks_left` counts down to 0, then Normal. |

## 2. Dive lifecycle (Agent P, `sim/psfc-sim/src/sim.rs`, `state.rs`) — final values

`PlayerActionState::Diving { ticks_left: u8, dir: Vec2, kind: u8, burst_mm_s: u16 }`, `kind` and
`burst_mm_s` with `#[serde(default)]`. `burst_mm_s` is sim-internal (the warped lateral speed) and is
not packed into any render word.

- `kind`: 1 = low collapse dive, 2 = mid-height dive, 3 = full-extension dive, 4 = reflex/parry.
  0 is never emitted while diving (a pre-round-5 snapshot with no kind is treated as 2).
- All constants are `pub` in `psfc_sim::state` (re-exported at the crate root), indexed by kind,
  index 0 unused. Values from `reports/FIFA PES keeper dives and contact.md`, "Dive lifecycle
  constants for Agent P":

| constant | [0, low, mid, full, reflex] | meaning |
|---|---|---|
| `DIVE_TOTAL_TICKS` | `[0, 57, 76, 96, 39]` | launch to end of slide |
| `DIVE_LAUNCH_END_TICKS` | `[0, 21, 25, 31, 12]` | elapsed tick where launch (push-off) ends, body leaves the ground |
| `DIVE_CONTACT_TICKS` | `[0, 30, 37, 46, 15]` | elapsed tick of hand contact (end of airborne) |
| `DIVE_GROUND_TICKS` | `[0, 39, 52, 66, 24]` | elapsed tick of ground contact (end of landing); slide to the end |
| `GETUP_TOTAL_TICKS` | `[0, 54, 72, 90, 36]` | GettingUp duration |
| `DIVE_LAUNCH_COMPRESS_MAX_TICKS` | `[0, 3, 4, 5, 2]` | max ticks skipped at the start of launch (see below) |

- Phases by **elapsed tick** `e = DIVE_TOTAL_TICKS[kind] - ticks_left` (this replaces the a/b/c
  fractions; the equivalent fractions are low 0.37/0.53/0.68, mid 0.33/0.49/0.68,
  full 0.32/0.48/0.69, reflex 0.31/0.38/0.62): launch `[0, LAUNCH_END)`, airborne
  `[LAUNCH_END, CONTACT)`, landing `[CONTACT, GROUND)`, slide `[GROUND, TOTAL]`. Progress
  `1 - ticks_left / DIVE_TOTAL_TICKS[kind]` still works and lands on these edges exactly.
- **Launch compression**: when the ball arrives a few ticks sooner than the kind's contact tick the
  dive starts part-way into its launch, i.e. the first observed `ticks_left` can be
  `DIVE_TOTAL_TICKS[kind] - k` with `k <= DIVE_LAUNCH_COMPRESS_MAX_TICKS[kind]`; for the reflex
  parry (kind 4) on a late reaction `k` can be up to 12 (`DIVE_REFLEX_LATE_COMPRESS_MAX_TICKS`,
  the whole push-off). Renderer: start the clip at that progress, never assume the first frame is
  `ticks_left == total`.
- Live-ball branch (`docs/goalkeeper-dive-lifecycle.md`, "Live-ball branch"; no new action code):
  - ScrambleUp: with a live ball within 4 m out of reach, a grounded keeper's `ticks_left` can jump down
    once (Diving to 2 remaining, GettingUp entered or capped at 20); facing turns toward the ball while
    he gets up. The renderer derives progress from the counter every frame, never from elapsed frames.
  - GatherFromGround: GettingUp `ticks_left` is **held** (does not count down) for 12-24 ticks while the
    lying keeper's hands go to a loose ball; contact word bits 29..=30 read 1 meanwhile (§3.2), and the
    renderer must not treat the held counter as a stalled lifecycle. At hand contact the ball becomes his
    (`gk_hold_ticks` > 0) and `ticks_left` restarts at `GETUP_TOTAL_TICKS[kind]` (the dead-ball get-up
    with the ball safe), so the counter jumps up once. Play the gather-to-chest arms only when the keeper
    is the ball carrier; before that the top arm reaches toward the ball.
  - Chained re-dive: a grounded keeper (Diving past ground contact or GettingUp) can go straight back
    into `Diving { kind: 4 }` (reflex, action code 4) from the turf, once, possibly with a compressed
    start like any late reflex parry; contact word bits 29..=30 read 2 until it lands.
- `ticks_left` decrements every tick (no clamp, including during `MatchPhase::GoalScored`). When it
  reaches 0 the keeper enters `GettingUp { ticks_left: GETUP_TOTAL_TICKS[kind], dir, kind }` with
  `z = 0, vz = 0`; when that reaches 0 → Normal. Neither exit depends on `z` or on the ball.
- Vertical: the body stays on the turf through launch and takes off at `DIVE_LAUNCH_END_TICKS` with
  `vz = g·(GROUND − LAUNCH_END)/2`, so `z` returns to 0 at `DIVE_GROUND_TICKS` (apex about 0.11 /
  0.25 / 0.42 / 0.05 m). For a high intercept (> 0.88 m) the take-off is raised (up to 4 m/s) but
  capped so the body is back on the turf by the end of the dive; `z` can then still be above 0
  during the slide phase. Use the elev word's `z` for height, the phase for pose.
- Lateral velocity: the warped burst (constant) through launch and airborne up to the contact tick,
  linear decay to 20 % at ground contact, to 0 at the end of the slide, zero during GettingUp.
- Celebration: `MatchPhase::GoalScored` now lasts `CELEBRATION_TICKS = 300` (5 s, was 90); every
  player's actions, gravity and the dive lifecycle keep running; the beaten keeper finishes the dive
  and get-up, then walks to the ball; the restart waits (bounded) until nobody is Diving/GettingUp.
- Hashing: `kind` and `burst_mm_s` are hashed; GettingUp hashes as code 8 with `ticks_left`, `dir`, `kind`.
  `PlayerState::gk_recovery { branch, chain, gather_ticks }` (serde default) is hashed only when non-default.

## 3. Render words (`sim_pack_render_state`, `sim/psfc-wasm/src/lib.rs`)

Existing trailing per-player arrays (after the ball words): `cue` words then `elev` words, each `2 * pps` long,
detected by the renderer from the packed length. Round 5 adds one more trailing array, **contact words**,
after the elev words. Detection: `hasPlayerContactWords = currPacked.length >= contactBase + pps * 2` where
`contactBase = elevBase + pps * 2`.

Builds from gameplay version `0.1.1-5v5` append two signed millimetre coordinates at
`cornerBase = contactBase + 2 * pps`. During a corner these give the intended target
on the pitch, computed by the same solver that selects the receiver on release.
Other phases use two zeros so replay frames have a fixed size. Clients reading older
frames check `length >= cornerBase + 2` before accessing the coordinates.

### 3.1 Cue word changes (Agent P) — implemented as specified
- bits 0..=2 kick kind, 3 finesse, 4..=11 `action_ticks` (= `ticks_left` for Diving and GettingUp),
  12..=27 `dir_bam`, 28 `has_dir` — unchanged.
- **bits 29..=31: `dive_kind`** (1..=4 while Diving or GettingUp, 0 otherwise). For GettingUp `has_dir = 1`
  and `dir_bam` is the dive direction, so the renderer knows which way the body lies.
- Action code 8 = GettingUp in `flags_stamina_charge` bits 0..=3.

### 3.2 Contact word (Agent Q, new array)
- bits 0..=15: `contact_dir_bam` — direction from this player to the body it is in contact with (0 if none)
- bits 16..=25: `contact_strength_permille` (0..=1000) — normalised closing speed at onset, decaying while
  the contact persists (Q defines the normalisation, e.g. 1000 = closing at 6 m/s)
- bit 26: `in_contact` (bodies overlapping or within the contact slop this tick)
- bit 27: `other_is_carrier` (the touching body currently has the ball)
- bit 28: `yielded_this_tick` (this body was displaced by the separation solver this tick)
- bits 29..=30: keeper live-ball branch, `PlayerState::gk_recovery.branch` (0 dead-ball budget or not
  grounded, 1 GatherFromGround, 2 chained re-dive, 3 ScrambleUp); always 0 for outfielders. Added after
  round 5 (`contact_render_word` in `sim/psfc-wasm/src/lib.rs`); the renderer reads 1 to suspend its
  stalled-dive detector.
- bit 31 carries the jockey stance for the current tick in 5v5 from `0.1.11-5v5`. Earlier versions leave it clear.

The renderer uses `in_contact`/`contact_dir`/`strength` to drive the shoulder lean, shielding arm and head
turn instead of the current distance-only `jostleWeight`.

**Q's final values (round 5, `sim/psfc-sim/src/avoidance.rs`, `state.rs::ContactInfo`; details in
`docs/body-contact-and-jostling.md`):**
- Packing: `ContactInfo::pack_word()` / `unpack_word()` (psfc-sim), pushed as `i32` per player in
  `st.players` order (home 0..n, then away 0..n), exactly the bit layout above; bits 29..=30 carry the
  keeper live-ball branch (see above) and the WASM renderer adds the current jockey mask at bit 31.
- `contact_strength_permille = clamp(closing / 6 m/s, 0, 1) * 1000` (`CONTACT_FULL_MM_S = 6000`), so the
  sim's 4.8 m/s hard-contact threshold is 800. `closing` = the larger of the start-of-tick velocity
  closing along the contact normal and the centre approach rate over the tick. While the contact persists
  the value is `max(now, previous * 0.92)` (`CONTACT_DECAY_MILLI = 920`, half-life about 8 ticks); it is
  0 whenever `in_contact = 0`. Suggested renderer bands (report): < 170 jostle, 170-500 firm shoulder,
  > 500 impact.
- `in_contact`: centre distance after resolution `< 0.81 m + 0.01 m = 0.82 m` (shell sum + `CONTACT_SLOP_MM`),
  to the nearest body (teammate or opponent); `contact_dir_bam` points at that body, 0 when not in contact.
- `other_is_carrier`: the touching body owns the ball this tick.
- `yielded_this_tick`: the separation solver (shell or core) moved this body by more than 1 mm this tick
  (also set when not in contact, e.g. the tick a pair separates).
- Distances the renderer can expect (one-body round, `docs/body-contact-and-jostling.md` "One body"):
  no pair is jostle-locked any more (FIFA 12 removed FIFA 11's paired lock for every player), so
  side-by-side contests, like every other contact, settle at about 0.80 m (shell) for the human and CPU
  bodies alike; torso centres never below 0.49 m (hard core `CORE_RADIUS_MM = 250`, 1 cm slop), reached only
  in lunges, slides and pile-ups. The word's bits and meaning are unchanged; ease the contact pose in from
  0.8 m (the former 0.58 m jostle distance no longer occurs).
- The contact fields are sim state (the outcome ladder reads last tick's `in_contact`): serialized with
  `serde(default)`, hashed only when non-default.

## 4. File ownership (to keep merges clean)
- **P**: `sim.rs` dive/GettingUp lifecycle and the `GoalScored` branch of `tick()`, `state.rs` enum changes,
  `lib.rs` action code 8 and cue bits 29..=31, tests under `sim/psfc-sim/tests/goalkeeper_*`.
- **Q**: `avoidance.rs`, the overlap/contact call sites in `sim.rs` (`resolve_overlaps`, `contact_constrain`,
  push-out around L5342), new contact fields in `state.rs`, `lib.rs` contact-word array, tests under
  `sim/psfc-sim/tests/avoidance*.rs` / `contact*.rs`.
- **R**: `engine3d.js` (and `app.js` only if the kit fix needs it). R must tolerate the absence of contact
  words and `dive_kind = 0` (older WASM) by falling back to the current behaviour.
- **N**: `sim/psfc-replay/src/analytics.rs` only.
