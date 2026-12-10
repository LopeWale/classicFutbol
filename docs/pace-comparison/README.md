# Pace across merged versions

Measured to answer "the game is so much slower". Each row is one merged pull request rebuilt from
its merge commit and run on the same six seeds (10-minute matches). `cpu-pace.csv` is CPU against
CPU (`pacediag`); `scripted-pad.csv` is a scripted pad on the home side against the CPU
(`humandiag`: sprint at goal, pass every 1.5 s, shoot inside 20 m, never tackle). Both tools are
in `sim/psfc-replay/examples/`.

| Commit | Pull request | Level |
|---|---|---|
| 2d467f1 | #20 | Normal (three levels then) |
| d95d1b7 | #24 | Normal |
| 266f491 | #28 | Normal |
| f2da888 | #31 | Professional |
| 2c05df1 | #32 | Professional |
| 2d6d611 | #33 | Professional |
| 005d986 | #34 | Professional |
| fca1118 | #36 plus the measuring tools | Professional |

## What changed

The large step is between #20 and #24; since #24 the pace has moved little.

| | #20 | #24 | #31 | #34 | fca1118 |
|---|---|---|---|---|---|
| 5v5 shots per match | 91.7 | 52.0 | 37.5 | 39.3 | 34.7 |
| 5v5 goals per match | 26.5 | 9.7 | 6.7 | 5.2 | 8.2 |
| 5v5 share of time sprinting | 64% | 47% | 48% | 45% | 44% |
| 5v5 mean outfield speed (m/s) | 6.30 | 5.66 | 5.73 | 5.64 | 5.55 |
| 11v11 shots per match | 44.3 | 16.2 | 14.8 | 13.5 | 14.8 |
| 11v11 goals per match | 12.3 | 1.5 | 2.5 | 2.3 | 4.0 |
| 11v11 share of time sprinting | 56% | 44% | 53% | 44% | 44% |
| Pad: button to kick, 5v5 (ticks) | 1.5 | 4.1 | 2.7 | 3.2 | 2.6 |
| Pad: button to kick, 11v11 (ticks) | 1.3 | 3.4 | 3.5 | 2.5 | 2.1 |
| Pad: top speed on the ball, 5v5 (m/s) | 9.84 | 9.28 | 9.26 | 9.30 | 9.31 |

The scripted pad is crude (it never tackles, so it has the ball about 5% of the time): its
pass and speed figures are comparable between versions, its shot and goal counts are not.

The sim costs 0.3-0.6 ms a tick natively and about 2 ms in the browser against a budget of
16.7 ms, and the drawing work per frame has not changed since #20, so none of this is the game
running in slow motion. The browser loop does slow the whole match below about 10 frames a
second (it runs at most six sim steps per frame). That was later measured and fixed: see
`docs/browser-pace/README.md` (0.19x real speed on a software renderer before, 1.00x after).
