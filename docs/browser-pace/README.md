# Pace of play in the browser: what was measured, what was wrong, what changed

The complaint was "the game is so much slower". Earlier write-ups measured the sim (speeds,
shots, saves) and never the running browser game. This one measures the game as a person gets it:
the page's own loop, real key events, wall-clock time.

All figures are from the build machine: headless Chromium drawing with a **software renderer**
(SwiftShader, no GPU), 1280x720, pixel ratio 1. That is a very slow device, which is what makes it
useful here. Nothing below was measured on a real GPU. The live site was measured from the same
machine before and after this change was released; see the last section.

## Current renderer and controls

The numbered sections describe earlier builds. In the current build, automatic graphics
checks for a software WebGL driver at startup. On those devices the lowest level draws live matches
in a CPU rasterizer with an internal resolution up to 800 × 450. It projects the same pitch, kit
textures, animated skeletons and camera as WebGL. Distant athletes use a smaller triangle set.
Stadium seating, shadows, goal nets and weather use simplified shading. The software renderer
prepares a second copy of the lit turf in column order (10 MiB for a 2048 × 1280 pitch).
Pro and end-on set pieces read adjacent texels from that copy. Camera switches reuse both layouts.
Lighting changes rebuild them from the original texture. The software path also covers player showcases and close replays. Use `?gfx=high` to force the full pipeline.

On hardware WebGL, quality adapts to the median frame time over a second. Repeated frames over
25 ms also count when they reach the 90th percentile. The renderer drops quality above 20.8 ms,
and waits for a cadence under 17.6 ms to try raising it. For live comparisons between settings, windows with at least 20 frames exclude the single slowest frame so an isolated pause cannot restart ineffective graphics changes. The `?perf=1` readout uses the mean
frame interval so missed refreshes affect the number. Run `realtime_probe.cjs` to measure actual
browser frames and simulation ticks separately. A frame interval includes browser scheduling
and rendering and does not measure physical controller-to-screen latency.

### Direction and timing during a camera cut or a late frame

The left stick supplies the kick direction. If a gamepad tap is sampled between two ticks,
returning to neutral preserves the direction and overlapping kick modifiers for that tap.
Steering again before the tick overrides the saved direction. Across a camera cut, a continuing
run briefly retains its heading. A turn or a fresh input uses the new camera immediately.

During catch-up, a pad without a usable timestamp applies its latest state on the last tick.
A polling-only device cannot reveal a tap that starts and ends between browser polls. For a
paired WebHID receiver the game also accepts timestamped button transitions, keeping up to
64 changes per seat before dropping the oldest. Pausing or changing connected seats clears
the queue. The browser input check uses synthetic controller reports and verifies the input
words actually consumed by the WASM simulation.

### Local software rendering check

Headless Chromium at 1280 × 720, pixel ratio 1, SwiftShader, automatic quality. Each run used
the same 18 scripted key events. The key delay starts at the browser key event and ends at
the start of rendering the next advanced simulation tick. These are individual local runs,
with occasional longer frames, and give no guarantee about other devices.

| Match | Duration | Average FPS | Ticks/s | Median frame | 95th percentile frame | Median key delay |
|---|---:|---:|---:|---:|---:|---:|
| 11v11 before this work | 28.15 s | 1.5 | 54.4 | 669.9 ms | 899.1 ms | 107.1 ms |
| 11v11 current | 27.90 s | 59.4 | 60.0 | 16.7 ms | 19.8 ms | 5.0 ms |
| 5v5 current | 22.94 s | 59.4 | 60.0 | 16.6 ms | 19.3 ms | 6.4 ms |

## 1. The match ran in slow motion on a slow device

Same 30 s scripted run (sprint, stop, turn, pass, shoot), before = `main` at c54bc3b.

| | frames a second | sim ticks in the run | speed against real time |
|---|---|---|---|
| 5v5 before | 1.9 | 420 in 37.8 s | **0.19x** |
| 5v5 after | 6.6 | 2,032 in 33.9 s | **1.00x** |
| 11v11 before | 1.8 | 390 in 37.3 s | **0.17x** |
| 11v11 after | 5.2 | 2,061 in 34.4 s | **1.00x** |

