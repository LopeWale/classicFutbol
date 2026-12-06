# Current sim: measured keeper positioning (before any change)

Measured with `sim/psfc-replay/examples/gkposdiag.rs` on main at 990fb2d. CPU v CPU, Professional
both sides, seeds 1-12, 10-minute matches, both formats. Both formats use the full 7.32 x 2.44 m
goal; five-a-side is a 63.7 x 46.6 m pitch with an 11.5 m box, eleven-a-side 105 x 68 m with a
16.5 m box.

"Depth" is the keeper's distance from his goal line. "Off ball line" is how far he stands from
the straight line between the ball and the goal centre, measured at his depth. "Moving" means
faster than 1 m/s. Speeds come from position change between ticks. "Goal share" is goals per
shot (all shots, not only on target), counted when a goal follows the shot within 4 seconds.

## Open play, opponent has the ball or it is loose

| Format | Ball distance from goal | Ticks | Depth mean | Depth max | Off ball line | Keeper speed | Moving |
|---|---|---|---|---|---|---|---|
| 5v5 | 0-6 m | 7,539 | 3.10 m | 5.61 m | 1.39 m | 2.41 m/s | 61% |
| 5v5 | 6-11 m | 22,300 | 2.85 m | 5.70 m | 0.79 m | 2.73 m/s | 67% |
| 5v5 | 11-16.5 m | 73,016 | 2.96 m | 5.42 m | 0.46 m | 1.70 m/s | 50% |
| 5v5 | 16.5-25 m | 142,263 | 3.00 m | 5.30 m | 0.41 m | 0.84 m/s | 30% |
| 5v5 | 25-40 m | 207,940 | 3.13 m | 3.72 m | 0.22 m | 0.47 m/s | 18% |
| 5v5 | 40-60 m | 197,182 | 3.19 m | 3.51 m | 0.22 m | 0.24 m/s | 10% |
| 11v11 | 0-6 m | 3,713 | 3.12 m | 8.09 m | 1.48 m | 2.66 m/s | 65% |
| 11v11 | 6-11 m | 10,443 | 3.24 m | 10.05 m | 0.91 m | 3.25 m/s | 74% |
| 11v11 | 11-16.5 m | 26,678 | 3.45 m | 8.25 m | 0.63 m | 3.00 m/s | 76% |
| 11v11 | 16.5-25 m | 54,051 | 3.85 m | 7.99 m | 0.55 m | 2.20 m/s | 62% |
| 11v11 | 25-40 m | 114,767 | 4.47 m | 7.22 m | 0.45 m | 0.89 m/s | 30% |
| 11v11 | 40-60 m | 197,408 | 4.64 m | 5.27 m | 0.34 m | 0.50 m/s | 19% |
| 11v11 | 60 m+ | 260,946 | 4.81 m | 5.29 m | 0.26 m | 0.31 m/s | 12% |

## At the tick a shot is struck

| Format | Shot distance | Shots | Depth mean | Depth max | Off ball line | Keeper speed | Moving | Goal share |
|---|---|---|---|---|---|---|---|---|
| 5v5 | 0-6 m | 21 | 2.70 m | 4.48 m | 0.56 m | 2.83 m/s | 76% | 43% |
| 5v5 | 6-11 m | 103 | 3.15 m | 5.50 m | 0.51 m | 2.10 m/s | 58% | 28% |
| 5v5 | 11-16.5 m | 238 | 3.22 m | 5.38 m | 0.26 m | 0.95 m/s | 28% | 28% |
| 5v5 | 16.5-25 m | 40 | 3.15 m | 3.24 m | 0.19 m | 0.18 m/s | 5% | 10% |
| 11v11 | 0-6 m | 5 | 1.94 m | 2.28 m | 0.69 m | 2.10 m/s | 80% | 40% |
| 11v11 | 6-11 m | 71 | 3.64 m | 7.90 m | 0.37 m | 2.91 m/s | 70% | 44% |
| 11v11 | 11-16.5 m | 104 | 3.64 m | 8.05 m | 0.35 m | 2.65 m/s | 71% | 17% |
| 11v11 | 16.5-25 m | 8 | 4.57 m | 6.63 m | 0.21 m | 0.99 m/s | 63% | 13% |

## What the numbers show

- The keeper's depth barely changes with where the ball is: about 3 m in 5v5 at every distance,
  3.1-4.8 m in 11v11. He does not drop towards his line as a shot becomes likely, and in 11v11
  he is deepest off his line (4.5-4.8 m) when the ball is furthest away, not far enough to
  sweep and not on his line either.
- At the strike he is 3.2-3.6 m off his line on average for shots from 6-16.5 m, with single
  cases at 8 m (11v11) and 5.5 m (5v5).
- He is moving faster than 1 m/s at the strike for 58-76% of shots from inside 11 m in both
  formats, and for 71% of shots from 11-16.5 m in 11v11, at a mean 2.1-2.9 m/s. He is not set.
- Laterally he is close to the ball line at the strike (0.2-0.6 m off it).
- The 11v11 0-6 m and 16.5-25 m rows rest on 5 and 8 shots; treat them as too few to read.
