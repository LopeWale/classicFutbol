# One player model: the same footballer in 5v5 and 11v11

Status: implemented 2026-12-01 in four category commits (A to D), then four format-free
behaviour rules and a level retune that the one body needed (section E). Amends
[ADR-0003](adr/0003-five-a-side-staging-and-match-format.md).

## The principle

There is no difference between a footballer playing 5v5 and the same footballer playing 11v11.
The body, the ball and the decision logic are identical. Only three things differ, and they
enter the simulation only through these channels:

1. **The pitch and its markings**: `MatchFormat` (`sim/psfc-sim/src/config.rs`). That covers pitch
   length and width, goal, penalty area, centre circle and players per side, plus the measurements
   derived from them (penalty mark, goal area, restart distance).
2. **The rule book**: `RulesProfile` (`sim/psfc-sim/src/referee.rs`, Laws or Rush). It decides
   the offside zone, the shot-clearance line, indirect free kicks, the sin bin, the single
   stopped-clock period, keeper cards and which stamina a sprint spends.
3. **What emerges from geometry and head count**. A shorter pitch puts more of it within
   shooting range, because the same 30 m limit covers more of a 63.7 m pitch than of a 105 m one.
   Fewer players leave the same space per player (742 m² per outfielder a side on the Rush pitch
   against 714 m² in 11v11), so the distances between teammates come out almost the same.

Before this change, the simulation branched on `players_per_side <= 6` (usually a local `is_5v5`)
at **154 decision points on 243 source lines**: 102 / 164 in `ai.rs`, 49 / 72 in `sim.rs`, plus
`avoidance.rs`, `state.rs` and `referee.rs`. Most branches hand-picked a different magic number per
format. All of them are gone except one: `RulesProfile::resolve(Auto)`, which builds the rule book
(Rush for small-sided formats) and which an explicit `Laws` or `Rush` choice overrides. A source
guard (`tests/one_model.rs::no_format_branch_in_sim_source`) fails if a player-count branch comes
back.

## How a distance enters the model

Every distance that depends on the format is written as its value on the **reference pitch**:
the FIFA-calibrated 105 x 68 m pitch with the Law 1 16.5 x 40.32 m penalty area and ten
outfielders a side (`REF_*` in `config.rs`). It is then scaled by one of these `MatchFormat`
methods. `MatchFormat::eleven_a_side()` reproduces every reference value exactly, so 11v11 keeps
its calibration.

| Method | Formula | Rush factor | Used for |
|---|---|---:|---|
| `along(v)` | `v x length / 105 m` | 0.607 | lengths along the pitch: line heights, block lengths, pivots, depths behind the ball, run pushes |
| `across(v)` | `v x width / 68 m` | 0.685 | lateral offsets: rest-defence width, receiver marks, touchline offsets of spots |
| `pitch_scaled(v)` | `v x sqrt(area / area_ref)` | 0.645 | radii tied to formation slots: leashes, the marking zone, search radii |
| `spacing(v)` | `v x sqrt((area / outfield) / (area_ref / 10))` | 1.019 | distances between players: support ring, separations, cover depth, superiority radius |
| `box_deep(v)`, `box_wide(v)` | `v x box depth / 16.5 m`, `v x box width / 40.32 m` | 0.697, 0.645 | spots inside the penalty area: delivery zones, runner spots, the keeper's 1v1 zone |
| `penalty_spot_distance_mm()` | 2/3 of the box depth (Law 1: 11 m of 16.5 m) | 7.67 m | penalty kicks |
| `goal_area_depth_mm()` | 1/3 of the box depth (Law 1: 5.5 m of 16.5 m) | 3.83 m | keeper's goal area |
| `restart_distance_mm()` | the centre-circle radius (Law 1 draws circle and arc at 9.15 m) | 6.5 m | free kicks, corners, penalty arc |

Two kinds of distance are **absolute** and never scaled:

- **Distances tied to the goal frame**, which is the same 7.32 x 2.44 m goal in every format: the
  keeper's depths from his line, his claim zone, the cut-back zones, the header-on-goal zone and
  the CPU's and keeper's shooting ranges.
- **Distances tied to the ball and the leg**: pass range, through-ball lead, lofted-switch length,
  keeper distribution reach, press radius, body clearance (yield radii, the keeper corridor) and
  the sprint threshold.

## Research

