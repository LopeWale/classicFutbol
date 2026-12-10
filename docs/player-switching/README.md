# Player switching: FIFA 11/12's default

The game moved a keyboard player's control to another team-mate **43 to 45 times a minute** while
their side was without the ball. About 27 of those came each time the opponent struck a pass. This
change ships FIFA 11/12's default, Auto Switching **Air Balls** with Move Assistance **None**, and
makes that setting do what FIFA's does. Game-made switches fall to **10 a minute in 5v5 and 13 in
11v11**; switches on the opponent's passes fall to about 2 a minute.

## What FIFA 11/12 do (research already in the repo)

`research_notes/Football laws and FIFA engine design/fifa_controls_and_difficulty.md`, lines 79-88:

- FIFA 11 and FIFA 12 ship with "Auto switching: Air balls; Auto switching move assistance: None"
  (three posters for FIFA 11, one settings list for FIFA 12; one German-language post lists Auto and
  High, which reads like a beginner profile).
- FIFA 11 preview: "a new switch option allows for auto switching to occur only with high balls".
- Later in-game text: "Air Balls: CPU will switch for you on Lobs and Crosses. Auto: CPU will switch
  to the best player for you."
- FC 24 explainer: the switch happens "when the ball is 8 feet in the air or higher. This Auto Switch
  occurs once ... An Auto Switch can also occur during a loose ball situation, such as when a
  defender gets a touch on a pass."

## What the game did

The shipped default was Auto with Low. The Air Balls setting existed but was not FIFA's: it switched
on any free ball above 0.85 m and on every free ball on the ground, the opponent's passes included.

Where the game's switches came from (released build, 8 matches of 4 minutes per format, scripted
keyboard player, switches per minute without the ball):

| the ball at the switch | 5v5 | 11v11 |
|---|---|---|
| opponent's struck ball rolling (over 9 m/s) | 27.9 | 25.8 |
| our own pass, or the moment we lost the ball | 7.4 | 8.6 |
| opponent on the ball | 5.1 | 4.2 |
| opponent's loose ball (9 m/s or less) | 2.8 | 2.9 |
| free ball we touched last | 1.6 | 0.8 |
| ball above 2.4 m | 0.2 | 0.5 |
| **all game-made switches** | **45.0** | **42.8** |

## The rule now (`air_or_loose_ball_for` in `sim/psfc-sim/src/sim.rs`)

With Air Balls selected the game moves control only when nobody has the ball and one of these holds:

1. the ball climbs through 2.4 m (once per flight, on the tick it passes that height);
2. the ball is free on the ground and our side touched it last;
3. the ball is free on the ground after the opponent's touch, it is not their pass on its way
   (struck within the last 2 seconds and still over 2.5 m/s), and it is not moving faster than 9 m/s.

The player's own pass still hands control to the receiver, and the switch key works as before, in
every setting. Auto and Manual are unchanged. CPU sides always use Auto, so CPU-v-CPU play is
unchanged: 10 of 10 matches (5 seeds per format) end on the same state hash before and after.

The 2.4 m height is the FC 24 figure; no FIFA 11/12 figure was found. Rule 3 follows the FC 24
description of loose balls. FIFA 11's own wording says "only with high balls", so rules 2 and 3 may
be more than FIFA 11 did. After the change, the switches that are neither our own pass nor an air
ball come to 2.5 a minute in 5v5 and 3.8 in 11v11. The "opponent's struck ball" row below is sorted
by who last had the ball, while the rule uses who last touched it; the 1.5 to 2.2 a minute left in
that row were not examined one by one.

## Default and stored settings

- First visit: Air Balls, None.
- A browser that still holds the old shipped pair (Auto, Low) is moved to Air Balls, None once. Any
  other stored choice is left alone, and choosing Auto again afterwards sticks.

Browser checks (`pace_checks.cjs <port> switching`): 7 of 7 pass on this change; on the released
build the two that test the new default fail and the other five pass.

## Before and after in the browser

Scripted keyboard player against the CPU at Professional, virtual 60 Hz clock, 8 matches of 4 minutes
per format per build. The player chases the ball, tackles in range, and presses the switch key when a
team-mate is 4 m nearer the ball than the player in control, at most once every 50 frames.