Cause: the loop ran at most 6 sim steps per drawn frame and threw the rest away, so below
10 frames a second the match itself slowed down. The same probe on six earlier merges
(#20, #33 to #37) gave 0.17x to 0.20x in both formats: this was always there, it did not arrive
with a recent change.

Changes:

- The loop now runs up to 60 steps a frame (1 frame a second still plays at full speed), stops
  catching up after 150 ms of stepping in one frame, and treats a gap over 1 s (tab in the
  background) as a pause, not as time to make up.
- The renderer has a quality ladder. When the typical frame over a second is slower than 24 ms it
  gives up, in order: sharpness above 1x, the post-processing pass, the shadow map, then
  resolution. The sim, input, animation and camera are the same on every rung. The picture comes
  back a rung at a time when the device has room. `?gfx=high` or `?gfx=low` pins it.
- The corner of the screen shows the build id, the graphics rung when it is not FULL, and the
  frame rate when it is under 50 (always with `?perf=1`).

`after_11v11_software_renderer.jpg` is the 11v11 match on the lowest rung on this machine: half
resolution, no shadows, no post-processing, at real speed. On FULL the picture is the same as
before the change (compared by eye on one 5v5 frame each).

The ladder's rules are checked with made-up frame times at pixel ratio 1 and 2
(`pace_checks.cjs ladder`, 18 of 18 pass): 60 and 144 frames a second and a 50 Hz display keep
FULL with zero changes over 2 minutes; a 350 ms hitch every 5 s changes nothing; a display capped
at 30 Hz, which no rung can help, is put back on FULL after 4 changes in 4 s and never touched
again in 10 minutes; a rung that cannot be held is given straight back and retried 3 times in
10 minutes; a device that speeds up gets FULL back.

## 2. The match engine waited for the season API

| check (`pace_checks.cjs`) | before | after |
|---|---|---|
| every `/api/` request fails: engine loads | never (30 s limit) | yes |
| same: exhibition match kicks off and runs | no | yes, 606 ticks in 10.1 s = 1.00x |
| every `/api/` request takes 8 s: engine ready | after 16.7 s | after 2.6 s |

Start-up awaited two API calls before it fetched the engine or started the frame loop. Now the
loop starts at once, the engine loads alongside the season data with a progress figure, and an
exhibition match falls back to the built-in squads when the API does not answer within 4 s.
The kick-off button says KICKING OFF and locks as soon as it is pressed.

## 3. A new release could run against old script files

`/` and the engine were served `no-store`; `/static/app.js`, `engine3d.js` and `three.module.js`
had no `Cache-Control` at all, so a browser decides for itself how long to keep them.

`stale_release_repro.cjs`: serve release A (files last changed 60 days ago), open it, replace it
with release B on the same address, come back with the same browser profile.

| | revisit runs | reload runs |
|---|---|---|
| before | **A** (old script, new engine) | **A** |
| after | B | B |

Now the page (never cached) names its scripts, stylesheet and engine under a build id
(`/static/b/<id>/...`, cached for good); plain URLs are revalidated every time.

**This fault did not apply to the live site.** Its responses carry
`cache-control: public, max-age=0, must-revalidate` on `/static/app.js` and `/static/engine3d.js`
(added by Vercel, read on 10 Dec 2026), so browsers there already revalidated every script. The
fault is real for the host run any other way (uvicorn directly, another platform), which is what
the reproduction above used.

## 4. A quick tap could be lost

A key pressed and released between two frames could go unseen by the sim. A key now stays held
until one sim step has read it. At 60 frames a second this needs a tap under 17 ms, which a finger
does not do; at the frame rates in section 1 an ordinary tap fits between two frames.

| check (5 trials each) | before #39 | #39 as released | with the follow-up fix |
|---|---|---|---|
| no key pressed: tick of the kick-off (control) | 156 | 153 | 152, 155 |
| pass key down and up inside one task takes the kick-off | 0 of 5 (tick 156 each) | 5 of 5 (ticks 29 to 40) | 5 of 5 (ticks 16 to 48) |
| key down, up, down inside one task, then held: player runs | 5 of 5 | **0 of 5** (0.0 m/s) | 5 of 5 (3.5 to 7.4 m/s) |
| controls for the row above: no key / plain hold | 0.0 / 7.4 m/s | 0.0 / 3.5 m/s | 0.0 / 3.1 to 7.4 m/s |

**Correction.** This section first said "3 of 5 before, 5 of 5 after", and the live-site table said
"5 of 5". The check behind those figures was wrong: it read the kick-off from the first frame not
in the kick-off phase, and frames of the menu's background match are still drawn after the click
that starts a match. With no key pressed at all it reported a kick-off at tick 72, 53 and 66, so it
passed whatever the code did. The check now reads only frames drawn with the match screen up,
needs a kick-off-phase frame first, and runs the no-key control every time. The figures above are
from the corrected check; the tap fix in #39 holds up under it.

**A fault #39 introduced, fixed here.** The held-until-read rule kept a tap's release waiting for
the next sim step. If the same key went down again before that step (tap, then hold), the waiting
release still ran and took the held key away: the player stopped until the key was pressed again.
It was found by the automated review on #39 and reproduced on the live site (0 of 5). A new press
now cancels the waiting release.

## 5. What did not get slower (scripted keyboard player, virtual 60 Hz clock)

One seed, about 8.5 minutes of match per version, ten merged versions in 5v5 and seven in 11v11.
Drawing is skipped; everything else in the page runs.

- Sprinting with the ball: 6.9 to 7.6 m/s in 5v5 and 7.6 to 7.9 m/s in 11v11, every version.
- From rest to 6 m/s: 11 to 14 ticks. Pass, key to kick: 5 ticks. Shot: 10 ticks. Every version.
- Sim step in the browser: 0.26 to 0.86 ms. Page work per frame without drawing: 2 to 4 ms.

The same run on this change (4 minutes per format): sprint with the ball 7.8 and 7.9 m/s, pass 5
ticks, shot 10 ticks. The sim is byte-for-byte the one on `main`; this change does not touch it.

So at a normal frame rate a person's player was not slower in any version. Two things in the same
recordings are worse than they should be and are not fixed by this change:

- The controlled player changes **54 times a minute in 5v5 and 62 in 11v11** while defending
  (48 to 73 across all versions). FIFA 11/12 ship with auto-switching on air balls only. Fixed in
  the follow-up change: see `docs/player-switching/README.md`.
- The scripted player's tackle presses won: 27 of 132 at #20, 11 of 114 now (5v5); 28 of 107
  then, 18 of 127 now (11v11). One seed, so a direction and not a rate.

### Tackles, followed up (8 matches per format per build)

The drop is real for the scripted player and it is the human/CPU parity change, not a fault.

| tackle presses that left our side on the ball within 0.75 s | #20 | main |
|---|---|---|
| 5v5, all presses | 144 of 461 (31%) | 84 of 427 (20%) |
| 5v5, ball coming toward or across the tackler | 105 of 199 (53%) | 63 of 220 (29%) |
| 5v5, chasing from behind | 39 of 262 (15%) | 21 of 207 (10%) |
| 11v11, all presses | 122 of 464 (26%) | 56 of 403 (14%) |
| 11v11, ball coming toward or across the tackler | 95 of 210 (45%) | 50 of 188 (27%) |
| 11v11, chasing from behind | 27 of 254 (11%) | 6 of 215 (3%) |

- At #20 a person's side won tackles at about twice the CPU's rate (`docs/human-cpu-parity.md`:
  tackles won, person-path side over CPU side, 1.94 and 2.38 before the parity work, 0.91 after).