**Does EA SPORTS FC Rush use the 11v11 player and ball physics?** Yes. EA's own description of
the mode: "Rush is our take on the small side 5v5 social football experience, while harnessing the
same gameplay controls and football mechanics of 11v11" ([EA, FC 25 Rush Deep Dive, Danillo Abreu,
2024-07-29](https://www.ea.com/en/games/ea-sports-fc/fc-25/news/pitch-notes-fc-25-rush-deep-dive)).
The FC 26 changes to Rush are about a playable goalkeeper, quick chat, the camera and presentation;
EA lists no physics change ([EA, FC 26 Gameplay Deep Dive, 2025-07-22](https://www.ea.com/games/ea-sports-fc/fc-26/news/pitch-notes-fc26-gameplay-deep-dive)).
One third-party guide claims Rush boosts stamina, agility, game speed and adds power-ups
([Vocal Media](https://vocal.media/gamers/the-guide-of-rush-mode-in-ea-sports-fc-26)). It cites
nothing and contradicts EA's text, so it is not used. Every physics constant therefore takes the
FIFA-calibrated 11v11 value (category A).

**The documented mode differences are rules, not physics.** The same Deep Dive says:

- *Stamina*: "Substitutions are not a part of Rush. This means players won't have to worry about
  injuries or long-term stamina depletion, as only short-term stamina will be affected during
  matches." This becomes `RulesProfile::long_term_stamina()` (Laws: yes, Rush: no) and
  `stamina_floor_pm()`.
- *Offside*: "dotted offside lines, placed at one-third of the pitch's length on each side. Once a
  player crosses the offside line in their attacking third, regular offside rules apply." This
  becomes `RulesProfile::offside_zone_mm`.
- *Clearances*: "players can take shots at the opponent's goal from before the halfway line, as long
  as they have crossed their own defensive offside line. Attempts made from before the defensive
  offside line will result in a clearance." This becomes `RulesProfile::shot_clearance_line`.
- *Free kicks*: "Free kicks in Rush are always indirect". This is `RulesProfile::direct_free_kicks`,
  which existed before but was read through a variable named `is_5v5`.
- *Markings*: "The penalty area and halfway circle are proportionately larger than those on standard
  pitches ... Goal post dimensions remain the same as those in 11v11 football." The format's own
  fields carry this (box 11.5 x 26 m, circle 6.5 m, goal 7.32 x 2.44 m). The restart distance
  follows the circle and the penalty mark follows the box (Law 1 proportions).
- Blue cards, the single stopped-clock period and keepers exempt from cards were already
  `RulesProfile` properties.

**How FIFA positions players: relative to the pitch, not in metres.** FC 25's tactics set the
defensive line as a unitless Line Height of 1 to 100 per Defensive Approach (Deep 1-30, Balanced
31-60, High 61-90, Aggressive 91-100), and "your team's formation determines how your team defends
when you do not have the ball" ([EA, FC 25 FC IQ Deep Dive](https://www.ea.com/en/games/ea-sports-fc/fc-25/news/pitch-notes-fc-25-fc-iq-deep-dive)).
Earlier custom tactics expressed Width ("how much the team will shift to the ball side") and Depth
("how high up the pitch the team will start to pressure the opposition") on 1-10 or 1-100 sliders
([FIFAUTeam, FIFA 23 Custom Tactics](https://fifauteam.com/fifa-23-custom-tactics/);
[FIFPlay, FC 25 Tactics](https://www.fifplay.com/fc-25-tactics-and-game-plans)). Rush keeps that
logic: "When play stops, players are placed back on the pitch according to their most recent
location" (Rush Deep Dive). This is why team shape here is a fraction of the pitch (`along`,
`across`) and the formation slots are permille of the half-length and half-width
(`config::formation_shape`). Neither the slider scale nor the slot permille carries a metre value
that would need a 5v5 twin.

**Space per player.** The Rush pitch (63.7 x 46.6 m, 4 outfielders a side) gives 742 m² per
outfielder per side; 105 x 68 m with 10 gives 714 m². Distances that come from player density
(how far apart teammates stand, how far behind the presser the cover waits) therefore come out
about 2 % longer in Rush (`spacing`), while lengths that come from the pitch (line heights, block
length) come out about 40 % shorter (`along`).

## Classification of every former branch

Old values are 5v5 / 11v11. "Rush now" is the value on the 63.7 x 46.6 m Rush pitch with 4
outfielders a side; 11v11 always keeps its old value. The source column says why the new value or
formula is the right one: **EA** is the Rush Deep Dive quoted above, **Law 1** is the IFAB pitch
proportions, **goal** means the goal frame is identical, **ball/leg** means the ball and the kick
are identical, and **pitch**, **slot**, **density** and **box** name the scaling.

### A. Bodies and ball physics: identical in both formats

| Where | What | 5v5 / 11v11 | New | Source |
|---|---|---|---|---|
| `sim::step_free_ball_kinematics` | turf rolling resistance | 1.75 / 1.88 m/s² | 1.88 (`BALL_ROLL_DECEL_MM_S2`) | EA: same mechanics |
| `sim::step_free_ball_kinematics` | bounce restitution | 0.610 / 0.585 | 0.585 (`BALL_TURF_RESTITUTION_PM`) | EA |
| `sim::solve_ground_pass_speed` | pass-speed solver rolling model | 1.75 / 1.88 | the stepper's constant | EA |
| `sim::solve_ballistic_lob_launch`, `ai::predict_ball_3d_at_ticks`, `ai::sample_ball_3d_waypoints`, `sim::gk_deflection_is_safe`, keeper branch ctx | format flag passed to the stepper | flag | removed | EA |
| `sim::step_all_players` | sprint top-speed bonus | x1.205 / x1.220 | x1.220 (`avoidance::MAX_SPRINT_BONUS_PM`) | EA |
| `avoidance::loco_base_mm_s2` (and brake cap, `locomotion_step`, `motion_step`) | acceleration | 17.8+0.105·acc / 14.4+0.095·acc m/s² | 14.4+0.095·acc | EA |
| `sim::step_all_players` | scripted turn rate, pivot / full sprint | 5400 / 3900 BAM, 2850 / 2100 BAM | 3900, 2100 | EA |
| `sim::execute_kick` | kicker lockout | 24 / 20 ticks | 20 | EA |
| `sim::execute_kick` | kicker cooldown | 7 / 10 ticks | 10 | EA |
| `sim::execute_kick` | finesse curl | 5.40 / 4.95 | 4.95 | EA |
| `sim::execute_kick` | power bar → distance | 3.8+22.5c / 4.5+28.5c m | 4.5+28.5c (`ai::PASS_POWER_*`) | ball/leg |
| `ai::desired_pass_charge_ticks` | CPU charge planning (inverts the curve) | per format | distance only | ball/leg |
| `sim` throw-in | throw distance per charge | 4.5+13.5c / 4.5+18.5c m | 4.5+18.5c | body |
| `sim` corner kick | strike pace | 15.2-20.0 / 17.8-23.6 m/s | 17.8-23.6 | ball/leg |
| `ai::estimate_ticks_to_point` | sprint multiplier in every time-to-point estimate | 1.205 / 1.220 | 1.220 | EA |
| `ai` cruise cap and high-speed band | sprint multiplier | 1.205 / 1.220 | 1.220 | EA |
| `ai::best_intercept_from_waypoints`, `smooth_ball_intercept`, `first_reach_ticks`, `state` intercept | format flag | flag | removed | EA |
| `ai::realistic_velocity_step` (legacy) | unused format flag | flag | removed | – |
| `sim::step_all_players`, sprint drain | short-term drain and fast recovery (5v5) vs long-term drain (11v11) | by format | by `RulesProfile::long_term_stamina()` | **rule**: EA, Rush has only short-term stamina |
| `sim::step_all_players` and body collisions | stamina floor | 580 / 150 ‰ | `RulesProfile::stamina_floor_pm()` (Rush 580, Laws 150) | **rule**: EA |

### B. Pitch geometry and markings: from `MatchFormat`

| Where | What | 5v5 / 11v11 | New (Rush now) | Source |
|---|---|---|---|---|
| `sim::setup_set_piece_raw` | penalty arc radius | 5.0 / 9.25 m | restart distance + 0.1 (6.6) | Law 1, EA circle |
| `sim::setup_set_piece_raw` | free-kick distance | 4.5 / 9.15 m | restart distance (6.5) | Law 1 |
| `sim::setup_set_piece_raw` | corner taker's aim depth | 5.8 / 9.8 m | `box_deep(9.8)` (6.83) | box |
| `sim::compute_set_piece_targets` | throw-in down-the-line mark | 6.8 / 9.4 m | `along(9.4)` (5.70) | pitch |
| `sim::compute_set_piece_targets` | throw-in infield pocket | 9.8 / 13.5 m | `across(13.5)` (9.25) | pitch |
| `sim::compute_set_piece_targets` | corner delivery plan | 3 spots / 9 spots | one 9-spot priority list, filled by however many players a side has; depths `box_deep`, lateral around the goal mouth, short-corner offset `across`, cover `along`/`across` | box, goal |
| `sim::compute_set_piece_targets` | defending keeper at a corner | 1.30 / 1.65 m | 1.65 (`ai::GK_CORNER_STANCE_DEPTH_MM`) | goal |
| `sim::compute_set_piece_targets` | opponents' distance at a corner | 4.6 / 9.25 m | restart distance + 0.1 (6.6) | Law 1 (Law 17) |
| `sim::compute_free_kick_wall` | wall range | 24 / 35 m | 35 | goal, ball/leg |
| `sim::compute_free_kick_wall` | wall distance | 4.5 / 9.15 m | restart distance (6.5) | Law 1 |
| `sim::compute_free_kick_wall` | wall size | 2 / 3-4 | 3 (wide) or 4, at most half the outfield (Rush 2) | head count |
| `sim::execute_corner_kick` | delivery-zone depth | 5.8 / 7.8 m | `box_deep(7.8)` (5.44) | box |
| `sim::execute_corner_kick` | delivery-zone width | 1.15 / 1.35 goal half-widths | 1.35 | goal |
| `sim::execute_corner_kick` | eligible targets within | 13.5 / 19 m of the goal line | `box_deep(19)` (13.24) | box |
| `sim::execute_kick` | assisted cross target depth | 6.2 / 9.2 m | `box_deep(9.2)` (6.41) | box |
| `sim::execute_kick` | keeper claim zone (through-ball clamp) | 5.2 / 7.4 m | 7.4 | goal |
| `ai::gk_set_target` | set-position arc | 1.38-3.80 / 1.45-4.25 m | 1.45-4.25, still capped at goal-area depth − 0.6 m | goal, Law 1 |
| `ai::gk_set_target` | arc plateau ball distance | 22 / 28 m | 28 | goal |
| `ai::gk_set_target` (two sites) | shallowest set depth | 0.88 / 0.95 m | 0.95 | goal |
| `ai::gk_cross_hold_target` | cross-hold depth | 1.25 / 1.45 m | 1.45 | goal |
| `ai::goalkeeper_set_piece_stance` | corner stance | 1.45 / 1.65 m | 1.65 | goal |
| `ai::goalkeeper_set_piece_stance` | free-kick stance | 0.90 / 1.00 m | 1.00 | goal |
| `ai::gk_one_v_one_carrier` | 1v1 zone beyond the box | 2.5 / 3.5 m | `box_deep(3.5)` (2.44) | box |
| `ai::select_goalkeeper_scenario` | possession step-out depth | 3.8 / 4.6 m | 4.6 | goal |
| `ai::generate_cpu_input` | CPU corner aim depth | 5.8 / 9.8 m | `box_deep(9.8)` (6.83) | box |
| `ai::GkGeo` | goal-area depth | box / 3 inline | `MatchFormat::goal_area_depth_mm()` | Law 1 |

### C. Rules: from `RulesProfile`

| Where | What | 5v5 / 11v11 | New | Source |
|---|---|---|---|---|
| `sim::is_player_offside_at_pass` | offside zone | half_len/3 / 0 | `offside_zone_mm()` | EA |
| `ai::better_placed_mate`, `generate_cpu_input`, `compute_onside_limit_x` (3 sites) | offside zone | half_len/3 / 0 | `offside_zone_mm()` | EA |
| `ai::defend_block` | offside-line tie | len/3 / len/2 | `len/2 − offside_zone` | EA |
| `sim::execute_kick` | shot becomes a clearance below | −half_len/3 / −0.56·half_len | `shot_clearance_line()` | EA |
| `sim` restart timeout | free kick passed, not shot | variable `is_5v5` (rule) | `direct_free_kicks()` | EA |
| `ai::generate_cpu_input` | CPU free-kick taker must pass | `is_5v5` | `direct_free_kicks()` | EA |
| `sim::tactical_offence` | stopping a promising attack: goal-side defenders allowed | 0 / 1 | a tenth of the outfield (0 of 4, 1 of 10) | head count |
| `referee::RulesProfile::resolve` | `Auto` rule book | Rush if ≤ 6 a side | **kept**: rule-book construction | ADR-0003 |
| `psfc-replay` analytics | offside mirror | half_len/3 / 0 | `offside_zone_mm()` | EA |

### D. AI reasoning

Absolute football distances (the goal, the ball and the leg are the same):

| Where | What | 5v5 / 11v11 | New |
|---|---|---|---|
| `ai::generate_cpu_input` | CPU max shot distance | 22 / 30 m | 30 (`CPU_MAX_SHOT_DIST_MM`) |
| `ai::select_goalkeeper_scenario` | keeper's shooting-threat range | 20 / 25 m | 25 (`GK_SHOOTING_RANGE_MM`) |
| `ai::gk_shot_save` | keeper's shot-reaction distance | 26.5 / 31 m | 31 (`GK_SHOT_REACT_DIST_MM`) |
| `ai::choose_safe_gk_distribution` | short distribution reach | 26 / 32 m | 32 |
| `ai::generate_cpu_input` | chip when the keeper is off his line by | 4.4 / 5.8 m | 5.8 |
| `ai::generate_cpu_input` | byline cut-back zone | 11.5 / 15.5 m | 15.5 |
| `ai::generate_cpu_input` | cut-back receiver within | 14 / 18.5 m | 18.5 |
| `ai::generate_cpu_input` | longest ground pass | 31 / 36 m | 36 |
| `ai::generate_cpu_input` | through-ball lead step | 3.6 / 5.2 m | 5.2 |
| `sim::execute_kick` | through-ball lead | 2.4+7.8c / 2.8+9.8c m | 2.8+9.8c |
| `ai::generate_cpu_input` | lofted switch at least | 21 / 26 m | 26 |
| `ai::update_team_plan` | press radius (normal / counter-press) | 11.5, 14 / 16, 20 m | 16, 20 |
| `ai::outfield_shape_intent` | opponent cut-back threat zone | 13.5 / 18 m | 18 |
| `sim` header on goal | header aimed at goal within | 12.5 / 15.5 m | 15.5 |
| `ai::outfield_shape_intent` | sprint to a target farther than | 3.9 / 5.2 m | 5.2 |
| `ai::yield_radius` | teammate yield radius / displacement | 2.5, 1.5 / 3.0, 2.0 m | 3.0, 2.0 |
| `ai::keeper_corridor_yield` | keeper corridor half-width | 1.5 / 1.8 m | 1.8 |
| `ai::run_end_point` | run end-points stay off the touchline by | 3 / 6 m | 6 (the ball's roll) |
| `ai` support | min distance to where a teammate stands | 5 / 5 m | 5 |

Team shape from the pitch (`along`, `across`, `pitch_scaled`) and the penalty area (`box_deep`):

| Where | What | 5v5 / 11v11 | New (Rush now) |
|---|---|---|---|
| `ai::defend_block` | block length | 17 / 30 m | `along(30)` (18.2) |
| `ai::defend_block` | line pivot | 10 / 16 m | `along(16)` (9.7) |
| `ai::defend_block` | min gap line → ball | 8 / 14 m | `along(14)` (8.5) |
| `ai::defend_block` | lowest line | 4.5 / 7 m | `along(7)` (4.2) |
| `ai::defend_block` | front ahead of the ball | 2.5 / 4 m | `along(4)` (2.4) |
| `ai::defend_block` | shortest block | 9 / 26 m | `along(26)` (15.8) |
| `ai::defend_block` | width / ball-side shift | 700, 320 / 720, 380 ‰ | 720, 380 |
| `ai::defend_block` | drop off an unpressured carrier | 2 / 3.5 m | `along(3.5)` (2.1) |
| `ai::defend_block` | highest line Press / Possession / Counter | 24, 21, 17 / 48, 42, 34 m | `along(48, 42, 34)` (29.1, 25.5, 20.6) |
| `ai::defend_block` | style block length ± | 1 / 2 m | `along(2)` (1.2) |
| `ai::defend_block` | retreat drop | 2.5 / 4.5 m | `along(4.5)` (2.7) |
| `ai::attack_block` | rest-defence pivot / gap behind the ball / lowest line | 21, 8, 9 / 30, 18, 16 m | `along(30, 18, 16)` (18.2, 10.9, 9.7) |
| `ai::attack_block` | highest rest-defence line | len/2 − 3 / len/2 + 8 m | `len/2 − offside_zone + along(8)`: 8 m past the line where the opponents' offside zone starts (Rush 26.1 m from goal, was 28.9) |
| `ai::attack_block` | block length range | 14-32 / 34-56 m | `along(34)-along(56)` (20.6-34.0) |
| `ai::attack_block` | ball-side shift | 180 / 240 ‰ | 240 |
| `ai::attack_block` | style line ± | 1, 1.5 / 2, 3 m | `along(2)`, `along(3)` |
| `ai::attack_block` | counter-press line behind the ball / length | 9, 13 / 17, 24 m | `along(17)`, `along(24)` (10.3, 14.6) |
| `ai::attack_block` | rest defence goal-side of the deepest forward / final-third cap | 4, 18 / 7, 45 m | `along(7)`, `along(45)` (4.2, 27.3) |
| `ai::slot_pos` | rest-offence outlet (a low-work-rate striker stays up) | none / ball + 6 m, ≤ halfway | both: ball + `along(6)`, never past halfway; only with rest-defence superiority (section E) |
| `ai::slot_pos` and counter-press hold | forward holding line by work rate | 2, 3.5, 5 / 8, 10, 12 m | `along(8, 10, 12)` (4.9, 6.1, 7.3) |
| `ai::slot_pos` | centre-back rest-defence half-width cap | none / 14 m | `across(14)` (9.6) |
| `ai::update_team_plan` | counter-press escape distance | 9 / 14 m | `along(14)` (8.5) |
| `ai::update_team_plan` | marking zone around the slot | 7 / 9 m | `pitch_scaled(9)` (5.8) |
| `ai` support | formation leash | 10 / 18 m | `pitch_scaled(18)` (11.6) |
| `ai` support | Voronoi search radius | 15 / 25 m | `pitch_scaled(25)` (16.1) |
| `ai::run_end_point` | end-point search radius | 14 / 25 m | `pitch_scaled(25)` (16.1) |
| `ai::run_end_point` | grid depths / laterals | x0.6 / x1 | `along` (x0.607), `across` (x0.685) |
| `ai::assign_runs` | box-runner spots | 4.0, 4.5, 6.0 (lat 1.5, −2.5, 0) / 5.5, 6.0, 8.5 (lat 2, −3.5, 0) m | depth `box_deep` (3.8, 4.2, 5.9), lateral around the goal mouth (2, −3.5, 0) |
| `ai::assign_runs` | support runner behind the onside line | 4 / 6 m | `along(6)` (3.6) |
| near support | midfielder leash | 13 / 25 m | `pitch_scaled(25)` (16.1) |
| `ai::generate_cpu_input` | cross target | 6.2 / 9.6 m | `box_deep(9.6)` (6.7) |
| `ai::generate_cpu_input` | box runner present within | 13.5 / 20 m | `box_deep(20)` (13.9) |
| `ai::outfield_shape_intent` | cut-back marking hub | 5.8 / 7.8 m | `box_deep(7.8)` (5.4) |
| `ai::outfield_shape_intent` | run push ahead of the slot (boost / striker / counter / other) | 7.8, 5.6, 5.0, 3.8 / 11.5, 7.8, 8.0, 5.6 m | `along(...)` (7.0, 4.7, 4.9, 3.4) |
| `ai::generate_cpu_input` | deep-clearance line | −half_len/3 / −0.55·half_len | −0.55·half_len |
| `ai::cpu_engage_move` / teammate contain | contain zone | x0.667 (`RUSH_CONTAIN_ZONE_PM`) / x1 of the level's fraction | the level's fraction of the half-length (World Class: own third, Legendary: own half), which scales by itself |

Distances between players from the space per outfielder (`spacing`):

| Where | What | 5v5 / 11v11 | New (Rush now) |
|---|---|---|---|
| support | ring radius around the carrier | 9 / 14 m | `spacing(14)` (14.3) |
| support | reserved-destination exclusion | 7.5 / 10 m | `spacing(10)` (10.2) |
| near support | candidate radii | 8, 10, 12.5 / 9, 13, 17 m | `spacing` (9.2, 13.2, 17.3) |
| near support | recruit within / point separation | 15, 7 / 24, 5 m | `spacing(24)`, `spacing(5)` (24.5, 5.1) |
| designated support triangle | check-in beyond / to | 13.8, 9.5 / 14.5, 11.8 m | `spacing` (14.8, 12.0) |
| `ai::support_spacing` | GRF field scale / cap | 6.5, 2 / 10.5, 3 m | `spacing` (10.7, 3.1) |
| `ai::reserve_destination` | one runner per destination | 5 / 6 m | `spacing(6)` (6.1) |
| `ai::cover_point`, cover | cover depth behind the presser | 4.5 / 6.5 m | `spacing(6.5)` (6.6) |
| `ai::update_team_plan` | counter-press superiority radius | 7 / 10 m | `spacing(10)` (10.2) |

Head count as a quantity, and roles:

| Where | What | 5v5 / 11v11 | New |
|---|---|---|---|
| `ai::update_team_plan` | outfielders behind the ball to counter-press | 2 / 4 | `ceil(0.4 x outfield)` (2, 4) |
| `ai::attack_roles` | rest-defence role | most defensive slot / none | the fixo (a back line of one, named by `formation_shape`); other back lines hold rest defence through the block |
| `ai::outfield_shape_intent` | fixo holds a pivot behind the ball | 5v5 only, 8.8 m behind, within 7.5 m of goal and 6.5 m of halfway | role-gated, `along(14.5)`, `along(12.4)`, `along(10.7)` (8.8, 7.5, 6.5) |
| `ai::outfield_shape_intent` | 5v5-only central-box run | 5v5 only | removed: no 11v11 counterpart; the box-run arbiter serves crosses in both formats |
| `ai::fmt_pick`, `(11v11, 5v5)` constant pairs | helper | – | removed |

Every scaling reproduces its reference value on the 11v11 pitch. After categories A to D, 11v11
played bit-identically to the reference: the 11v11 configs of every preset ended on the same final
state hashes as before. Section E then changed 11v11 on purpose, because one model means the same
rules in both formats.

### E. Format-free behaviour the one body needed, and the level retune

On the one body, two 5v5 behaviour tests failed (`defending.rs`, three engagers;
`team_shape.rs`, the 5v5 median |dv|/dt). Neither expectation encoded a format split, so the fix
went into the model, in both formats, with no bound changed:

- **Recovery line** (`ai::outfield_shape_intent`). A cover, second or third man who is still
  behind the carrier, within 4.5 m, and whose straight run to his goal-side point would cross the
  2.5 m engager radius first runs to the carrier's flank on his own side. The engager cap (one
  presser plus at most one Teammate Contain man) now holds on the way to the cover point, not
  only at it. Before, the one body's lower acceleration let the AI cover catch the carrier from
  behind and run through the radius.
- **No man up when outnumbered** (`ai::update_team_plan`). When the ball is lost, the
  low-work-rate striker stays up as the outlet only if the rest of the outfield outnumbers the
  opponents' outfielders in our half at that moment. Bundesliga teams keep 3.70 defenders against
  2.01 attackers at a ball loss ([Forcher et al. 2023](https://www.jssm.org/volume22/iss4/cap/jssm-22-707.pdf);
  peer-reviewed). The decision is taken at the turnover and held until the ball is won back. With
  ten outfielders a side the striker almost always stays up; with four, only against two or fewer.
- **Outlet deadband**. The outlet re-targets only when his point has moved by half his outlet
  distance (`along(3 m)`). He waits instead of shadowing every touch.
- **Jogging repositioning** (`ai::outfield_shape_intent`). Routine movement (not pressing,
  chasing, covering or on a run) commands the speed from which a comfortable ~5 m/s² stop ends at
  the target, v = 0.75 √(10 d). Before, it used the urgent ~9 m/s² profile, v = 0.75 √(18 d).
  On the gentler one body, the AI's routine re-targets had kept half of all 5v5 player-ticks
  acceleration-limited.

The recovery line removed most three-man swarms. That was the point, but World Class and
Legendary had partly relied on them, and the ladder thinned. The edge was restored through
`LevelProfile` on the axes a level is meant to differ on (reaction, positioning, execution error,
decision quality), never by more pressers:

| Level | Knob | Before | After |
|---|---|---:|---:|
| Legendary | positioning error `shape_err_pm` | 280 | 140 |
| Legendary | shot / pass / pass pace error, sky chance | 580 / 600 / 70 / 200 | 480 / 500 / 60 / 170 |
| World Class | interception read `intercept_contest_ticks` | 22 | 24 |
| World Class | lane-block leash | 3.5 m | 3.65 m |
| Semi-Pro | shot / pass error | 1300 / 1700 | 1400 / 1900 |
| Amateur | positioning error `shape_err_pm` | 1540 | 1700 |

Professional is the human side's reference and is unchanged. So are the World Class values the
old Hard level fixed, which a unit test pins, positioning error among them. Lower World Class
execution error was tried first: pass and shot error 700 left World Class behind Professional on
seeds 4-6, and lower pace error and sky chance took the edge away from Legendary. Every profile
stays monotone on every axis (`docs/cpu-difficulty-levels.md` has the full table).

### What still depends on the format, and why that is legitimate

- **Geometry**: every scaled distance above reads `MatchFormat` (the pitch, its markings, the head
  count as a number). That is 87 call sites in `ai.rs` and `sim.rs`: `along` 36, `box_deep` 17,
  `spacing` 13, `across` 6, `pitch_scaled` 6, restart distance 5, outfield count 3, goal area 1. The formation vocabulary (`config::formation_shape`: a 4-outfield formation
  has single-player lines, so it names fixo, ala and pivo) and the sample squads' formation
  strings are construction data, not behaviour branches.
- **Rules**: `RulesProfile` decides offside zone, clearance line, indirect free kicks, stamina,
  sin bin, single period and keeper cards. These gates are 14 call sites in `ai.rs` and `sim.rs`: offside zone 5 (plus 2
  through the team-shape context), clearance line 1, direct free kicks 5, stamina 3. `RulesProfile::resolve(Auto)` is the single place the
  head count picks the rule book, and an explicit choice overrides it.

## Before and after

Measured with `psfc-replay analyze --seeds 3 --seed-base 1 --minutes 10 --jobs 4` for each preset,
compared with `--compare` against `match-analytics-ladder-top-{levels,ladder}.json` and
`match-analytics-autopilot-error-{parity,baseline}.json`. The base commit (f2da888, the current
main) reproduces those files exactly (identical final hashes), so "base" is the current main.
"A-D" is commit 71bf341: categories A to D only, before section E. "Now" is the final model. Files:
`match-analytics-one-model-{levels,ladder,parity,baseline}.{json,md}` and
`match-analytics-one-model-ladder-seeds4-6.{json,md}` (ladder, seeds 4-6).

11v11 is no longer bit-identical to the base. Section E applies to both formats.

### Ladder (higher level's point of view, both orientations pooled)

W-D-L and mean goal difference over 6 matches per cell.

| format | pairing | seeds 1-3 base | A-D | now | seeds 4-6 base | A-D | now |
|---|---|---|---|---|---|---|---|
| 11v11 | semi_pro vs amateur | 4-1-1, +1.00 | 4-1-1, +1.00 | 4-1-1, +1.00 | 4-2-0, +0.83 | 4-2-0, +0.83 | 3-1-2, +0.33 |
| 11v11 | professional vs semi_pro | 3-2-1, +0.50 | 3-2-1, +0.50 | 3-1-2, +0.17 | 2-1-3, +0.17 | 2-1-3, +0.17 | 2-2-2, +0.17 |
| 11v11 | world_class vs professional | 4-2-0, +1.17 | 4-2-0, +1.17 | 3-1-2, +0.33 | 4-0-2, +0.83 | 4-0-2, +0.83 | 5-0-1, +0.83 |
| 11v11 | legendary vs world_class | 4-1-1, +0.67 | 4-1-1, +0.67 | 3-2-1, +0.50 | 2-3-1, +0.17 | 2-3-1, +0.17 | 3-2-1, +0.17 |
| 11v11 | legendary vs amateur | 5-0-1, +1.50 | 5-0-1, +1.50 | 6-0-0, +2.67 | 3-3-0, +1.17 | 3-3-0, +1.17 | 5-1-0, +2.00 |
| 5v5 | semi_pro vs amateur | 4-2-0, +3.67 | 5-0-1, +3.33 | 5-0-1, +2.00 | 6-0-0, +2.50 | 3-2-1, +1.50 | 5-0-1, +3.67 |
| 5v5 | professional vs semi_pro | 3-1-2, +0.17 | 3-1-2, +0.67 | 3-3-0, +1.00 | 4-2-0, +3.50 | 4-1-1, +1.50 | 4-0-2, +1.17 |
| 5v5 | world_class vs professional | 4-1-1, +1.83 | 3-1-2, +1.33 | 5-0-1, +3.00 | 3-0-3, **−0.17** | 3-3-0, +1.50 | 6-0-0, +4.83 |
| 5v5 | legendary vs world_class | 5-1-0, +1.33 | 4-0-2, **−0.17** | 3-0-3, +1.83 | 5-0-1, +1.17 | 5-0-1, +1.83 | 5-0-1, +2.00 |
| 5v5 | legendary vs amateur | 6-0-0, +8.00 | 6-0-0, +6.83 | 6-0-0, +9.67 | 6-0-0, +9.50 | 6-0-0, +9.50 | 6-0-0, +10.50 |

Now, every pairing is ahead on goal difference in both formats and both seed sets. At the base
and at A-D, one 5v5 pairing was behind in one seed set.

The level retune was measured on seeds 1-6. Six matches per cell is a noisy sample, so the same
check was run on held-out seeds 7-9 and 10-12 for the base and the final model:

| format | pairing | base 7-9 / 10-12 | now 7-9 / 10-12 | base seeds 1-12 | now seeds 1-12 |
|---|---|---|---|---|---|
| 11v11 | semi_pro vs amateur | +0.33 / +0.83 | +0.83 / +0.50 | 14-8-2, +0.75 | 14-4-6, +0.67 |
| 11v11 | professional vs semi_pro | **−0.17** / +1.50 | **0.00** / +0.33 | 11-7-6, +0.50 | 11-6-7, +0.17 |
| 11v11 | world_class vs professional | +0.83 / +0.50 | +0.50 / +0.17 | 15-7-2, +0.83 | 13-5-6, +0.46 |
| 11v11 | legendary vs world_class | +0.33 / **0.00** | **−0.17** / +0.50 | 10-10-4, +0.29 | 9-11-4, +0.25 |
| 11v11 | legendary vs amateur | +2.00 / +1.83 | +1.33 / +2.83 | 19-4-1, +1.62 | 21-3-0, +2.21 |
| 5v5 | semi_pro vs amateur | +3.83 / +3.67 | +1.17 / +3.00 | 21-3-0, +3.42 | 20-2-2, +2.46 |
| 5v5 | professional vs semi_pro | +1.67 / +1.67 | +0.33 / +1.67 | 15-5-4, +1.75 | 14-6-4, +1.04 |
| 5v5 | world_class vs professional | +0.67 / +2.83 | +4.50 / +1.50 | 15-3-6, +1.29 | 21-0-3, +3.46 |
| 5v5 | legendary vs world_class | **−0.67** / +1.83 | +1.17 / **−0.50** | 14-4-6, +0.92 | 15-1-8, +1.12 |
| 5v5 | legendary vs amateur | +7.17 / +9.17 | +7.67 / +7.50 | 24-0-0, +8.46 | 24-0-0, +8.83 |

On the held-out seeds, three cells are not ahead, for the base and for the final model alike. Over
all 24 matches of seeds 1-12, every pairing is ahead in both formats, for both. The 11v11 steps
from Semi-Pro to World Class are thinner than at the base (Professional vs Semi-Pro +0.50 → +0.17,
World Class vs Professional +0.83 → +0.46). The 5v5 World Class vs Professional step is wider.

### Parity at Professional (auto-piloted human path / CPU)

Ratios, base → A-D → now:

| format | level | shots | goals | xG | tackles won | contact initiated | carrier contact |
|---|---|---|---|---|---|---|---|
| 11v11 | professional | 1.19 → 1.19 → 0.87 | 0.80 → 0.80 → 0.75 | 1.10 → 1.10 → 0.87 | 1.16 → 1.16 → 0.97 | 0.97 → 0.97 → 0.95 | 1.01 → 1.01 → 0.99 |
| 11v11 | world_class | 0.81 → 0.81 → 1.52 | 0.60 → 0.60 → 2.00 | 0.68 → 0.68 → 1.60 | 1.06 → 1.06 → 0.79 | 0.88 → 0.88 → 1.06 | 1.32 → 1.32 → 1.15 |
| 5v5 | professional | 1.11 → 0.86 → 1.09 | 0.88 → 1.80 → 1.00 | 1.11 → 0.75 → 1.05 | 0.88 → 0.94 → 0.87 | 1.05 → 1.00 → 0.87 | 1.12 → 1.00 → 0.86 |
| 5v5 | world_class | 0.88 → 0.85 → 0.77 | 0.85 → 0.79 → 0.73 | 0.81 → 0.82 → 0.72 | 0.99 → 0.83 → 0.80 | 0.98 → 1.05 → 0.91 | 1.09 → 0.93 → 0.90 |

At Professional, every ratio is within ±25 % in both formats. 11v11 goals sit at the edge (0.75:
1.5 against 2.0 goals a match), and 5v5 Professional goal parity is back from 1.80 to 1.00. The
World Class rows are outside ±25 % in places, as they were at the base. In 11v11 the World Class
CPU now shoots less (3.5 shots and 0.53 xG a match against the auto-pilot's 5.3 and 0.85), so the
ratio flipped from 0.81 to 1.52 on small counts.

### Reference bands (levels preset, per team per 10-minute match, home / away)

FIFA's bands: shots 4-7 (11v11) and 8-12 (5v5), on target 45-55 % and 40-50 %, fouls 0.3-2,
pass completion 78-91 % and 79-90 %. Base → now:

| config | shots | on target % | fouls | pass completion % |
|---|---|---|---|---|
| 11v11 amateur | 7.33 / 8.33 → 8.33 / 7.00 | 47.8 / 40.2 → 44.1 / 28.8 | 1.33 / 0.67 → 0 / 0.67 | 80.4 / 77.0 → 80.6 / 78.8 |
| 11v11 semi_pro | 6.33 / 6.67 → 8.67 / 5.67 | 43.9 / 36.2 → 23.5 / 52.4 | 2.00 / 0.33 → 1.33 / 1.33 | 77.8 / 76.2 → 76.4 / 74.5 |
| 11v11 professional | 8.67 / 7.00 → 10.67 / 6.67 | 44.4 / 45.6 → 35.0 / 42.1 | 1.67 / 0.33 → 1.00 / 2.00 | 74.8 / 73.6 → 77.5 / 72.8 |
| 11v11 world_class | 5.67 / 6.67 → 5.33 / 2.67 | 24.1 / 65.8 → 42.1 / 50.0 | 1.00 / 1.33 → 1.33 / 2.67 | 74.9 / 76.4 → 76.8 / 77.2 |
| 11v11 legendary | 4.33 / 6.33 → 3.33 / 6.00 | 56.0 / 61.9 → 62.5 / 67.2 | 1.33 / 2.33 → 1.33 / 2.33 | 75.9 / 78.9 → 79.5 / 77.5 |
| 5v5 amateur | 14.67 / 22.67 → 24.00 / 21.67 | 27.4 / 44.8 → 30.2 / 39.8 | 0 / 0.67 → 1.00 / 0.33 | 84.0 / 84.2 → 84.6 / 87.2 |
| 5v5 semi_pro | 22.00 / 15.67 → 20.67 / 22.00 | 51.3 / 44.6 → 36.4 / 36.3 | 0.33 / 0 → 1.00 / 0.67 | 86.1 / 82.8 → 85.4 / 86.8 |
| 5v5 professional | 19.33 / 17.33 → 14.67 / 20.00 | 55.9 / 46.7 → 57.3 / 45.1 | 1.33 / 0.67 → 0.67 / 0 | 85.4 / 83.7 → 85.5 / 86.7 |
| 5v5 world_class | 10.33 / 16.00 → 9.67 / 10.33 | 55.3 / 66.4 → 66.2 / 55.0 | 1.33 / 2.00 → 1.33 / 0.67 | 88.3 / 88.2 → 85.4 / 88.0 |
| 5v5 legendary | 8.67 / 10.00 → 6.00 / 8.67 | 78.0 / 75.1 → 71.0 / 57.1 | 2.67 / 2.67 → 1.33 / 2.00 | 86.1 / 87.1 → 84.3 / 86.6 |

11v11 was not inside FIFA's bands at the base and is not now: 20 of the 40 11v11 values were
outside at the base and 23 are outside now. The persistent misses are the same: pass completion
below 78 % from Semi-Pro to World Class, and an on-target share that swings with 3 seeds. New
misses: World Class (away 2.67) and Legendary (home 3.33) shoot below 4 a match. With the
three-man swarm gone, the top levels win fewer balls high up. Professional's home side shoots
10.67 a match (was 8.67), above 7.

### Movement

| config | side flips / player-min | overlap depth mean / max (m) |
|---|---|---|
| 5v5 amateur | 25.71 → 23.96 | 0.00 / 0.00 → 0.00 / 0.00 |
| 5v5 semi_pro | 32.74 → 27.86 | 0.00 / 0.00 → 0.00 / 0.00 |
| 5v5 professional | 33.51 → 30.33 | 0.00 / 0.00 → 0.00 / 0.00 |
| 5v5 world_class | 35.92 → 34.25 | 0.07 / 0.07 → 0.05 / 0.15 |
| 5v5 legendary | 38.85 → 37.52 | 0.15 / 0.15 → 0.06 / 0.08 |
| 5v5 autopilot world_class (baseline) | 36.54 → 34.97 | 0.03 / 0.08 → 0.15 / 0.15 |
| 11v11 amateur | 13.88 → 13.10 | 0.00 / 0.00 → 0.05 / 0.07 |
| 11v11 semi_pro | 16.55 → 14.37 | 0.03 / 0.07 → 0.00 / 0.00 |
| 11v11 professional | 17.65 → 15.35 | 0.00 / 0.00 → 0.05 / 0.07 |
| 11v11 world_class | 18.06 → 16.95 | 0.01 / 0.01 → 0.00 / 0.00 |
| 11v11 legendary | 19.18 → 17.70 | 0.03 / 0.07 → 0.03 / 0.07 |
| 11v11 autopilot professional (baseline) | 17.84 → 16.34 | 0.00 / 0.00 → 0.09 / 0.15 |

Side flips fell in every config, in both formats. Overlap depth is a per-match maximum over a
handful of contact frames. It stays at or under the base's largest value, 0.15 m. The maximum
rose in five configs: from 0 to 0.07 m in 11v11 Amateur and Professional, from 0 to 0.15 m in the
11v11 auto-pilot, and from 0.07-0.08 to 0.15 m in 5v5 World Class and its auto-pilot. It fell in
three.

Three-engager ticks (`coord.engagers3_pct_of_carrier_ticks`, % of carrier ticks, levels preset,
base → A-D → now):

| level | 11v11 | 5v5 |
|---|---|---|
| amateur | 0.02 → 0.02 → 0.05 | 0.04 → 0.00 → 0.02 |
| semi_pro | 0.10 → 0.10 → 0.15 | 0.37 → 0.00 → 0.00 |
| professional | 0.08 → 0.08 → 0.04 | 0.01 → 0.01 → 0.00 |
| world_class | 0.26 → 0.26 → 0.16 | 0.69 → 0.48 → 0.19 |
| legendary | 0.70 → 0.70 → 0.04 | 1.81 → 1.37 → 0.09 |

In `defending.rs::teammate_contain_never_yields_three_engagers`, ticks with three engagers went
0 → 20 → 0.

5v5 median |dv|/dt (`team_shape.rs::team_shape_5v5_hard_vs_hard`, the test's 3 seeds, bound
< 16 m/s²): 12.8 → 17.2 → 12.8. The test's other figures, base → now: goal-side share 62.4 % →
60.7 % (bound > 60 %), swarming 1.11 % → 2.65 %, dv-direction reversals 23.7 → 28.4 per 1000,
p95 |dv|/dt 26.2 → 28.8 m/s².

## Tests

`cargo test --workspace --release --no-fail-fast` from `sim/`: **195 passed, 0 failed, 5 ignored**
(base: 190 passed, 5 ignored; 5 tests are new). `cargo clippy --workspace --all-targets` reports
the same 11 warnings as the base commit.

New (`sim/psfc-sim/tests/one_model.rs`):

- `same_ball_launch_travels_the_same_in_both_formats`: a driven and a lofted ball, launched from the
  same spot relative to the centre, fly, bounce and roll identically, tick for tick, in 5v5 and
  11v11 (end to end through `MatchSimulation::tick`).
- `same_player_moves_and_tires_the_same_in_both_formats`: the same footballer accelerates, tops out,
  turns and shuttles identically in both formats under the same rule book. Under the Laws he spends
  long-term stamina and under Rush short-term stamina, whatever the format.
- `same_shot_gets_the_same_ai_evaluation_in_both_formats`: the same shot (9, 16, 24 and 28 m from
  goal) gets the same `shot_quality_pm` and the same CPU input in both formats.
- `format_scaling_reproduces_the_reference_pitch`: 11v11 reproduces every reference distance and the
  Law 1 markings; Rush's space-per-player scaling is about 2 %.
- `no_format_branch_in_sim_source`: a source scan of `psfc-sim/src` for `is_5v5`, `players_per_side`
  comparisons, `fmt_pick` and the like, with the `Auto` rule-book construction allowlisted.

Changed (each one encoded a format split):

- `sim::tests::audit_edge_cases_rstick_while_containing_clearance_tackle_and_skill_edge` (5v5): the
  speed one tick from rest had to exceed 0.5 m/s, which only the 5v5 acceleration reached. It now
  has to exceed 0.4 m/s, the one-body acceleration's first tick (14.4 + 0.095 x acc m/s², x 1.25 from
  rest).
- `sim::tests::codex_review_dual_map_isolation_and_pass_buffer_no_contain` (5v5): the speed after five
  ticks from rest had to exceed 2.5 m/s (5v5 acceleration). It now has to exceed 2.0 m/s (measured
  2.24 m/s with the one body).
- `sim::tests::input_buffering_free_kick_wall_and_live_substitutions_are_deterministic` (5v5): the
  wall had to stand at 4.5 m, a 5v5 constant. It now has to stand at the format's restart distance
  (`MatchFormat::restart_distance_mm`, 6.5 m on the Rush pitch).
- `tests/exclusivity.rs` `top_speed` helper and the analytics cruise metric: mirrored the
  1.205 / 1.220 sprint multiplier by format. They now read `avoidance::MAX_SPRINT_BONUS_PM`.
- `tests/human_cpu_parity.rs` contain-zone test: applied `RUSH_CONTAIN_ZONE_PM`. It now reads the
  level's zone, a fraction of the half-length on any pitch.
- Signature only, no expectation change: `tests/steering.rs`, `tests/avoidance.rs` and
  `tests/contact.rs` (`motion_step` without the format flag), and `tests/team_shape.rs`
  (`realistic_velocity_step` without its unused flag).

Section E changed no test. `defending.rs::teammate_contain_never_yields_three_engagers` and
`team_shape.rs::team_shape_5v5_hard_vs_hard`, which failed at A-D, pass with every bound as it
was. `referee.rs::keeper_holding_the_ball_over_eight_seconds_concedes_a_corner`, which an earlier
form of the outlet rule had flipped, passes without a setup change. The level profile tests
(monotone on every axis; World Class keeps the old Hard values) pass unchanged.

## Open items

1. **Thin margins.** The ladder target holds on seeds 1-3 and 4-6. On held-out seeds 7-12 three
   cells are level or behind, as at the base, and the 11v11 steps from Semi-Pro to World Class are
   thinner than at the base. A larger seed set (or longer matches) would give the level tuning a
   steadier target. `team_shape_5v5_hard_vs_hard` passes its goal-side bound with 0.7 points to
   spare (60.7 % against > 60 %).
2. **Shot volume.** 5v5 shot volume stays above FIFA's 8-12 band from Amateur to Professional,
   and Legendary's home side (6.0) falls below it. The 30 m shooting limit and the absolute through-ball lead cover more of a 63.7 m pitch. In 11v11,
   World Class and Legendary now shoot below 4 a match on some sides, and Professional above 7.
   Shot volume and accuracy should be tuned on top of this model, through `LevelProfile` decision
   knobs (shot gate, patience), not format branches. Done in
   [`shot-volume-fix.md`](shot-volume-fix.md): patience per chance, AI teammates challenging in
   their own third, top-level finishing through placement and one recalibration for both formats.
3. **Short-term stamina under the Laws.** The Laws model spends only long-term stamina and the Rush
   model only short-term stamina. FIFA has both bars in 11v11. A two-component stamina (short-term
   in every rule book, long-term only under the Laws) is the faithful next step. It would change
   11v11 play, so it is not part of this change.
4. **Rush markings.** EA gives the Rush pitch, the "proportionately larger" penalty area and centre
   circle and the 11v11 goal, but not the penalty mark, goal area or free-kick distance. These are
   derived with Law 1 proportions (mark at 2/3 of the area depth, goal area at 1/3, restart distance
   = circle radius). The renderer (`host/psfc_host/web/static/engine3d.js`) still draws its own
   approximations (mark at 0.68 x box depth, arc at 0.52 x box depth, goal area min(0.42 x box,
   5.5 m)). It should read the same `MatchFormat` methods when the WASM is next rebuilt.
5. **Absolute vs scaled judgement calls.** The doc's rules (goal-relative and ball/leg distances
   absolute, box spots in box depths, shape along/across the pitch, slot radii pitch-scaled,
   player-to-player distances by space per player) are one consistent reading. Press radius, the
   cut-back zones and the shooting ranges are absolute because the brief named them so. On the
   63.7 m pitch a 16 m press radius and a 30 m shooting range cover proportionally more of the
   pitch. That is the intended emergent effect, but it is also the main driver of the 5v5 shot and
   pressing changes.
