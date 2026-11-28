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

## 2. Dive lifecycle (Agent P, `sim/psfc-sim/src/sim.rs`, `state.rs`)

`PlayerActionState::Diving { ticks_left: u8, dir: Vec2, kind: u8 }` with `#[serde(default)]` on `kind`.

- `kind`: 1 = low collapse dive, 2 = mid-height dive, 3 = full-extension dive, 4 = reflex/parry (hands only).
  0 is never emitted while diving. Chosen at launch from ball height and lateral distance (thresholds from the
  report; document them in `docs/goalkeeper-dive-lifecycle.md`).
- `pub const DIVE_TOTAL_TICKS: [u8; 5]` in psfc-sim (index by kind, index 0 unused) is the full dive duration
  from launch to the end of the slide. `ticks_left` starts at `DIVE_TOTAL_TICKS[kind]` and decrements every
  tick, including during `MatchPhase::GoalScored`. Progress for the renderer is
  `1 - ticks_left / DIVE_TOTAL_TICKS[kind]`.
- Phase boundaries as fractions of progress (P sets the values from the report and records them here):
  launch `[0, a)`, airborne `[a, b)`, landing `[b, c)`, slide `[c, 1]`. Suggested starting point:
  a = 0.15, b = 0.55, c = 0.70.
- When `ticks_left` reaches 0 the keeper enters `GettingUp { ticks_left: GETUP_TOTAL_TICKS[kind], dir }`
  (`pub const GETUP_TOTAL_TICKS: [u8; 5]`), lying along `dir`; when that reaches 0 → Normal.
  Kind 4 (reflex) may use a short or zero get-up.
- Gravity, `z`/`vz` integration and action tick-down run for every player during `GoalScored` (the
  celebration must not freeze actions). Movement AI during the celebration stays as `step_celebration_drift`.
- The dive's lateral velocity profile (`gk_burst`) should follow the same phases: full speed in launch and
  airborne, decaying through landing, near zero in slide. No horizontal motion during GettingUp.
- Hashing: new fields are included in `hash_into`; snapshot loading of old states must still work
  (`#[serde(default)]`).

## 3. Render words (`sim_pack_render_state`, `sim/psfc-wasm/src/lib.rs`)

Existing trailing per-player arrays (after the ball words): `cue` words then `elev` words, each `2 * pps` long,
detected by the renderer from the packed length. Round 5 adds one more trailing array, **contact words**,
after the elev words. Detection: `hasPlayerContactWords = currPacked.length >= contactBase + pps * 2` where
`contactBase = elevBase + pps * 2`.

### 3.1 Cue word changes (Agent P)
- bits 0..=2 kick kind, 3 finesse, 4..=11 `action_ticks` (= `ticks_left` for Diving and GettingUp),
  12..=27 `dir_bam`, 28 `has_dir` — unchanged.
- **bits 29..=31: `dive_kind`** (1..=4 while Diving or GettingUp, 0 otherwise). For GettingUp `has_dir = 1`
  and `dir_bam` is the dive direction, so the renderer knows which way the body lies.

### 3.2 Contact word (Agent Q, new array)
- bits 0..=15: `contact_dir_bam` — direction from this player to the body it is in contact with (0 if none)
- bits 16..=25: `contact_strength_permille` (0..=1000) — normalised closing speed at onset, decaying while
  the contact persists (Q defines the normalisation, e.g. 1000 = closing at 6 m/s)
- bit 26: `in_contact` (bodies overlapping or within the contact slop this tick)
- bit 27: `other_is_carrier` (the touching body currently has the ball)
- bit 28: `yielded_this_tick` (this body was displaced by the separation solver this tick)
- bits 29..=31: reserved, 0

The renderer uses `in_contact`/`contact_dir`/`strength` to drive the shoulder lean, shielding arm and head
turn instead of the current distance-only `jostleWeight`.

## 4. File ownership (to keep merges clean)
- **P**: `sim.rs` dive/GettingUp lifecycle and the `GoalScored` branch of `tick()`, `state.rs` enum changes,
  `lib.rs` action code 8 and cue bits 29..=31, tests under `sim/psfc-sim/tests/goalkeeper_*`.
- **Q**: `avoidance.rs`, the overlap/contact call sites in `sim.rs` (`resolve_overlaps`, `contact_constrain`,
  push-out around L5342), new contact fields in `state.rs`, `lib.rs` contact-word array, tests under
  `sim/psfc-sim/tests/avoidance*.rs` / `contact*.rs`.
- **R**: `engine3d.js` (and `app.js` only if the kit fix needs it). R must tolerate the absence of contact
  words and `dive_kind = 0` (older WASM) by falling back to the current behaviour.
- **N**: `sim/psfc-replay/src/analytics.rs` only.