- On the current build a tackle action wins at the same rate for both sides (`psfc-replay analyze`,
  6 seeds of 10 minutes, Professional, auto-piloted person-path side at home): 5v5 person path 62%
  of 16.5 attempts per 10 minutes, CPU 57% of 18.3; 11v11 person path 54% of 14.8, CPU 67% of 18.2.
- The scripted player presses tackle whenever it is within 1.6 m of the ball, from any side. The
  default is FIFA 12's Tactical Defending, where a mistimed press misses. No change was made.

The same recordings show the scripted player's shots, all from about 18 m at 24 m/s: 32 goals from
167 presses (5v5) and 21 from 79 (11v11) at #20; 4 from 93 and 0 from 30 on main. Between those
builds the keepers and the shot error were calibrated from research (`docs/keeper-positioning`,
`docs/shot-volume-and-accuracy`), and CPU goals fell as well (55 to 14 and 27 to 4 in the same
matches). This player never shoots from closer, so it says nothing about close finishing.

## The live site, same machine, before and after the release

"Before" is the release before this change. "After" is build `474a271868`, measured on
https://classicfutbol.vercel.app on 2026-12-10 after the change was merged and released.

| | before | after |
|---|---|---|
| 5v5 real-time probe | 1.8 fps, 396 ticks in 37.2 s = **0.18x** | 5.1 fps, 2030 ticks in 34.9 s = **0.97x** |
| 11v11 real-time probe | 1.8 fps, 402 ticks in 37.1 s = **0.18x** | 4.8 fps, 1976 ticks in 34.6 s = **0.95x** |
| every `/api/` request fails: engine loads | never (30 s limit) | loads; 607 ticks in 10.1 s = 1.00x |
| every `/api/` request takes 8 s: engine ready | after 17.9 s | after 4.0 s |
| tap takes the kick-off (corrected check, section 4) | 0 of 5 locally on the pre-#39 code | 5 of 5 |
| tap then hold keeps the player running | not affected (5 of 5 locally) | **0 of 5** until the follow-up fix is released |
| `pace_checks.cjs all` as it stood at #39 | not run (most checks need the new code) | 30 passed, 0 failed, one of them the faulty tap check |

Why 0.97x and 0.95x and not 1.00x: each run had one frame gap longer than a second in its first
three frames (1.05 s in 5v5, 1.67 s in 11v11), and the loop treats a gap over 1 s as the tab having
been suspended and does not replay it (`FRAME_GAP_IS_SUSPEND_MS`). After that gap the runs made
1961 ticks in 32.68 s (1.000x) and 1975 ticks in 32.94 s (0.999x). One run per format.

Still not measured: a real GPU, and a person playing.

## Running the checks

```
cd host && uv run uvicorn psfc_host.api.app:app --port 8801 &
cd host/psfc_host/web/static/tests/pace
node pace_checks.cjs 8801 all                      # 35 checks: 20 ladder, 3 API down, 1 API slow, 4 tap, 7 switching
node live_input.cjs 8801                          # pad taps, live motion, camera and renderer transitions
node realtime_probe.cjs 8801 5v5 out.json 1 1 30   # fps and speed against real time
node scripted_player_probe.cjs 8801 5v5 rec.json && python3 scripted_player_report.py now=rec.json
```