| 5v5 | Auto, Low (released) | Air Balls, None (this change) |
|---|---|---|
| switches a minute without the ball, mean (range) | 70.1 (63.0-75.7) | 20.0 (17.5-21.8) |
| made by the game | 45.0 (39.3-50.1) | 10.0 (8.6-12.3) |
| made by the player, switch key | 25.1 (22.1-27.9) | 10.0 (7.9-11.7) |
| game switches: opponent's struck ball rolling | 27.9 | 1.5 |
| game switches: opponent on the ball | 5.1 | 0.0 |
| game switches: our own pass or loss of the ball | 7.4 | 6.8 |
| game switches: ball above 2.4 m | 0.2 | 0.7 |
| seconds one player stays under control (median) | 0.55 | 1.02 |
| metres from the ball while the opponent has it (median) | 2.6 | 2.7 |
| possession, mean (range) | 49% (42-57) | 48% (43-51) |
| tackle presses won / made | 65 / 427 (15%) | 41 / 351 (12%) |
| passes that reached a team-mate | 28 of 92 (30%) | 38 of 102 (37%) |
| goals for-against, W-D-L | 4-14, 0-1-7 | 2-5, 0-5-3 |

| 11v11 | Auto, Low (released) | Air Balls, None (this change) |
|---|---|---|
| switches a minute without the ball, mean (range) | 72.7 (67.4-77.0) | 23.9 (19.6-25.9) |
| made by the game | 42.8 (37.9-45.8) | 12.9 (10.0-14.5) |
| made by the player, switch key | 30.0 (28.3-31.6) | 11.0 (9.5-12.7) |
| game switches: opponent's struck ball rolling | 25.8 | 2.2 |
| game switches: opponent on the ball | 4.2 | 0.0 |
| game switches: our own pass or loss of the ball | 8.6 | 7.7 |
| game switches: ball above 2.4 m | 0.5 | 1.4 |
| seconds one player stays under control (median) | 0.58 | 0.86 |
| metres from the ball while the opponent has it (median) | 2.8 | 2.5 |
| possession, mean (range) | 54% (49-59) | 52% (44-55) |
| tackle presses won / made | 44 / 403 (11%) | 49 / 435 (11%) |
| passes that reached a team-mate | 94 of 157 (60%) | 69 of 144 (48%) |
| goals for-against, W-D-L | 0-4, 0-5-3 | 1-6, 1-3-4 |

What the tables show:

- The switching fault is fixed in both formats: the game takes control away a quarter to a third as often,
  and the player presses the switch key less than half as often, because they no longer have to take
  back a player the game took from them.
- The player is no further from the ball while defending.
- Results (possession, tackles, goals) do not separate the two builds over 8 matches. The scripted
  player is crude: it wins 0 of 16 matches on the released build and 1 of 16 on this one.

One difference is not explained. In 11v11 the opponent cut out 39% of the scripted player's passes on
the released build and 52% on this one; in 5v5 it went the other way, 70% to 62%. The pass itself is
the same in both (11.8 m/s, 0.77 s to a team-mate, 0.6 switches during the flight), and a third set
with Air Balls and Move Assistance Low gives the same 11v11 figure (70 of 154, 45%), so Move
Assistance is not the cause. The scripted player passes on a timer, wherever it is; what differs is
where it is when the timer fires.

In the match the top bar reads `SW: AIR` with the new default (`SW: AUTO` before).

## Tests

- Sim: 212 passed, 0 failed (`cargo test --workspace --release`). The switching test now covers Air
  Balls: no switch while the opponent dribbles, none on the opponent's pass in flight, none at
  1.45 m, a switch on the tick the ball climbs through 2.4 m, and a switch on a loose ball.
- Host: 24 passed. Control profile: 1 passed.

## Running it

```
node host/psfc_host/web/static/tests/pace/pace_checks.cjs <port> switching
node host/psfc_host/web/static/tests/pace/scripted_player_probe.cjs <port> <5v5|11v11> out.json <seed> 14400 q [auto/low]
python3 host/psfc_host/web/static/tests/pace/scripted_player_report.py before=a.json after=b.json
```

## Not verified

- Played by a person: all of the above is a scripted player. Whether Air Balls feels right needs a
  person on a keyboard or pad.
- The exact height and loose-ball behaviour of FIFA 11/12's Air Balls: only later-title figures exist.
