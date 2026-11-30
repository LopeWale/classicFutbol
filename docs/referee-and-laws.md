# The referee and the Laws of the Game

`sim/psfc-sim/src/referee.rs` is the sim's referee. Like FIFA 12's, it is one function applied to every contact the physics produces, the same way for all 22 players. It never asks who controls a player: the "disciplined CPU" comes from the AI's tackle choices, not from the referee ([Dutch Referee Blog, Jaramillo 2011](https://www.dutchreferee.com/referee-decisions-will-be-more-realistic-in-fifa/); `research_notes/Football laws and FIFA engine design/fifa_physical_contact_and_referee.md`, key question 4). It does not move anybody. It reads positions, velocities, facings, actions and the ball, and returns calls; `sim.rs` turns each call into a restart, a card or advantage.

This covers rows 8-12, 16 and 17 of `reports/Football laws and FIFA engine design.md`.

## Edition

| Format | Rule book | Constant |
|---|---|---|
| 11-a-side | **IFAB Laws of the Game 2026/27**, in force from 1 July 2026 | `referee::LAWS_EDITION` |
| 5-a-side | **EA SPORTS FC 25/26 Rush** ([EA Pitch Notes, FC 25 Rush deep dive](https://www.ea.com/games/ea-sports-fc/fc-25/news/pitch-notes-fc-25-rush-deep-dive)), with Law 12's contact test | `referee::RUSH_RULES` |
| (checked) | FIFA Futsal Laws of the Game 2026/27, in force from 22 October 2026 | `referee::FUTSAL_LAWS_EDITION` |

`RuleSet::profile` (`Auto`, `Laws` or `Rush`; `serde(default)` = `Auto`) chooses the book. `Auto` picks Rush for 5-a-side and the Laws for 11-a-side, so RuleSet JSON written before the field existed still loads and gets the profile of its format.

**Why 5v5 follows Rush.** The 5v5 mode already plays on Rush's pitch: 63.7 × 46.6 m with full-size 7.32 × 2.44 m goals, offside in the attacking third, all free kicks indirect. Futsal is a different game, on a 38-42 × 20-25 m pitch with 3 × 2 m goals, no offside, kick-ins and four-second restarts (`small_sided_and_futsal_rules.md` sections 1, 4). Playing futsal would mean a new pitch, new goals and new restarts, and the AI was tuned on the Rush pitch. So the mode completes the Rush rules rather than mixing them with 11-a-side cards and halves. Futsal's contact test is word for word Law 12's (careless / reckless / excessive force; a fair charge within playing distance without arms), so the same referee judges both formats.

## What is modelled

| Law | Modelled | Where |
|---|---|---|
| Law 12.1 first list (charges, tackles or challenges, pushes) | Graded careless / reckless / excessive force from contact geometry; careless = DFK, reckless = DFK + caution, excessive force = DFK + sending-off | `scan_contacts`, `judge_contact`, `judge_tackle` |
| Fair charge (shielding; "if the ball is within playing distance, the player may be fairly charged") | A side-to-side duel for the ball plays on unless the hit is very hard; a shielding carrier can be charged | contact lines below |
| Holding ("only when ... contact ... impedes the opponent's movement") | The push-and-pull action on the carrier, judged by material impact (strength, aggression, victim balance, from behind or from the side). PGMOL "sustained and impactful" threshold | `judge_holding` |
| Pushes | A one-sided push off the ball for 1.5 s that drives a running player off his line (lateral deflection ≥ 1.2 m/s, or braking to 55% of his speed). Mutual jostling plays on | `scan_contacts` |
| Impeding with contact (DFK since 2016/17) | Off the ball: stepping across a running opponent's line within 5 m of the ball (or across the pass receiver), or charging into the back of a player involved in play | `path_cut`, `scan_contacts` |
| Impeding without contact (IFK) | A near miss (≤ 1.05 m) where one player steps across a running opponent's line and makes him brake or swerve for 6 ticks. Standing in his way is not impeding ("being in the way ... is not moving into the way") | `scan_contacts` |
| Keeper in control with his hands cannot be challenged | Any opponent moving into a keeper holding the ball (≥ 5 m/s, once he has held it ⅓ s) is a DFK; the manner sets the card. Tackles never take the ball from his hands | `scan_contacts`, `resolve_tackles` |
| Keeper 8 seconds → corner (2025/26 on) | Count from hand control (dive or not), corner on the keeper's side; a keeper already winding up his kick is not penalised; caution on the third offence (PGMOL: corner, corner + warning, corner + caution) | `check_keeper_handling_time` |
| Penalty kick / DFK / IFK by place and offence | Any contact offence in the defender's own area is a penalty; IFK for impeding without contact; Rush free kicks are all indirect | `award_foul` |
| SPA / DOGSO | IFAB's four considerations: distance to goal, general direction of play, likelihood of keeping or gaining control, location and number of defenders (2026/27 adds attackers; supporting attackers are not counted yet). A DOGSO needs no outfield defender goal-side in the cone to goal and the victim within two box-depths of goal; an SPA needs the attack in the opponents' half with at most one covering defender (none in 5v5). The card is the more serious of the physical tier and the tactical tier (SPA = caution, DOGSO = sending-off) | `tactical_impact` |
| Penalty-area discount (2016/17, 2017/18) | In the own area, an attempt to play the ball drops DOGSO to a caution and SPA to no card; holding, pushing and impeding are not discounted | `award_foul` |
| Keepers are players | Booked and sent off like anyone (IFAB FAQ: keeper 20 m out recklessly fouls a 1-v-1 attacker → red). A reserve keeper on the bench comes on for an outfielder if a substitution is left (the team plays one short); otherwise the outfielder with the best goalkeeping goes in goal | `replace_dismissed_keeper` |
| Second yellow | Sending-off (Laws), blue card (Rush) | `issue_card` |
| Advantage (Law 5) | Everywhere, the penalty area included. The window is 2.5 s (1.5 s in the area, where the advantage is the shot). It is called back if the offending team wins the ball, if no shot comes in the area, or if the ball goes out of play first; it ends once the attack has gained 7.5 m or got a shot away. Never for a sending-off offence or a second caution without a clear chance to score; a sending-off offender who then plays the ball → IFK | `advantage_possible`, `step_pending_advantage` |
| Card for an offence played as advantage | Held until the ball is next out of play; SPA earns no card, DOGSO only a caution, and no card if the advantage ends in a goal (2026/27) | `flush_held_cards` |

**Rush profile**: one continuous period of `2 × half_duration_ticks` with no half-time. All free kicks are indirect, and a foul in the box is a penalty. The fouled player takes his free kick or penalty, and the player nearest the ball takes corners. A red-card offence, a DOGSO or two yellows give a **blue card**: one minute in the sin bin on the running clock, 15 s off for every goal his team concedes, and two yellows reset on his return. Keepers are exempt from yellow and blue cards. Offside stays as before (attacking third), as do throw-ins and corners.

**Keeper movement**: the own-half clamp is gone in both formats. Neither the Laws nor Rush confine the keeper, and his AI keeps him near goal.

## Contact judgement

Each open-play tick, right after `resolve_player_separation`, `referee_pass` scans every home-away pair. A pair closer than 0.83 m (the 0.81 m shell plus 2 cm) opens a contact episode, which closes once they are 0.88 m apart. A pair at 0.83-1.05 m is watched as a near miss. The approach velocities are captured before anyone moves that tick (`PreTick`). An onset is judged once, on its first tick:

- **Who moved into whom**: each body's velocity toward the other. The pair is mutual (play on) when the mover's component is under 1.2 m/s or under 0.9 m/s more than the other's.
- **Impact speed**: the mover's speed into the victim, less any speed the victim was running away at. A chase from behind is judged on the relative speed, a head-on meeting on the mover's own speed.
- **Bearing**: the challenger's direction relative to the victim's facing, weighted behind ×1.4, side ×1.0, front ×0.9. USSF calls a hard charge into the back "at minimum reckless".
- **Kind**: *contest* (the challenger can reach the ball himself), *on the man* (only the victim can), *off the ball* (neither can; only a charge into the back of a player involved in play is judged), *path cut*, *sustained push*, *keeper*, *near miss*.
- **Attribute scale** on the force index: `1000 + 4·(aggression − 50) − 3·(tackling − 50) [tackles only] − 2·(balance_victim − 50)` permille, clamped to 750-1300. Aggression is FIFA's "frequency and aggression of jostling, tackling and slide tackling". Tackling is the care Law 12's careless test asks for. A well-balanced victim is less materially impeded.

The force index is the impact speed in mm/s, times the bearing weight, times the attribute scale. It is graded against these lines (Average referee; mm/s):

| Kind | careless | reckless | excessive force |
|---|---:|---:|---:|
| contest (challenge for the ball) | 10 000 | 12 700 | 15 700 |
| on the man with the ball | 9 000 | 11 700 | 14 700 |
| off the ball, into the back | 9 000 | 11 800 | 14 700 |
| path cut (runner's speed) | 6 500 | 11 800 | 14 700 |
| sustained push | always careless | | |

In speed terms, a careless charge into the back of the carrier needs 6.4 m/s of relative speed with neutral attributes, a reckless one 8.4 m/s and excessive force 10.5 m/s. The same from the side needs 9 m/s, which in practice never happens. A side-to-side shoulder duel for the ball plays on, as in IFAB's fair-charge FAQ.

**Tackles** (`resolve_tackles` → `judge_tackle`, once per tackle). The two random rolls (18-82% and 30% − tackling/5) and the 14% push-pull roll are gone.

- *Ball first, no contact with the man*: fair.
- *Ball first, man clipped on the follow-through*: only a hard lunge is careless (7.0 m/s) or reckless (9.0 m/s). This is the "controlled action to play the ball" consideration (PGMOL 2024/25), and FIFA 10 lets slides after the ball has been played go.
- *Man first*: force = (base + share × closing speed) × bearing weight + 900 if late (ball already out of the carrier's playing distance), times the attribute scale. Base is 2 000 standing or 3 000 sliding; share is 0.5 standing or 0.7 sliding. Lines: careless 2 600, reckless 5 200, excessive 9 500. So a standing tackle through the man from the front at 2.5 m/s closing is careless. A late slide from behind that takes the man is reckless at any closing speed and excessive force from about 4.5 m/s closing.

**Judgement noise**: a force within ±6% of a line is settled by one roll of the sim's main rng (the referee's opinion, Law 5). Clear cases draw nothing, so the rng stream is consumed only near a line.

## Referee profiles (row 16)

`RuleSet::referee: RefereeProfile` (`serde(default)`) holds:

- `foul_strictness`: Lenient / Average / Strict, scaling the careless line ×1.15 / ×1.00 / ×0.88.
- `card_strictness`: Lenient / Average / Strict, scaling the reckless and excessive lines the same way.
- `advantage`: Rarely / Normal / Often, with windows of 2.0 / 2.5 / 3.0 s, considered for offences from the halfway line / a quarter of the way into the fouled team's own half / halfway into it, toward the opponents' goal.

This follows FIFA 14's 140 referees, each rated Lenient / Average / Strict for cards and for fouls (`fifa_physical_contact_and_referee.md`). The default is Average / Average / Normal. The range matches the 2025/26 Premier League spread between strict and lenient referees, 4.68 against 2.74 yellows per game (StatPair).

**Injuries and handball are not modelled.** Neither is trivial: injuries need a trauma model on the contact solver (physics lane), and handball needs arm geometry the sim does not have. Offside, the back-pass and the team-mate throw-in rule were already in the sim and are unchanged.

## Events

`MatchEvent` has an optional `call: RefereeCall` holding offence, grade, restart, tactical effect, advantage, card and victim. It is set on `Foul` and `KeeperEightSeconds` events, and absent (not serialized) everywhere else, so older event JSON and consumers are unchanged. There are three new `MatchEventType` kinds: `BlueCard`, `SinBinEnd` and `KeeperEightSeconds`. `PlayerMatchStats.blue_cards` is `serde(default)`. The host match log (`app.js`) shows banners for blue cards, the keeper's 8 seconds, penalties and advantage. `psfc-replay`'s `foul_kind()` reads the call's offence: challenge, holding_pushing, impeding.

`MatchState::referee: RefereeState` holds open contact episodes, held cards, the 8-second count, sin bins and per-tackle judged flags. It is `serde(default)` and hashed only when non-default, and `PendingAdvantage`'s new fields are hashed the same way, so old snapshots load. Diagnostics (`RefereeDiag`) are `serde(skip)`.

## Keeper release timing

No `ai.rs` change was needed. A caught ball is held for 105 ticks (1.75 s) after the keeper is on his feet, and the count does not run during a dive. When it runs out, `step_ball` distributes automatically for both CPU and human keepers. The structural maximum is a full dive and get-up (96 + 90 ticks) plus 105 ticks, 4.85 s, inside both the old six-second and the eight-second rule. Measured over 6 seeds × 5 baseline configurations at every stage of this branch, the longest hold was 3.2 s and no `KeeperEightSeconds` event fired. The test `cpu_keepers_release_well_inside_eight_seconds` asserts at most 6 s.

## Calibration band and measured rates

Bands per team per 10-minute match are the round-6 reference bands (`sim/psfc-replay/src/summary.rs`, `docs/match-analytics-r6-baseline-summary.md`):

- Fouls 0.3-2.0. FIFA 17 CPU-vs-CPU 1-6 per team per 30-minute match, scaled. Cross-checks: Premier League 10.1-11.1 per team per 90 minutes = 1.1-1.2 per 10 minutes; futsal 1.4-1.75.
- Yellows 0.05-0.37 (5v5 0.40): the foul band over 5.4-6.8 fouls per yellow.
- Reds at most 0.1.

Measured per team per 10-minute match, values home / away, 3 seeds from seed 1, on the final branch (difficulty levels and the one-body physics merged; the referee was recalibrated after each merge). "Before" is the same AI and physics with no referee: `docs/match-analytics-one-body-baseline.json`, and for the levels preset the branch head `1b5b163` run with the same command.

| config (`--preset baseline`) | fouls before → after | yellows after | penalties after | ball in play % of ticks |
|---|---|---|---|---|
| 5v5 World Class v World Class | 0 / 0 → 1.00 / 0.67 | 0 / 0 | 0 / 0.67 | 95.6 → 94.1 |
| 5v5 Professional v Professional | 0 / 0 → 1.00 / 0.33 | 0 / 0 | 0 / 0 | 93.4 → 92.3 |
| 11v11 Professional v Professional | 0 / 0 → 1.33 / 1.67 | 0 / 0.33 | 0 / 0.33 | 96.7 → 97.7 |
| 5v5 autopilot-World Class v World Class | 1.00 / 0.33 → 2.33 / 2.00 | 0.33 / 0.67 (+0.67 blue, away) | 0 / 0 | 86.6 → 89.8 |
| 11v11 autopilot-Professional v Professional | 0 / 0.33 → 1.67 / 2.00 | 0.33 / 0.33 | 0 / 0.33 | 93.6 → 95.3 |

Across all five levels in both formats (`--preset levels`, 20 CPU sides), fouls per side went from 0.02 to **1.10** (range 0.33-3.0), yellows from 0 to **0.17**, reds stayed at 0. Ball in play moved by 2.3 points or less, and goals and shots are unchanged within seed noise. 18 of the 20 sides are inside the foul band on 3 seeds. The two above it are Semi-Pro 5v5 away (2.33) and World Class 11v11 home (3.0, with 1.0 yellows). The World Class side's timed tackles reach the referee more often: CPU foul frequency comes from AI tackle choice, as in FIFA.

Over 6 seeds with `tests/referee.rs`'s `referee_measure`, the three CPU-vs-CPU baseline configurations give **0.50-1.67 fouls (mean 0.86) and 0-0.50 (mean 0.11) yellows per side**, about 8 fouls per yellow (real football 5.4-6.8), and no reds. The keeper's longest hold was 2.7 s, and there was no 8-second offence. The rates at each stage, from the same harness:

| stage | fouls per CPU side (mean) | yellows per CPU side (mean) |
|---|---|---|
| `11c87ab` AI and physics | 0.50-1.50 (1.2) | 0-0.33 (0.19) |
| + difficulty levels (timed CPU tackles) | 1.17-2.00 (1.47) | 0-0.17 (0.14) |
| + one-body physics (no jostle lock, faster CPU acceleration) | 0.33-1.67 (0.97) before the card lines moved; 0.50-1.67 (0.86) after | 0.31 before, 0.11 after |

The one-body merge removed every holding and pushing foul (there is no jostle lock left to push through). Its faster CPU acceleration made charges into the back harder, so the reckless and excessive-force lines were raised about 6% to bring fouls per yellow back from about 3 to about 8.

**Most contact stays fair.** The CPU-vs-CPU baseline matches have 114-121 contact episodes per 10 minutes (both teams, `contact.episodes_per_10min`), and the referee calls 1.3-3.0 fouls in them: **97.5-99% of contact episodes are judged fair** (shoulder duels, shielding, side-by-side contests). Of the 31 CPU-vs-CPU fouls over 6 seeds, 65% are charges or tackles, 32% impeding with contact and 3% challenges on a keeper holding the ball. 27 were careless, 4 reckless and none excessive.

## Limits

- Rush's one-on-one running penalty is played as a spot kick.
- Rush's forfeit on a third concurrent blue card is not modelled.
- The 2026/27 one-minute off-field rule for injured players does not apply (no injuries).
- No dropped ball and no handball.
- The sim cannot see shirt pulls or arms, so holding is judged only on the push-and-pull action.
- In 5v5 the auto-piloted (human-path) side still commits more fouls than the CPU side over 6 seeds (3.3 against 1.2), mostly tackles. The referee is the same function for both, so the difference comes from the human-path decisions the parity work is splitting out.
