# Pace of play in the browser: what was measured, what was wrong, what changed

The complaint was "the game is so much slower". Earlier write-ups measured the sim (speeds,
shots, saves) and never the running browser game. This one measures the game as a person gets it:
the page's own loop, real key events, wall-clock time.

All figures are from the build machine: headless Chromium drawing with a **software renderer**
(SwiftShader, no GPU), 1280x720, pixel ratio 1. That is a very slow device, which is what makes it
useful here. Nothing below was measured on a real GPU. The live site (the release before this
change) was measured from the same machine and matches the local "before" figures; see the last
section. The preview of this change is behind Vercel's login and could not be loaded.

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

A key pressed and released between two frames could go unseen by the sim.

| check | before | after |
|---|---|---|
| pass key down and up inside one task takes the kick-off | 3 of 5 | 5 of 5 |

(The sim takes the kick-off itself after 150 ticks; the two lost taps were taken at tick 156.)
At 60 frames a second this needs a tap under 17 ms, which a finger does not do; at the frame rates
in section 1 an ordinary tap fits between two frames. A key now stays held until one sim step has
read it.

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

## The live site (release before this change), same machine

| | result |
|---|---|
| 5v5 real-time probe | 1.8 fps, 396 ticks in 37.2 s = **0.18x** |
| 11v11 real-time probe | 1.8 fps, 402 ticks in 37.1 s = **0.18x** |
| every `/api/` request fails: engine loads | never (30 s limit) |
| every `/api/` request takes 8 s: engine ready | after 17.9 s |
| tap takes the kick-off | 0 of 5 |

These are the local "before" figures again, so the local runs stand in for the live site. The
"after" figures have only been measured locally; they need re-running against the live site once
this change is released (`node pace_checks.cjs https://<host> all`).

## Running the checks

```
cd host && uv run uvicorn psfc_host.api.app:app --port 8801 &
cd host/psfc_host/web/static/tests/pace
node pace_checks.cjs 8801 all                      # 23 checks: 18 ladder, 3 API down, 1 API slow, 1 tap
node realtime_probe.cjs 8801 5v5 out.json 1 1 30   # fps and speed against real time
node scripted_player_probe.cjs 8801 5v5 rec.json && python3 scripted_player_report.py now=rec.json
```
