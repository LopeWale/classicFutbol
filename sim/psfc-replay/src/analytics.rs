//! `psfc-replay analyze`: deterministic CPU-vs-CPU match analytics.
//!
//! Strictly read-only with respect to `psfc-sim`: it builds a sample fixture, sets both controllers
//! to `SideController::Cpu`, ticks the simulation with idle external input (the sim generates CPU
//! input itself) and samples the public `MatchState` after every tick. Floats are used here for
//! reporting only; nothing is fed back into the simulation.
//!
//! Every metric key and its exact definition is listed in [`metric_definitions`], which is also
//! emitted into the JSON and Markdown reports.

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchEventType, MatchPhase, MatchSimulation,
    MatchState, PlayerActionState, PlayerRole, PlayerState, SideController, TeamSide, Vec2,
    TICKS_PER_SECOND,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

/// Metric map: dotted metric key -> value. Sorted, so JSON output is stable and diffable.
pub type Metrics = BTreeMap<String, f64>;

const TICKS_PER_MIN: f64 = (TICKS_PER_SECOND * 60) as f64;
/// FIFA/IFAB goal area (six-yard box) depth and its extension beyond each post.
const SIX_YARD_MM: f64 = 5_500.0;
const MOVING_SPEED: f64 = 1.0;
const SWARM_RADIUS: f64 = 1.6;
const GK_OFF_LINE_GOAL_M: f64 = 3.0;
const AIRBORNE_Z: f64 = 0.0;
const HEADER_MIN_Z: f64 = 0.14;
/// How far back (ticks) a goal may be from the scoring side's last `Shot` event to be attributed to it.
const GOAL_SHOT_LOOKBACK_TICKS: u32 = 10 * TICKS_PER_SECOND;

// Movement-coordination metrics (round 3, see docs/04 / the research report "What to measure").
/// Centre-to-centre distance below which two players overlap (the sim's `min_sep`, 2 x body radius 0.4 m).
const OVERLAP_DIST_M: f64 = 0.8;
// Round 5: a pair whose `PlayerState::jostle_partner` fields point at each other is judged against
// its jostle distance (`avoidance::jostle_pair_dist_mm`: 0.58 m while open, ramping back to 0.8 m
// over the cooldown) instead of `OVERLAP_DIST_M`, so legal shoulder contact is not an overlap.
/// An overlap episode longer than this many consecutive open-play ticks is a "stuck pair".
const STUCK_TICKS: u32 = 10;
/// Overlap depth above which a contact counts as real penetration rather than resting contact
/// (the separation pass leaves resolved pairs at 0.8 m minus fixed-point rounding).
const DEEP_OVERLAP_M: f64 = 0.01;
/// A position-correction sample above this (m/s) counts as "corrected" (fixed-point noise is ~1e-7).
const CORRECTED_MIN_MPS: f64 = 0.01;
/// Position-correction velocity threshold (research report target p99).
const CORRECTION_VEL_GATE: f64 = 0.3;
/// Dead band (m/s per tick) on the lateral velocity component for side-flip detection.
const SIDE_FLIP_EPS: f64 = 0.02;
const CHASE_RADIUS_M: f64 = 8.0;
const CHASE_CLOSING_MPS: f64 = 1.5;
const ENGAGE_RADIUS_M: f64 = 2.5;
const CRUISE_BALL_RADIUS_M: f64 = 8.0;
const CRUISE_FRACTION: f64 = 0.72;
const HEADING_P95_MIN_SPEED: f64 = 3.0;

// Round 4: defensive transition (`trans.*`), attacking support (`support.*`), flip detail.
/// Max loose-ball gap (ticks) between the losing side's last ownership and the opponent's first.
const TURNOVER_GAP_TICKS: u32 = 2 * TICKS_PER_SECOND;
/// Transition episode horizon / `time_to_shape` cap (ticks).
const TRANS_CAP_TICKS: u32 = 15 * TICKS_PER_SECOND;
const TRANS_SHAPE_RADIUS_M: f64 = 5.0;
const TRANS_RECOVERY_TICKS: u32 = 5 * TICKS_PER_SECOND;
const TRANS_SPRINT_MPS: f64 = 6.0;
/// Round 4 (area T): sprint band 25.2 km/h = 7.0 m/s (Bortnik et al. 2022), above the sim's 70%
/// cruise cap (~6.3 m/s), so capped jogging no longer reads as sprinting.
const TRANS_SPRINT7_MPS: f64 = 7.0;
/// Mark-steal window: a mark change counts while the old target is within 1.35x the marking zone.
const MARK_STEAL_ZONE_X: f64 = 1.35;
const TRANS_COUNTERPRESS_TICKS: u32 = 6 * TICKS_PER_SECOND;
const SUPPORT_MIN_M: f64 = 6.0;
const SUPPORT_MAX_M: f64 = 30.0;
const LANE_CLEAR_M: f64 = 1.5;
const FORWARD_OPTION_M: f64 = 3.0;
const RUN_BEHIND_MPS: f64 = 5.0;
/// Round 4: a committed run ended before this many ticks counts as abandoned (work area 5).
const RUN_ABANDON_TICKS: u32 = 60;
/// A runner who crossed the line must drop this far behind it again before a new run can count.
const RUN_REARM_M: f64 = 1.0;
const CLUSTER_PAIR_M: f64 = 4.0;
const CLUSTER_CARRIER_M: f64 = 15.0;
const SPEED_BAND_MPS: f64 = 3.0;
const HEADING_FLIP_MIN_DEG: f64 = 1.0;
/// Schmitt-band side flips (WA1 instrumentation): band on the lateral component (m/s) and the
/// number of consecutive samples a new side must persist before the debounced side changes.
const SIDE_FLIP_SCHMITT_EPS: f64 = 0.05;
const SIDE_FLIP_SCHMITT_DWELL: u8 = 4;
/// Side-flip cause buckets (`move.side_flips_cause.<name>`), in pipeline order.
const FLIP_CAUSES: [&str; 4] = ["desired", "sampler", "filter", "limiter"];
/// A Pass event is attributed to the open-play carrier sampled at most this many ticks before it.
const PASS_CARRIER_LOOKBACK_TICKS: u32 = 2;
/// Human-contact metrics (`human.contact.*`): an opponent closer than this (m, the sim's 0.81 m
/// shell plus its 1 cm contact slop) puts the controlled player in contact.
const HUMAN_CONTACT_M: f64 = 0.82;
/// Contact ticks whose pre-contact command is slower than this (m/s) carry no heading.
const HUMAN_CMD_MIN_MPS: f64 = 0.5;

#[inline]
fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Distance from `p` to the segment `a..b`.
fn dist_to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let ab = (b.0 - a.0, b.1 - a.1);
    let len2 = ab.0 * ab.0 + ab.1 * ab.1;
    if len2 <= 1e-12 {
        return dist(p, a);
    }
    let t = (((p.0 - a.0) * ab.0 + (p.1 - a.1) * ab.1) / len2).clamp(0.0, 1.0);
    dist(p, (a.0 + t * ab.0, a.1 + t * ab.1))
}

/// Second-last on-pitch player of `defending` (GK included) projected on the attacking axis of
/// the opponent (`x * sign`, sign = attacking side's attack_sign); `None` with fewer than 2.
fn second_last_proj(st: &MatchState, defending: TeamSide, sign: f64) -> Option<f64> {
    let mut v: Vec<f64> = st.players[defending.index()]
        .iter()
        .filter(|p| !p.sent_off)
        .map(|p| f(p.pos.x) * sign)
        .collect();
    if v.len() < 2 {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(v[v.len() - 2])
}

/// Offside position of `players[side][idx]`, mirroring the sim's `is_player_offside_at_pass`
/// (offsides enabled, past the rule book's offside zone line, `RulesProfile::offside_zone_mm`:
/// halfway under the Laws, +half_len/3 under Rush; more than
/// 0.15 m ahead of the ball and more than 0.2 m ahead of the second-last opponent). The GK is never
/// offside.
fn offside_position(st: &MatchState, side: TeamSide, idx: usize, sign: f64) -> bool {
    if !st.rules.offsides_enabled || idx == 0 {
        return false;
    }
    let recv = f(st.players[side.index()][idx].pos.x) * sign;
    let zone = psfc_sim::referee::RulesProfile::of(st).offside_zone_mm(&st.format) as f64 / 1_000.0;
    if recv <= zone || recv <= f(st.ball.pos.x) * sign + 0.15 {
        return false;
    }
    second_last_proj(st, side.opponent(), sign).is_some_and(|sl| recv > sl + 0.2)
}

/// Is the lane from `from` to `to` clear (no on-pitch player of `opp` within 1.5 m of the segment)?
fn lane_open(st: &MatchState, opp: TeamSide, from: (f64, f64), to: (f64, f64)) -> bool {
    st.players[opp.index()]
        .iter()
        .filter(|p| !p.sent_off)
        .all(|p| dist_to_segment(v2(p.pos), from, to) > LANE_CLEAR_M)
}

/// Sprint top speed (m/s) at full stamina, mirroring `step_all_players`:
/// `(5450 + 26 * pace) mm/s * (1 + max_sprint_bonus)`, the same bonus in every format
/// (`avoidance::MAX_SPRINT_BONUS_PM`, 0.220).
fn approx_top_speed(pace: u8) -> f64 {
    let base = (5_450.0 + 26.0 * f64::from(pace)) / 1_000.0;
    base * (1_000 + psfc_sim::avoidance::MAX_SPRINT_BONUS_PM) as f64 / 1_000.0
}

/// Nearest-rank percentile (`q` in 0..=1) of an unsorted sample; 0 for an empty sample.
fn percentile(v: &mut [f32], q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let rank = ((q * v.len() as f64).ceil() as usize).clamp(1, v.len());
    f64::from(v[rank - 1])
}

/// Overlap / stuck-pair accumulator for one pair class.
#[derive(Default, Clone)]
struct CollAcc {
    /// Open-play ticks with at least one overlapping pair of this class.
    ticks: u64,
    /// Open-play ticks with at least one pair of this class overlapping by more than 1 cm.
    deep_ticks: u64,
    /// Overlap episodes (pair goes from >= 0.8 m to < 0.8 m, or starts overlapped at open play).
    events: u64,
    depth: Mean,
    depth_max: f64,
    stuck: u64,
    stuck_dur: Mean,
}

impl CollAcc {
    fn close_run(&mut self, run: u32) {
        if run > STUCK_TICKS {
            self.stuck += 1;
            self.stuck_dur.add(f64::from(run));
        }
    }
}

/// Round 5: a dive (Diving action ticks) longer than this many ticks is a "long dive"; it equals
/// the 90-tick goal celebration (`MatchPhase::GoalScored`) during which the sim freezes actions.
const DIVE_LONG_TICKS: u32 = 90;
/// Round 5: a body is "down" (on the turf) in a dive while z <= 40 mm, the sim's dive-exit gate.
const DIVE_DOWN_Z_MM: i64 = 40;
/// Round 5: depth thresholds (m) for the `collisions.depth.*` deep-overlap tick counters.
const DEPTH_GT5_M: f64 = 0.05;
const DEPTH_GT10_M: f64 = 0.10;
/// Round-5 fix: a goal conceded within this many ticks of the keeper's own parry / tip is a rebound.
const REBOUND_GOAL_TICKS: u32 = 120;
/// Round-5 fix: a grounded keeper counts as "down with a live ball" while the ball is in open play,
/// not in his hands, and within this distance of him.
const LIVE_BALL_RANGE_MM: i64 = 4_000;
/// Keeper live-ball branch: a parry "comes to rest" in the central channel when, at rest, it is
/// within this depth of the goal line and between the posts (sim GK_CENTRAL_CHANNEL_DEPTH_MM).
const PARRY_CHANNEL_DEPTH_M: f64 = 6.0;
/// A followed parry is at rest once its ground speed falls below this (m/s).
const PARRY_REST_SPEED_MPS: f64 = 1.0;
/// A followed parry is resolved at the latest this many ticks after the save.
const PARRY_FOLLOW_TICKS: u32 = 240;

// ---------------------------------------------------------------------------------------------
// Round 6 (measurement round): defending, pressing, pass mix, shots and xG, punishing errors,
// referee events, contact episodes and keeper hand-holds. See `metric_definitions` for each key.
// ---------------------------------------------------------------------------------------------

/// A defender this close (m) to the opponent's carrier is pressing him (`press.*`).
const PRESS_RADIUS_M: f64 = 2.0;
/// Opponent pair closer than this (m) is in body contact (`contact.*`): the sim's 0.81 m contact
/// shell plus its 1 cm slop, the same threshold as `human.contact.*`.
const CONTACT_M: f64 = HUMAN_CONTACT_M;
/// Window (ticks) after a turnover won in the opponent's half for `punish.*`.
const PUNISH_WINDOW_TICKS: u32 = 10 * TICKS_PER_SECOND;
/// A pass whose intended target is at least this share of the pitch width across from the passer
/// is a switch (StatsBomb Open Data spec: "ball transitioned at least 50% of the pitch").
const SWITCH_WIDTH_FRAC: f64 = 0.5;
/// A pass whose direction is within this many degrees of the attacking direction is forward
/// (sideways is 75-105 degrees in the Opta-based augmented possession framework, LJMU).
const FORWARD_MAX_DEG: f64 = 75.0;
/// xG of a penalty kick (Soccermatics lesson 2 convention).
const PENALTY_XG: f64 = 0.8;
/// The xG model's fitted region: shots farther than this (m) from the goal line are evaluated at it.
const XG_MAX_X_M: f64 = 40.0;
/// Keeper hand-hold thresholds (s): the Laws' former six-second rule and the 2025/26 eight seconds.
const GK_HOLD_SIX_S: f64 = 6.0;
const GK_HOLD_EIGHT_S: f64 = 8.0;
/// Pass kinds of `pass.*` by the passer's `recent_kick_kind` on the launch tick (1 / 2 / 3).
const PASS_KINDS: [&str; 3] = ["ground", "through", "lofted"];
/// Foul kinds of `ref.fouls.<kind>_per_10min`, always emitted (0 when absent); see [`foul_kind`].
const FOUL_KINDS: [&str; 5] = ["challenge", "holding_pushing", "impeding", "double_touch", "other"];

/// Foul kind for `ref.fouls.<kind>_per_10min`: from the referee's call on the event (the offence),
/// else (restart infringements, events written before the referee carried a call) from the detail
/// text the sim writes. Add any new name to [`FOUL_KINDS`] (and its definition).
fn foul_kind(ev: &psfc_sim::MatchEvent) -> &'static str {
    use psfc_sim::referee::Offence;
    if let Some(c) = &ev.call {
        return match c.offence {
            Offence::Tackle | Offence::SlideTackle | Offence::Charge | Offence::ChallengeOnKeeper => "challenge",
            Offence::Holding | Offence::Push => "holding_pushing",
            Offence::ImpedingWithContact | Offence::Impeding => "impeding",
            Offence::KeeperHandlingTime => "other",
        };
    }
    let d = ev.detail.to_ascii_lowercase();
    if d.contains("double-touch") || d.contains("double touch") {
        "double_touch"
    } else if d.starts_with("foul by") {
        "challenge"
    } else {
        "other"
    }
}

/// Open-play expected goals of a shot `x_m` metres from the attacked goal line and `c_m` metres
/// from the pitch's long axis, for a goal `goal_w_m` wide: the Soccermatics lesson-2 logistic model
/// (D. Sumpter, "Fitting the xG model", soccermatics.readthedocs.io) fitted on the 8,451 non-penalty
/// shots of Wyscout's public Premier League 2017/18 event data (Pappalardo et al. 2019, Scientific
/// Data 6:236):
/// `logit = 0.5103 + 0.6338 a - 0.2798 d + 0.1243 x - 0.0300 c + 0.0014 x^2 + 0.0041 c^2 - 0.1251 a x`,
/// with d = sqrt(x^2 + c^2) and a the angle (rad) the goal mouth subtends. `x` is clamped to the
/// fitted region (<= 40 m), beyond which the quadratic terms rise.
pub fn xg_open_play(x_m: f64, c_m: f64, goal_w_m: f64) -> f64 {
    let x = x_m.clamp(0.1, XG_MAX_X_M);
    let c = c_m.abs();
    let d = (x * x + c * c).sqrt();
    let mut a = (goal_w_m * x / (x * x + c * c - (goal_w_m / 2.0).powi(2))).atan();
    if a < 0.0 {
        a += std::f64::consts::PI;
    }
    let logit = 0.5103 + 0.6338 * a - 0.2798 * d + 0.1243 * x - 0.0300 * c + 0.0014 * x * x
        + 0.0041 * c * c
        - 0.1251 * a * x;
    1.0 / (1.0 + (-logit).exp())
}

/// One tracked open-play pass of a side (round 6), from its launch to its next owner / kicker.
#[derive(Clone, Copy)]
struct PassTrack {
    passer: usize,
    /// Index into [`PASS_KINDS`].
    kind: usize,
    switch: bool,
}

/// How a tracked pass ended.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PassEnd {
    Completed,
    Intercepted,
    Incomplete,
}

/// Round-6 per-side accumulators.
#[derive(Default, Clone)]
struct R6Side {
    // Defending.
    tackle_attempts: u64,
    tackles_won: u64,
    interceptions: u64,
    interception_events: u64,
    // Pressing (this side defending): open closing-down episode (reception tick, carrier slot).
    close_ep: Option<(u32, usize)>,
    close_times: Vec<f32>,
    close_unpressed: u64,
    receptions: u64,
    opp_carrier_ticks: u64,
    pressured_ticks: u64,
    // Passing (this side's open-play passes).
    ptrack: Option<PassTrack>,
    pass_att: [u64; 3],
    pass_cmp: [u64; 3],
    switch_att: u64,
    switch_cmp: u64,
    forward: u64,
    pass_len: Mean,
    pass_intercepted: u64,
    clearances: u64,
    restart_passes: u64,
    // Shooting.
    shots: u64,
    shot_dist: Mean,
    xg: f64,
    outside_box: u64,
    penalties_taken: u64,
    // Punishing errors: turnovers this side won in the opponent's half and the open window
    // (t0, shot seen, goal seen).
    high_to: u64,
    high_win: Option<(u32, bool, bool)>,
    high_to_shot: u64,
    high_to_goal: u64,
    shots_after_high: u64,
    goals_after_high: u64,
    // Referee events.
    fouls: u64,
    foul_kinds: BTreeMap<&'static str, u64>,
    yellows: u64,
    reds: u64,
    blues: u64,
    keeper_8s: u64,
    pens_awarded: u64,
    pens_conceded: u64,
    advantages: u64,
    // Contact episodes this side takes part in.
    contact_carrier: u64,
    contact_initiated: u64,
    contact_controlled: u64,
    // Keeper ball-in-hands holds (current run in ticks, finished holds in seconds).
    hold_run: u32,
    holds: Vec<f32>,
}

impl R6Side {
    fn end_pass(&mut self, end: PassEnd) -> bool {
        let Some(t) = self.ptrack.take() else {
            return false;
        };
        match end {
            PassEnd::Completed => {
                self.pass_cmp[t.kind] += 1;
                self.switch_cmp += u64::from(t.switch);
            }
            PassEnd::Intercepted => self.pass_intercepted += 1,
            PassEnd::Incomplete => {}
        }
        end == PassEnd::Intercepted
    }

    /// Closes the punishing-error window (if any).
    fn close_high_window(&mut self) {
        if let Some((_, shot, goal)) = self.high_win.take() {
            self.high_to_shot += u64::from(shot);
            self.high_to_goal += u64::from(goal);
        }
    }

    fn close_hold(&mut self) {
        if self.hold_run > 0 {
            self.holds
                .push((f64::from(self.hold_run) / f64::from(TICKS_PER_SECOND)) as f32);
            self.hold_run = 0;
        }
    }
}

/// Ends side `s`'s tracked pass; an interception is credited to the opponent.
fn r6_end_pass(r6: &mut [R6Side; 2], s: usize, end: PassEnd) {
    if r6[s].end_pass(end) {
        r6[1 - s].interceptions += 1;
    }
}

/// Round 5: one goalkeeper dive being followed from its first Diving tick.
#[derive(Clone, Copy)]
struct DiveTrack {
    start: u32,
    /// Sample tick on which the player was first seen not Diving (None while still diving).
    dive_end: Option<u32>,
    /// Diving ticks with z <= 40 mm.
    down: u32,
    /// At least one Diving tick was sampled during `MatchPhase::GoalScored`.
    in_goal: bool,
    /// The previous sampled tick was `MatchPhase::GoalScored`.
    prev_gs: bool,
    /// The action on the previous sampled tick: a Diving / GettingUp / Cooldown counter that does
    /// not change between GoalScored ticks is the frozen-keeper signal.
    prev_action: PlayerActionState,
}

/// Round 5: depth-aware overlap accumulator (match-level, open play, all on-pitch pairs).
#[derive(Default, Clone)]
struct DepthAcc {
    depth_cm: Mean,
    depth_max_cm: f64,
    ticks_gt5: u64,
    ticks_gt10: u64,
    carrier_ticks_gt5: u64,
    carrier_ticks_gt10: u64,
    /// Same as ticks_gt5 / ticks_gt10, excluding pairs whose episode began at a restart.
    running_ticks_gt5: u64,
    running_ticks_gt10: u64,
    carrier_ep_len: Mean,
    onset_speed: Mean,
    onset_speed_deep: Mean,
    onset_speed_shallow: Mean,
    /// Episodes already overlapping on the first open-play tick after a stoppage.
    restart_eps: u64,
    /// Round 5: pair-ticks of an open mutual jostle closer than 0.8 m (judged against
    /// `JOSTLE_DIST_M`, so excluded from the depth measures above).
    jostle_pair_ticks: u64,
}

/// Per-pair state of the current overlap episode for [`DepthAcc`].
#[derive(Default, Clone, Copy)]
struct DepthEp {
    onset_speed: f64,
    max_depth: f64,
    carrier: bool,
    /// The episode began on the first open-play tick after a stoppage (restart arrangement).
    restart: bool,
}

impl DepthAcc {
    fn close(&mut self, ep: DepthEp, run: u32) {
        if run == 0 {
            return;
        }
        if ep.carrier {
            self.carrier_ep_len.add(f64::from(run));
        }
        if ep.restart {
            return;
        }
        if ep.max_depth > DEPTH_GT5_M {
            self.onset_speed_deep.add(ep.onset_speed);
        } else {
            self.onset_speed_shallow.add(ep.onset_speed);
        }
    }
}

/// Pair classes: 0 any pair, 1 home-home, 2 away-away, 3 home-away.
const COLL_ANY: usize = 0;
const COLL_OPP: usize = 3;

#[inline]
fn f(x: Fp) -> f64 {
    x.raw() as f64 / Fp::ONE_RAW as f64
}

#[inline]
/// The player is in a stumble: the action state, or a human contact stumble that keeps steering.
fn human_stumbling(p: &PlayerState) -> bool {
    matches!(p.action, PlayerActionState::Stumbled { .. }) || p.contact_stumble_ticks > 0
}

fn v2(v: Vec2) -> (f64, f64) {
    (f(v.x), f(v.y))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormatKind {
    #[serde(rename = "5v5")]
    FiveASide,
    #[serde(rename = "11v11")]
    ElevenASide,
}

impl FormatKind {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "5v5" | "5" => Ok(Self::FiveASide),
            "11v11" | "11" => Ok(Self::ElevenASide),
            o => Err(format!("invalid --format '{o}' (expected 5v5 or 11v11)")),
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::FiveASide => "5v5",
            Self::ElevenASide => "11v11",
        }
    }
}

pub fn parse_difficulty(s: &str) -> Result<CpuDifficulty, String> {
    CpuDifficulty::parse(s).ok_or_else(|| {
        format!("invalid difficulty '{s}' (expected amateur|semi_pro|professional|world_class|legendary; easy|normal|hard also accepted)")
    })
}

const fn difficulty_label(d: CpuDifficulty) -> &'static str {
    d.label()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalyzeConfig {
    pub format: FormatKind,
    pub seeds: u32,
    pub seed_base: u64,
    pub minutes: u32,
    pub home_difficulty: CpuDifficulty,
    pub away_difficulty: CpuDifficulty,
    /// Round 4: the home side is `SideController::Human`, fed `ai::suggest_cpu_input` every tick.
    #[serde(default)]
    pub home_autopilot: bool,
    #[serde(default)]
    pub away_autopilot: bool,
}

impl AnalyzeConfig {
    /// `world_class` for a CPU side, `autopilot-world_class` for an auto-piloted human side.
    fn side_label(&self, side: TeamSide) -> String {
        let (d, ap) = match side {
            TeamSide::Home => (self.home_difficulty, self.home_autopilot),
            TeamSide::Away => (self.away_difficulty, self.away_autopilot),
        };
        if ap {
            format!("autopilot-{}", difficulty_label(d))
        } else {
            difficulty_label(d).to_string()
        }
    }

    pub fn label(&self) -> String {
        format!(
            "{} {} vs {} ({} min x {} seeds from {})",
            self.format.label(),
            self.side_label(TeamSide::Home),
            self.side_label(TeamSide::Away),
            self.minutes,
            self.seeds,
            self.seed_base
        )
    }

    /// Stable id used by `--compare` to pair reports across runs (unchanged for CPU-vs-CPU).
    pub fn id(&self) -> String {
        format!(
            "{}_{}_vs_{}_{}min_{}x{}",
            self.format.label(),
            self.side_label(TeamSide::Home),
            self.side_label(TeamSide::Away),
            self.minutes,
            self.seeds,
            self.seed_base
        )
    }

    pub fn command_line(&self) -> String {
        let mut s = format!(
            "psfc-replay analyze --format {} --seeds {} --seed-base {} --minutes {} --home-difficulty {} --away-difficulty {}",
            self.format.label(),
            self.seeds,
            self.seed_base,
            self.minutes,
            difficulty_label(self.home_difficulty),
            difficulty_label(self.away_difficulty)
        );
        if self.home_autopilot {
            s.push_str(" --home-controller autopilot");
        }
        if self.away_autopilot {
            s.push_str(" --away-controller autopilot");
        }
        s
    }

    /// Half duration in ticks so that the full match clock is `minutes`.
    pub fn half_duration_ticks(&self) -> u32 {
        (self.minutes * 60 * TICKS_PER_SECOND / 2).max(1)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SeedReport {
    pub seed: u64,
    pub final_hash_hex: String,
    pub ticks_simulated: u32,
    pub finished: bool,
    pub score: [u16; 2],
    pub match_metrics: Metrics,
    pub home: Metrics,
    pub away: Metrics,
    /// Name of a goalkeeper-scenario field found in the public state (`None` until the sim exposes one).
    pub gk_scenario_field: Option<String>,
    /// Ticks spent in each observed scenario value, per side.
    pub gk_scenario_ticks: [BTreeMap<String, u64>; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConfigReport {
    pub id: String,
    pub label: String,
    pub command: String,
    pub config: AnalyzeConfig,
    pub gameplay_version: String,
    pub final_hashes: Vec<String>,
    pub mean_match: Metrics,
    pub mean_home: Metrics,
    pub mean_away: Metrics,
    /// Mean of home and away (both sides are CPU, so this is the headline per-team number).
    pub mean_teams: Metrics,
    #[serde(default)]
    pub per_seed: Vec<SeedReport>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub tool: String,
    pub reports: Vec<ConfigReport>,
    pub definitions: BTreeMap<String, String>,
    /// Round 6: preset name(s) of the run (absent in older reports).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// Round 6: level distinctness, ladder, parity and reference-band summaries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<crate::summary::Summaries>,
    /// Round 6: wall-clock seconds of the run (machine-dependent; not part of determinism).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_time_s: Option<f64>,
}

// ---------------------------------------------------------------------------------------------
// Accumulators
// ---------------------------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
struct Mean {
    sum: f64,
    n: u64,
}

impl Mean {
    fn add(&mut self, v: f64) {
        self.sum += v;
        self.n += 1;
    }
    fn get(self) -> f64 {
        if self.n == 0 {
            0.0
        } else {
            self.sum / self.n as f64
        }
    }
}

const ROLES: [(&str, PlayerRole); 4] = [
    ("goalkeeper", PlayerRole::Goalkeeper),
    ("defender", PlayerRole::Defender),
    ("midfielder", PlayerRole::Midfielder),
    ("forward", PlayerRole::Forward),
];

fn role_index(r: PlayerRole) -> usize {
    match r {
        PlayerRole::Goalkeeper => 0,
        PlayerRole::Defender => 1,
        PlayerRole::Midfielder => 2,
        PlayerRole::Forward => 3,
    }
}

/// Index 0 = attacking, 1 = defending.
#[derive(Default, Clone)]
struct PhaseAcc {
    ticks: u64,
    anchor_dist: [Mean; 4],
    anchor_dist_shape: [Mean; 4],
    line_var: Mean,
    line_std: Mean,
    behind_ball: Mean,
    bbox_area: Mean,
    bbox_depth: Mean,
    bbox_width: Mean,
    carrier_ticks: u64,
    swarm2: u64,
    swarm3: u64,
    // Round-3 shape
    length: Mean,
    width: Mean,
    stretch: Mean,
    nearest_mate: Vec<f32>,
}

#[derive(Default, Clone)]
struct SideAcc {
    open_ticks: u64,
    // Goalkeeper
    gk_out6: u64,
    gk_outbox: u64,
    gk_line_dist: Mean,
    gk_line_dist_max: f64,
    gk_rush: u64,
    /// Length (ticks) of the current continuous open-play stretch outside the goal area.
    gk_excursion_len: u64,
    gk_excursions: Mean,
    gk_excursions_gt1s: u64,
    gk_prev_in6: Option<bool>,
    gk_gathers: u64,
    gk_catches: u64,
    gk_parries: u64,
    gk_tips: u64,
    goals_conceded: u64,
    goals_conceded_gk_off_line: u64,
    goals_conceded_no_shot: u64,
    gk_line_dist_at_conceded_shot: Mean,
    gk_scenario_prev: Option<String>,
    gk_scenario_switches: u64,
    gk_scenario_ticks: BTreeMap<String, u64>,
    // Shape
    phase: [PhaseAcc; 2],
    // Movement
    heading_hist: [u64; 4],
    turn_rate: Mean,
    lateral_accel: Mean,
    reversals: u64,
    accel: Mean,
    accel_gt10: u64,
    speed_osc: u64,
    speed_osc_n: u64,
    accel_pos: Mean,
    max_dspeed: f64,
    player_ticks: u64,
    // Aerial
    jumps_outfield: u64,
    jumps_gk: u64,
    max_airborne: u64,
    headers: u64,
    headers_shot: u64,
    headers_clear: u64,
    headers_pass: u64,
    // Events
    offsides: u64,
    // Coordination (round 3)
    corr_vel: Vec<f32>,
    side_flips: u64,
    heading_gt3: Vec<f32>,
    loose_ticks: u64,
    dual_chaser_ticks: u64,
    max_chasers: u64,
    engager3: u64,
    cruise_n: u64,
    cruise_over: u64,
    // Round 4: defensive transition (this side lost the ball).
    trans_count: u64,
    trans_ep: Option<TransEp>,
    trans_shape: Mean,
    trans_shape_capped: u64,
    trans_shape_excluded: u64,
    trans_shape_at_t0: u64,
    trans_shape_static: Mean,
    trans_shape_static_capped: u64,
    trans_shape_static_excluded: u64,
    trans_behind3: Mean,
    trans_behind6: Mean,
    trans_fwd_speed: Mean,
    trans_fwd_sprint: u64,
    trans_mid_speed: Mean,
    trans_mid_sprint: u64,
    trans_fwd_sprint7: u64,
    trans_mid_sprint7: u64,
    trans_fwd_high: Mean,
    /// Mean outfield stamina (permille) on the last open-play tick of the match.
    stamina_end: Option<f64>,
    /// Mark changes while the previous target is still within 1.35x the zone, and the
    /// outfielder-ticks of defending (opponent owns the ball) they are counted over.
    mark_steals: u64,
    mark_def_ticks: u64,
    prev_marks: Vec<u8>,
    trans_counterpress: u64,
    // Round 4: attacking support (this side has an outfield carrier).
    sup_ticks: u64,
    sup_open: Vec<f32>,
    sup_le1: u64,
    sup_nearest: Mean,
    sup_fwd: Mean,
    sup_cluster: u64,
    sup_width: Mean,
    sup_depth: Mean,
    sup_runs: u64,
    /// Per slot: 0 = not armed, 1 = armed (at/behind the line), 2 = crossed (re-arm 1 m behind).
    run_state: Vec<u8>,
    /// Round 4 (work area 3): committed runs seen last open-play tick, per slot `(role, since)`
    /// from the sim's `TeamAiMemory::run_role` / `run_since`, and abandoned runs counted.
    run_prev: Vec<(u8, u32)>,
    sup_run_abandon: u64,
    /// Intended receiver of this side's pass in flight on the previous open-play tick.
    prev_pass_to: Option<usize>,
    /// Releases of committed runners (CPU pass decision or a pass launched toward the runner),
    /// the last CPU release stamp seen, and the release passes pending / launched / completed.
    sup_releases: u64,
    rel_last_stamp: u32,
    rel_last_cpu: Option<(usize, u32)>,
    rel_pending: Option<usize>,
    rel_passes: u64,
    rel_completed: u64,
    /// Last open-play outfield-carrier sample: (carrier idx, tick, open-lane mask of teammates).
    last_carrier: Option<(usize, u32, u32)>,
    /// Pass in progress: (passer idx, open-lane mask at the last carrier sample).
    pending_pass: Option<(usize, u32)>,
    passes_completed: u64,
    passes_open: u64,
    // Round 4: flip detail.
    flips_class: [u64; 4],
    ticks_class: [u64; 4],
    flips_band: [u64; 2],
    ticks_band: [u64; 2],
    heading_flips: u64,
    // WA1 instrumentation: Schmitt-band side flips and the raw side flips split by cause.
    flips_schmitt: u64,
    flips_cause: [u64; 4],
    // Round 5: goalkeeper dive lifecycle (any slot that enters PlayerActionState::Diving).
    dive_tracks: Vec<Option<DiveTrack>>,
    dives: u64,
    dive_dur: Mean,
    dive_dur_max: f64,
    dive_down: Mean,
    dive_down_max: f64,
    dive_to_normal: Mean,
    dive_gt90: u64,
    dive_frozen_ticks: u64,
    dive_in_goal: u64,
    dive_kickoff_reset: u64,
    /// Round-5 fix: Diving / GettingUp ticks with a live ball within LIVE_BALL_RANGE_MM.
    dive_live_ball_down_ticks: u64,
    /// Round-5 fix: goals conceded within REBOUND_GOAL_TICKS of this side's own parry / tip.
    rebound_goals: u64,
    // Steering-authority round: the human-controlled player in contact (human sides only).
    /// Open-play ticks the controlled player had an opponent within HUMAN_CONTACT_M.
    hc_contact_ticks: u64,
    /// Per contact tick with a command above HUMAN_CMD_MIN_MPS: angle (deg) between the
    /// pre-contact velocity (steer_debug.pre_contact) and the end-of-tick velocity.
    hc_dev: Vec<f32>,
    /// Forward speed kept along the command (end-of-tick velocity . u_cmd / |cmd|).
    hc_fwd_keep: Mean,
    /// Contact ticks on which the end-of-tick velocity points against the command.
    hc_reversals: u64,
    /// Stumble episodes of the controlled player (onset while controlled) and their lengths.
    hc_stumbles: u64,
    /// Of those, the ones that are human contact stumbles (PlayerState::contact_stumble_ticks).
    hc_contact_stumbles: u64,
    hc_stumble_len: Mean,
    /// Per slot: tick the current stumble started (None when not stumbling or not tracked).
    hc_stumble_start: Vec<Option<u32>>,
    /// Live-ball branch split of dive_live_ball_down_ticks (PlayerState::gk_recovery.branch):
    /// [dead-ball, gather, re-dive, scramble], plus the airborne subset of dead-ball.
    live_down_branch: [u64; 4],
    live_down_airborne: u64,
    /// Parries / body blocks followed to where they come to rest, and how many rest in the
    /// central channel (PARRY_CHANNEL_DEPTH_M in front of goal, between the posts) or go in.
    parry_tracked: u64,
    parry_central: u64,
}

/// An active defensive-transition episode of the side that lost the ball.
#[derive(Clone, Copy)]
struct TransEp {
    t0: u32,
    shape_done: bool,
    static_done: bool,
}

#[derive(Clone)]
struct PrevPlayer {
    id: String,
    vel: (f64, f64),
    pos: (f64, f64),
    /// Velocity derived from the position delta to the tick before (m/s), if that tick was sampled.
    pos_vel: Option<(f64, f64)>,
    /// Speed change (m/s) from the tick before, if that tick was sampled.
    dspeed: Option<f64>,
    z: f64,
    recent_kick_ticks: u8,
    /// Signed lateral velocity component (m/s) of the last heading sample, if that tick had one.
    lat: Option<f64>,
    /// Signed heading change (deg) of the last heading sample, if that tick had one.
    theta: Option<f64>,
    /// Signed lateral component (m/s, versus the previous tick's velocity) of the steering stages
    /// `[desired, selected, filtered]` on the last heading sample (psfc_sim `steer_debug`).
    lat_stage: [Option<f64>; 3],
    /// Schmitt-band side detector: debounced side (`-1`, `0`, `1`), the side currently trying to
    /// take over and for how many consecutive samples.
    sch_side: i8,
    sch_cand: i8,
    sch_run: u8,
}

fn close_excursion(a: &mut SideAcc) {
    let secs = a.gk_excursion_len as f64 / f64::from(TICKS_PER_SECOND);
    a.gk_excursions.add(secs);
    if secs > 1.0 {
        a.gk_excursions_gt1s += 1;
    }
    a.gk_excursion_len = 0;
}

/// Inserts the mean only when it has samples, so seed means average over the seeds that have one
/// (an empty mean would otherwise enter the seed average as 0).
fn put_nonempty(m: &mut Metrics, k: &str, v: Mean) {
    if v.n > 0 {
        m.insert(k.into(), v.get());
    }
}

/// Round 5: records the Diving part of a dive that left Diving on sample tick `end`.
fn close_dive_phase(a: &mut SideAcc, t: &mut DiveTrack, end: u32) {
    let dur = end.saturating_sub(t.start);
    t.dive_end = Some(end);
    a.dive_dur.add(f64::from(dur));
    a.dive_dur_max = a.dive_dur_max.max(f64::from(dur));
    a.dive_down.add(f64::from(t.down));
    a.dive_down_max = a.dive_down_max.max(f64::from(t.down));
    a.dive_gt90 += u64::from(dur > DIVE_LONG_TICKS);
    a.dive_in_goal += u64::from(t.in_goal);
}

/// Round 5: advances the dive lifecycle of `side`'s slot `slot` by one sampled tick (every phase,
/// not only open play: the point is to see the keeper during `MatchPhase::GoalScored`).
fn dive_step(a: &mut SideAcc, slot: usize, p: &PlayerState, tick: u32, gs: bool, live_near: bool) {
    if a.dive_tracks.len() <= slot {
        a.dive_tracks.resize(slot + 1, None);
    }
    if live_near && p.action.is_dive_lifecycle() {
        a.dive_live_ball_down_ticks += 1;
        let b = usize::from(p.gk_recovery.branch).min(3);
        a.live_down_branch[b] += 1;
        if let PlayerActionState::Diving { ticks_left, kind, .. } = p.action {
            let k = usize::from(psfc_sim::state::effective_dive_kind(kind));
            if b == 0 && psfc_sim::state::dive_elapsed_ticks(ticks_left, kind) < psfc_sim::DIVE_GROUND_TICKS[k] {
                a.live_down_airborne += 1;
            }
        }
    }
    let diving = matches!(p.action, PlayerActionState::Diving { .. });
    let down = p.z <= Fp::from_milli(DIVE_DOWN_Z_MM);
    let mut track = a.dive_tracks[slot];
    // A new dive while the previous one is still recovering (not reachable in the current sim:
    // Diving is only entered from Normal) closes the old one at this tick.
    if diving {
        if let Some(t) = track.filter(|t| t.dive_end.is_some()) {
            a.dive_to_normal.add(f64::from(tick.saturating_sub(t.start)));
            track = None;
        }
    }
    match track.as_mut() {
        None => {
            if diving {
                a.dives += 1;
                track = Some(DiveTrack {
                    start: tick,
                    dive_end: None,
                    down: u32::from(down),
                    in_goal: gs,
                    prev_gs: gs,
                    prev_action: p.action,
                });
            }
        }
        Some(t) => {
            if t.dive_end.is_none() {
                if diving {
                    t.down += u32::from(down);
                    t.in_goal |= gs;
                } else {
                    a.dive_kickoff_reset += u64::from(t.prev_gs && !gs);
                    close_dive_phase(a, t, tick);
                }
            }
            // Frozen = grounded action whose state (counter) did not advance since the previous
            // sampled tick while the phase is GoalScored. Before round 5 tick() returned early in
            // that phase, so every such tick counted; now a counting-down dive or get-up does not.
            let busy = matches!(
                p.action,
                PlayerActionState::Diving { .. }
                    | PlayerActionState::GettingUp { .. }
                    | PlayerActionState::Cooldown { .. }
            );
            a.dive_frozen_ticks += u64::from(busy && gs && t.prev_gs && p.action == t.prev_action);
            t.prev_gs = gs;
            t.prev_action = p.action;
            if matches!(p.action, PlayerActionState::Normal) {
                a.dive_to_normal.add(f64::from(tick.saturating_sub(t.start)));
                track = None;
            }
        }
    }
    a.dive_tracks[slot] = track;
}

/// Round 5: closes dives still open when the match ends (at the final sampled tick).
fn dive_finish(a: &mut SideAcc, tick: u32) {
    for slot in 0..a.dive_tracks.len() {
        if let Some(mut t) = a.dive_tracks[slot].take() {
            if t.dive_end.is_none() {
                close_dive_phase(a, &mut t, tick.saturating_add(1));
            }
            a.dive_to_normal
                .add(f64::from(tick.saturating_add(1).saturating_sub(t.start)));
        }
    }
}

/// The six-yard box and penalty box membership for a point relative to `side`'s own goal.
fn box_flags(st: &MatchState, side: TeamSide, p: (f64, f64)) -> (bool, bool, f64) {
    let sign = side.attack_sign(st.second_half_swapped()) as f64;
    let half_len = st.format.pitch_length_mm as f64 / 2_000.0;
    let own_goal_x = -sign * half_len;
    let depth = (p.0 - own_goal_x).abs();
    let goal_hw = st.format.goal_width_mm as f64 / 2_000.0;
    let in6 = depth <= SIX_YARD_MM / 1_000.0 && p.1.abs() <= goal_hw + SIX_YARD_MM / 1_000.0;
    let inbox = depth <= st.format.penalty_box_depth_mm as f64 / 1_000.0
        && p.1.abs() <= st.format.penalty_box_width_mm as f64 / 2_000.0;
    (in6, inbox, depth)
}

/// Looks for a goalkeeper scenario/mode field in the serialized GK `PlayerState`, then in the
/// top-level `MatchState` (per-side arrays are indexed by side). Purely reflective so this tool
/// compiles unchanged against sims with or without such a field.
fn is_scenario_key(k: &str) -> bool {
    let k = k.to_ascii_lowercase();
    k.contains("scenario") || k.contains("gk_mode") || k.contains("keeper_mode") || k == "gk_state"
}

fn scenario_value(v: &serde_json::Value, side: TeamSide) -> String {
    match v {
        serde_json::Value::Array(a) if a.len() == 2 => a[side.index()].to_string(),
        other => other.to_string(),
    }
}

struct ScenarioProbe {
    /// `Some((in_player_state, key))` once discovered.
    key: Option<(bool, String)>,
}

impl ScenarioProbe {
    fn discover(st: &MatchState) -> Self {
        if let Ok(serde_json::Value::Object(m)) = serde_json::to_value(&st.players[0][0]) {
            if let Some(k) = m.keys().find(|k| is_scenario_key(k)) {
                return Self {
                    key: Some((true, k.clone())),
                };
            }
        }
        if let Ok(serde_json::Value::Object(m)) = serde_json::to_value(st) {
            if let Some(k) = m.keys().find(|k| is_scenario_key(k)) {
                return Self {
                    key: Some((false, k.clone())),
                };
            }
        }
        Self { key: None }
    }

    fn sample(&self, st: &MatchState) -> Option<[String; 2]> {
        let (in_player, key) = self.key.as_ref()?;
        if *in_player {
            let get = |side: TeamSide| -> String {
                serde_json::to_value(&st.players[side.index()][0])
                    .ok()
                    .and_then(|v| v.get(key).map(|x| x.to_string()))
                    .unwrap_or_default()
            };
            Some([get(TeamSide::Home), get(TeamSide::Away)])
        } else {
            let v = serde_json::to_value(st).ok()?;
            let x = v.get(key)?;
            Some([
                scenario_value(x, TeamSide::Home),
                scenario_value(x, TeamSide::Away),
            ])
        }
    }
}

/// Runs one CPU-vs-CPU match for `seed` and returns its metrics.
pub fn analyze_seed(cfg: &AnalyzeConfig, seed: u64) -> Result<SeedReport, String> {
    let mut snapshot = match cfg.format {
        FormatKind::FiveASide => FixtureSnapshot::sample_five_a_side(seed),
        FormatKind::ElevenASide => FixtureSnapshot::sample_eleven_a_side(seed),
    };
    snapshot.rules.half_duration_ticks = cfg.half_duration_ticks();
    let side_controller = |ap: bool, d: CpuDifficulty| {
        if ap {
            SideController::Human
        } else {
            SideController::Cpu(d)
        }
    };
    snapshot.rules.home_controller = side_controller(cfg.home_autopilot, cfg.home_difficulty);
    snapshot.rules.away_controller = side_controller(cfg.away_autopilot, cfg.away_difficulty);

    let mut sim = MatchSimulation::new(&snapshot).map_err(|e| e.to_string())?;
    let probe = ScenarioProbe::discover(sim.state());
    let top_level_probe = matches!(probe.key, Some((false, _)));

    let mut acc = [SideAcc::default(), SideAcc::default()];
    let mut prev: [Vec<Option<PrevPlayer>>; 2] = [Vec::new(), Vec::new()];
    // GK distance from own goal line per tick (index = tick), for "GK off line at the shot".
    let mut gk_line_hist: Vec<[f32; 2]> = vec![[0.0, 0.0]];
    let mut last_shot_tick: [Option<u32>; 2] = [None, None];
    let mut last_parry_tick: [Option<u32>; 2] = [None, None];
    // Parry being followed to rest: (save tick, opponent score at the save).
    let mut parry_follow: [Option<(u32, u16)>; 2] = [None, None];
    let mut prev_score = sim.state().score;
    let mut prev_gk_owner = [false, false];
    let mut open_ticks_total: u64 = 0;
    let five = matches!(cfg.format, FormatKind::FiveASide);
    // Collisions: per-pair current overlap run length, pairs indexed over the flattened
    // (side * per_side + slot) list.
    let per_side = sim.state().players[0]
        .len()
        .max(sim.state().players[1].len());
    let n_flat = 2 * per_side;
    let mut coll: Vec<CollAcc> = vec![CollAcc::default(); 4];
    let mut pair_run: Vec<u32> = vec![0; n_flat * n_flat];
    // Round 5: depth-aware overlaps; per-pair episode state, and each body's velocity on the
    // previous open-play tick (None after a stoppage) for the closing speed at onset.
    let mut depth = DepthAcc::default();
    let mut pair_ep: Vec<DepthEp> = vec![DepthEp::default(); n_flat * n_flat];
    let mut prev_flat_vel: Vec<Option<(f64, f64)>> = vec![None; n_flat];
    let pair_class = |a: usize, b: usize| -> usize {
        match (a / per_side, b / per_side) {
            (0, 0) => 1,
            (1, 1) => 2,
            _ => COLL_OPP,
        }
    };

    let safety_cap = cfg
        .half_duration_ticks()
        .saturating_mul(5)
        .saturating_add(6_000);
    // Round 4: last open-play ball owner (side, tick), for turnover detection.
    let mut last_owner: Option<(TeamSide, u32)> = None;
    // Round 6: per-side accumulators, per-slot tackle state of the previous tick, per opponent
    // pair contact state, last open-play owner (side index, slot) for receptions, and the phase
    // of the previous tick (restart passes, penalty shots).
    let mut r6 = [R6Side::default(), R6Side::default()];
    let mut tackling_prev: [Vec<bool>; 2] = [Vec::new(), Vec::new()];
    let mut contact_run: Vec<bool> = vec![false; n_flat * n_flat];
    let (mut contact_eps, mut contact_offball) = (0_u64, 0_u64);
    // Loose ball: current open-play stretch with no owner (ticks), the longest, and those >= 10 s.
    let (mut loose_run, mut loose_longest, mut loose_long) = (0_u64, 0_u64, 0_u64);
    let mut last_owner_slot: Option<(usize, usize)> = None;
    let mut prev_open = false;
    let mut prev_pen: Option<TeamSide> = None;
    let pitch_w = sim.state().format.pitch_width_mm as f64 / 1_000.0;
    let goal_w = sim.state().format.goal_width_mm as f64 / 1_000.0;
    let is_tackling = |p: &PlayerState| {
        matches!(
            p.action,
            PlayerActionState::Tackling { .. } | PlayerActionState::Sliding { .. }
        )
    };
    while !sim.is_finished() && sim.state().tick < safety_cap {
        // Auto-piloted human sides get the side-effect-free CPU suggestion for the current state
        // (computed outside `tick`, as `suggest_cpu_input` requires); CPU sides ignore the frame.
        let input_for = |side: TeamSide, ap: bool, d: CpuDifficulty| {
            if ap {
                psfc_sim::ai::suggest_cpu_input(sim.state(), side, d)
            } else {
                InputFrame::IDLE
            }
        };
        let inputs = [
            input_for(TeamSide::Home, cfg.home_autopilot, cfg.home_difficulty),
            input_for(TeamSide::Away, cfg.away_autopilot, cfg.away_difficulty),
        ];
        sim.tick(&inputs);
        let events = sim.drain_events();
        let st = sim.state();
        let open = matches!(st.phase, MatchPhase::OpenPlay);
        if open && st.ball.owner.is_none() {
            loose_run += 1;
        } else if loose_run > 0 {
            loose_longest = loose_longest.max(loose_run);
            loose_long += u64::from(loose_run >= 600);
            loose_run = 0;
        }
        let swapped = st.second_half_swapped();
        // Round 6: phase of the previous tick (a set piece or kick-off is taken on the tick the
        // phase turns OpenPlay, so a pass launched with `!was_open` is a restart delivery).
        let was_open = std::mem::replace(&mut prev_open, open);
        let pen_taker = std::mem::replace(
            &mut prev_pen,
            match st.phase {
                MatchPhase::SetPiece {
                    kind: psfc_sim::RestartKind::PenaltyKick,
                    team,
                    ..
                } => Some(team),
                _ => None,
            },
        );

        // GK line distance (all ticks, so shots during any phase can be looked up).
        let mut gk_row = [0.0_f32; 2];
        for side in [TeamSide::Home, TeamSide::Away] {
            let gk = &st.players[side.index()][0];
            let (_, _, depth) = box_flags(st, side, v2(gk.pos));
            gk_row[side.index()] = depth as f32;
        }
        gk_line_hist.push(gk_row);

        // Round 5: dive lifecycle, sampled on every tick (incl. the GoalScored celebration).
        let goal_scored = matches!(st.phase, MatchPhase::GoalScored { .. });
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            for (slot, p) in st.players[s].iter().enumerate() {
                let live_near = open
                    && st.ball.owner.map(|(os, oi)| (os.index(), oi)) != Some((s, slot))
                    && p.pos.dist(st.ball.pos.xy()).to_milli() <= LIVE_BALL_RANGE_MM;
                dive_step(&mut acc[s], slot, p, st.tick, goal_scored, live_near);
            }
        }

        // Steering authority: the human-controlled player in contact (autopilot sides only).
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let human_side = if s == 0 { cfg.home_autopilot } else { cfg.away_autopilot };
            if !human_side {
                continue;
            }
            let a = &mut acc[s];
            if a.hc_stumble_start.len() != st.players[s].len() {
                a.hc_stumble_start = vec![None; st.players[s].len()];
            }
            let ctrl = st.controlled_idx[s];
            for (slot, p) in st.players[s].iter().enumerate() {
                let stumbling = open && human_stumbling(p);
                match (a.hc_stumble_start[slot], stumbling) {
                    (None, true) if slot == ctrl => {
                        a.hc_stumble_start[slot] = Some(st.tick);
                        a.hc_stumbles += 1;
                        a.hc_contact_stumbles += u64::from(p.contact_stumble_ticks > 0);
                    }
                    (Some(t0), false) => {
                        a.hc_stumble_len.add(f64::from(st.tick.saturating_sub(t0)));
                        a.hc_stumble_start[slot] = None;
                    }
                    _ => {}
                }
            }
            let Some(p) = st.players[s].get(ctrl) else {
                continue;
            };
            if !open || p.sent_off || ctrl == 0 {
                continue;
            }
            let pos = v2(p.pos);
            let in_contact = st.players[side.opponent().index()]
                .iter()
                .any(|o| !o.sent_off && dist(pos, v2(o.pos)) < HUMAN_CONTACT_M);
            if !in_contact {
                continue;
            }
            a.hc_contact_ticks += 1;
            let dbg = p.steer_debug;
            let cmd = v2(dbg.pre_contact);
            let cmd_sp = (cmd.0 * cmd.0 + cmd.1 * cmd.1).sqrt();
            if dbg.tick != st.tick || cmd_sp < HUMAN_CMD_MIN_MPS {
                continue;
            }
            let vel = v2(p.vel);
            let dot = cmd.0 * vel.0 + cmd.1 * vel.1;
            let cross = cmd.0 * vel.1 - cmd.1 * vel.0;
            let sp = (vel.0 * vel.0 + vel.1 * vel.1).sqrt();
            let deg = if sp > 1e-6 { cross.atan2(dot).abs().to_degrees() } else { 0.0 };
            a.hc_dev.push(deg as f32);
            a.hc_fwd_keep.add(dot / (cmd_sp * cmd_sp));
            if dot < 0.0 {
                a.hc_reversals += 1;
            }
        }

        for ev in &events {
            let s = ev.team.index();
            match ev.event_type {
                MatchEventType::Shot => last_shot_tick[s] = Some(ev.tick),
                MatchEventType::Offside => acc[s].offsides += 1,
                MatchEventType::Pass => {
                    let a = &mut acc[s];
                    a.pending_pass = a
                        .last_carrier
                        .filter(|&(_, t, _)| {
                            ev.tick.saturating_sub(t) <= PASS_CARRIER_LOOKBACK_TICKS
                        })
                        .map(|(ci, _, mask)| (ci, mask));
                }
                MatchEventType::Save => {
                    if ev.detail.contains("catches") {
                        acc[s].gk_catches += 1;
                    } else if ev.detail.contains("tips") {
                        acc[s].gk_tips += 1;
                        last_parry_tick[s] = Some(ev.tick);
                    } else {
                        acc[s].gk_parries += 1;
                        last_parry_tick[s] = Some(ev.tick);
                        parry_follow[s] = Some((ev.tick, st.score[ev.team.opponent().index()]));
                    }
                }
                _ => {}
            }
        }

        // ---------------- Round 6: event-driven metrics (every phase) ----------------
        for ev in &events {
            let s = ev.team.index();
            let o = 1 - s;
            let slot = ev
                .footballer_id
                .as_ref()
                .and_then(|id| st.players[s].iter().position(|p| &p.footballer_id == id));
            if matches!(ev.event_type, MatchEventType::Pass | MatchEventType::Shot) {
                // The kicker played the ball: that ends the opponent's tracked pass (lost to this
                // side) and this side's own (completed first time, unless he is its passer).
                r6_end_pass(&mut r6, o, PassEnd::Intercepted);
                let own = if r6[s].ptrack.is_some_and(|t| Some(t.passer) != slot) {
                    PassEnd::Completed
                } else {
                    PassEnd::Incomplete
                };
                r6_end_pass(&mut r6, s, own);
            }
            match ev.event_type {
                MatchEventType::Pass => {
                    let pf = st.ball.pass_in_flight.as_ref().filter(|pf| {
                        pf.team == ev.team && pf.launched_tick == ev.tick && Some(pf.passer_idx) == slot
                    });
                    match (pf, slot) {
                        // Only clearances launch without a pass in flight.
                        _ if st.ball.pass_in_flight.is_none() => r6[s].clearances += 1,
                        (Some(_), _) if !was_open => r6[s].restart_passes += 1,
                        (Some(pf), Some(k)) => {
                            let sign = ev.team.attack_sign(swapped) as f64;
                            let from = v2(st.players[s][k].pos);
                            let to = v2(pf.target_pos);
                            let (dx, dy) = ((to.0 - from.0) * sign, to.1 - from.1);
                            let kind = match st.players[s][k].recent_kick_kind {
                                2 => 1,
                                3 => 2,
                                _ => 0,
                            };
                            let switch = dy.abs() >= SWITCH_WIDTH_FRAC * pitch_w;
                            let forward =
                                dx > 0.0 && dy.abs().atan2(dx).to_degrees() < FORWARD_MAX_DEG;
                            let a = &mut r6[s];
                            a.pass_att[kind] += 1;
                            a.switch_att += u64::from(switch);
                            a.forward += u64::from(forward);
                            a.pass_len.add(dx.hypot(dy));
                            a.ptrack = Some(PassTrack {
                                passer: k,
                                kind,
                                switch,
                            });
                        }
                        _ => {}
                    }
                }
                MatchEventType::Shot => {
                    let origin = if st.ball.shot_launched_tick == ev.tick {
                        v2(st.ball.shot_origin)
                    } else if let Some(k) = slot {
                        v2(st.players[s][k].pos)
                    } else {
                        (ev.pos_mm.0 as f64 / 1_000.0, ev.pos_mm.1 as f64 / 1_000.0)
                    };
                    // Depth from the attacked goal line = the defending side's own goal line.
                    let (_, inbox, depth) = box_flags(st, ev.team.opponent(), origin);
                    let a = &mut r6[s];
                    a.shots += 1;
                    a.shot_dist.add(depth.hypot(origin.1));
                    a.outside_box += u64::from(!inbox);
                    a.xg += if pen_taker == Some(ev.team) {
                        a.penalties_taken += 1;
                        PENALTY_XG
                    } else {
                        xg_open_play(depth, origin.1, goal_w)
                    };
                    if let Some(w) = &mut a.high_win {
                        if ev.tick.saturating_sub(w.0) <= PUNISH_WINDOW_TICKS {
                            w.1 = true;
                            a.shots_after_high += 1;
                        }
                    }
                }
                MatchEventType::Tackle => {
                    r6[s].tackles_won += 1;
                    // A won tackle without a tackle action (the AI's step-in claim) is an attempt too.
                    let in_action = slot.is_some_and(|k| {
                        is_tackling(&st.players[s][k])
                            || tackling_prev[s].get(k).copied().unwrap_or(false)
                    });
                    r6[s].tackle_attempts += u64::from(!in_action);
                }
                MatchEventType::Interception => r6[s].interception_events += 1,
                MatchEventType::Foul => {
                    r6[s].fouls += 1;
                    *r6[s].foul_kinds.entry(foul_kind(ev)).or_insert(0) += 1;
                }
                MatchEventType::YellowCard => r6[s].yellows += 1,
                MatchEventType::RedCard => r6[s].reds += 1,
                MatchEventType::BlueCard => r6[s].blues += 1,
                MatchEventType::KeeperEightSeconds => r6[s].keeper_8s += 1,
                MatchEventType::PenaltyKick => {
                    r6[s].pens_awarded += 1;
                    r6[o].pens_conceded += 1;
                }
                MatchEventType::Advantage => r6[s].advantages += 1,
                _ => {}
            }
        }
        for s in 0..2 {
            // Tackle attempts: onsets of a tackle or slide action in open play.
            let ps = &st.players[s];
            if tackling_prev[s].len() != ps.len() {
                tackling_prev[s] = vec![false; ps.len()];
            }
            for (i, p) in ps.iter().enumerate() {
                let t = is_tackling(p);
                r6[s].tackle_attempts += u64::from(open && t && !tackling_prev[s][i]);
                tackling_prev[s][i] = t;
            }
            // Keeper ball-in-hands holds (any phase).
            let side = if s == 0 { TeamSide::Home } else { TeamSide::Away };
            if st.ball.owner == Some((side, 0)) && st.ball.gk_hold_ticks > 0 {
                r6[s].hold_run += 1;
            } else {
                r6[s].close_hold();
            }
        }
        // Tracked passes end at a stoppage (incomplete) or at the next owner.
        if !open {
            for s in 0..2 {
                r6_end_pass(&mut r6, s, PassEnd::Incomplete);
            }
        } else if let Some((os, oi)) = st.ball.owner {
            for s in 0..2 {
                if let Some(t) = r6[s].ptrack {
                    let end = if os.index() != s {
                        PassEnd::Intercepted
                    } else if oi != t.passer {
                        PassEnd::Completed
                    } else {
                        PassEnd::Incomplete
                    };
                    r6_end_pass(&mut r6, s, end);
                }
            }
        }

        // Goals conceded with GK position at the shot.
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let scored = st.score[s].saturating_sub(prev_score[s]);
            for _ in 0..scored {
                let a = &mut r6[s];
                if let Some(w) = &mut a.high_win {
                    if st.tick.saturating_sub(w.0) <= PUNISH_WINDOW_TICKS {
                        w.2 = true;
                        a.goals_after_high += 1;
                    }
                }
                let conceding = side.opponent().index();
                acc[conceding].goals_conceded += 1;
                if last_parry_tick[conceding]
                    .is_some_and(|t| st.tick.saturating_sub(t) <= REBOUND_GOAL_TICKS)
                {
                    acc[conceding].rebound_goals += 1;
                }
                let shot_tick = last_shot_tick[s]
                    .filter(|&t| st.tick.saturating_sub(t) <= GOAL_SHOT_LOOKBACK_TICKS);
                match shot_tick {
                    Some(t) => {
                        let d = gk_line_hist
                            .get(t as usize)
                            .map_or(0.0, |r| f64::from(r[conceding]));
                        acc[conceding].gk_line_dist_at_conceded_shot.add(d);
                        if d > GK_OFF_LINE_GOAL_M {
                            acc[conceding].goals_conceded_gk_off_line += 1;
                        }
                    }
                    None => acc[conceding].goals_conceded_no_shot += 1,
                }
            }
        }
        // Parry landing zone: where each followed parry comes to rest (or is first played).
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let Some((t0, opp_score)) = parry_follow[s] else {
                continue;
            };
            if st.tick <= t0 {
                continue;
            }
            let conceded = st.score[side.opponent().index()] > opp_score;
            let ball = v2(st.ball.pos.xy());
            let speed = v2(st.ball.vel.xy());
            let speed = (speed.0 * speed.0 + speed.1 * speed.1).sqrt();
            let touched_since = st.ball.last_touch_player != Some((side, 0));
            let done = conceded
                || !open
                || st.ball.owner.is_some()
                || touched_since
                || speed < PARRY_REST_SPEED_MPS
                || st.tick.saturating_sub(t0) >= PARRY_FOLLOW_TICKS;
            if done {
                let (_, _, depth) = box_flags(st, side, ball);
                let goal_hw = st.format.goal_width_mm as f64 / 2_000.0;
                let central = conceded || (open && depth <= PARRY_CHANNEL_DEPTH_M && ball.1.abs() <= goal_hw);
                acc[s].parry_tracked += 1;
                acc[s].parry_central += u64::from(central);
                parry_follow[s] = None;
            }
        }
        prev_score = st.score;

        // Scenario sampling (top-level probes are serialized only once per 30 ticks: that path
        // serializes the whole state).
        if probe.key.is_some() && (!top_level_probe || st.tick % 30 == 0) {
            if let Some(vals) = probe.sample(st) {
                for (s, val) in vals.into_iter().enumerate() {
                    let a = &mut acc[s];
                    *a.gk_scenario_ticks.entry(val.clone()).or_insert(0) +=
                        if top_level_probe { 30 } else { 1 };
                    if open && a.gk_scenario_prev.as_ref().is_some_and(|p| *p != val) {
                        a.gk_scenario_switches += 1;
                    }
                    a.gk_scenario_prev = Some(val);
                }
            }
        }

        // Round 6: a punishing-error window closes after 10 s or at a stoppage (the goal tick
        // itself was counted above).
        for a in &mut r6 {
            if a
                .high_win
                .is_some_and(|w| !open || st.tick.saturating_sub(w.0) > PUNISH_WINDOW_TICKS)
            {
                a.close_high_window();
            }
        }

        if !open {
            // Round 6: a stoppage drops open closing-down episodes and contact episodes.
            for a in &mut r6 {
                a.close_ep = None;
            }
            last_owner_slot = None;
            contact_run.iter_mut().for_each(|c| *c = false);
            for side in [TeamSide::Home, TeamSide::Away] {
                let a = &mut acc[side.index()];
                a.gk_prev_in6 = None;
                if a.gk_excursion_len > 0 {
                    close_excursion(a);
                }
                prev[side.index()].iter_mut().for_each(|p| *p = None);
                // Round 4: a stoppage ends (censors) a transition episode and any pass or run.
                if let Some(ep) = a.trans_ep.take() {
                    a.trans_shape_excluded += u64::from(!ep.shape_done);
                    a.trans_shape_static_excluded += u64::from(!ep.static_done);
                }
                a.run_state.iter_mut().for_each(|r| *r = 0);
                // A stoppage ends committed runs without counting them as abandoned.
                a.run_prev.iter_mut().for_each(|r| *r = (0, 0));
                // A release pass ended by a stoppage (offside, out of play) is not completed.
                if a.rel_pending.take().is_some() {
                    a.rel_passes += 1;
                }
                a.prev_pass_to = None;
                a.last_carrier = None;
                a.pending_pass = None;
            }
            last_owner = None;
            prev_gk_owner = [false, false];
            for a in 0..n_flat {
                for b in (a + 1)..n_flat {
                    let run = std::mem::take(&mut pair_run[a * n_flat + b]);
                    if run > 0 {
                        coll[COLL_ANY].close_run(run);
                        coll[pair_class(a, b)].close_run(run);
                    }
                    depth.close(std::mem::take(&mut pair_ep[a * n_flat + b]), run);
                }
            }
            prev_flat_vel.iter_mut().for_each(|v| *v = None);
            continue;
        }
        open_ticks_total += 1;

        let ball = (f(st.ball.pos.x), f(st.ball.pos.y));
        let poss_team = st.ball.owner.map(|(s, _)| s).or(st.ball.last_touch_team);
        let carrier = st.ball.owner;

        // ---------------- Round 4: turnovers and defensive transition ----------------
        if let Some((os, oi)) = carrier {
            if let Some((ls, lt)) = last_owner {
                if ls != os && st.tick.saturating_sub(lt) <= TURNOVER_GAP_TICKS {
                    let a = &mut acc[ls.index()];
                    a.trans_count += 1;
                    // The losing side has no active episode: it would have ended when it regained.
                    a.trans_ep = Some(TransEp {
                        t0: st.tick,
                        shape_done: false,
                        static_done: false,
                    });
                    // Round 6: a turnover won in the opponent's half opens a punishing window.
                    let sign_o = os.attack_sign(swapped) as f64;
                    if f(st.players[os.index()][oi].pos.x) * sign_o > 0.0 {
                        let w = &mut r6[os.index()];
                        w.close_high_window();
                        w.high_to += 1;
                        w.high_win = Some((st.tick, false, false));
                    }
                }
            }
            last_owner = Some((os, st.tick));
            // Completed pass: a teammate of the passer becomes the owner; any other owner
            // (opponent, or the passer himself) ends the pass uncompleted.
            for side in [TeamSide::Home, TeamSide::Away] {
                let a = &mut acc[side.index()];
                if let Some((passer, mask)) = a.pending_pass.take() {
                    if os == side && oi != passer {
                        a.passes_completed += 1;
                        a.passes_open += u64::from(mask & (1 << oi) != 0);
                    }
                }
            }
        }
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let a = &mut acc[s];
            let Some(mut ep) = a.trans_ep else {
                continue;
            };
            let e = st.tick.saturating_sub(ep.t0);
            if carrier.is_some_and(|(cs, _)| cs == side) {
                // Regained before the episode horizon.
                if e <= TRANS_COUNTERPRESS_TICKS {
                    a.trans_counterpress += 1;
                }
                a.trans_shape_excluded += u64::from(!ep.shape_done);
                a.trans_shape_static_excluded += u64::from(!ep.static_done);
                a.trans_ep = None;
                continue;
            }
            let sign = side.attack_sign(swapped) as f64;
            let players = &st.players[s];
            let outfield: Vec<usize> = (1..players.len())
                .filter(|&i| !players[i].sent_off)
                .collect();
            let n = outfield.len();
            let ahead = |i: usize| (f(players[i].pos.x) - ball.0) * sign;
            let secs = f64::from(e) / f64::from(TICKS_PER_SECOND);
            if n > 0 && (!ep.shape_done || !ep.static_done) {
                let (mut ok_dyn, mut ok_static) = (0_usize, 0_usize);
                for &i in &outfield {
                    let pos = v2(players[i].pos);
                    let gs = ahead(i) < 0.0;
                    if !ep.shape_done
                        && (gs
                            || dist(pos, v2(psfc_sim::ai::defensive_shape_anchor(st, side, i)))
                                <= TRANS_SHAPE_RADIUS_M)
                    {
                        ok_dyn += 1;
                    }
                    if !ep.static_done
                        && (gs
                            || dist(
                                pos,
                                v2(psfc_sim::ai::world_anchor_for_player(st, side, i, Fp::ZERO)),
                            ) <= TRANS_SHAPE_RADIUS_M)
                    {
                        ok_static += 1;
                    }
                }
                if !ep.shape_done && ok_dyn * 5 >= n * 4 {
                    a.trans_shape.add(secs);
                    a.trans_shape_at_t0 += u64::from(e == 0);
                    ep.shape_done = true;
                }
                if !ep.static_done && ok_static * 5 >= n * 4 {
                    a.trans_shape_static.add(secs);
                    ep.static_done = true;
                }
            }
            if n > 0 && (e == 3 * TICKS_PER_SECOND || e == 6 * TICKS_PER_SECOND) {
                let behind = outfield.iter().filter(|&&i| ahead(i) < 0.0).count() as f64 / n as f64;
                if e == 3 * TICKS_PER_SECOND {
                    a.trans_behind3.add(behind);
                } else {
                    a.trans_behind6.add(behind);
                    let high = outfield
                        .iter()
                        .filter(|&&i| players[i].role == PlayerRole::Forward && ahead(i) > 0.0)
                        .count();
                    a.trans_fwd_high.add(high as f64);
                }
            }
            if e < TRANS_RECOVERY_TICKS {
                for &i in &outfield {
                    let v = v2(players[i].vel);
                    let sp = (v.0 * v.0 + v.1 * v.1).sqrt();
                    let sprint = u64::from(sp > TRANS_SPRINT_MPS);
                    let sprint7 = u64::from(sp > TRANS_SPRINT7_MPS);
                    match players[i].role {
                        PlayerRole::Forward => {
                            a.trans_fwd_speed.add(sp);
                            a.trans_fwd_sprint += sprint;
                            a.trans_fwd_sprint7 += sprint7;
                        }
                        PlayerRole::Midfielder => {
                            a.trans_mid_speed.add(sp);
                            a.trans_mid_sprint += sprint;
                            a.trans_mid_sprint7 += sprint7;
                        }
                        _ => {}
                    }
                }
            }
            if e >= TRANS_CAP_TICKS {
                let cap = f64::from(TRANS_CAP_TICKS) / f64::from(TICKS_PER_SECOND);
                if !ep.shape_done {
                    a.trans_shape.add(cap);
                    a.trans_shape_capped += 1;
                }
                if !ep.static_done {
                    a.trans_shape_static.add(cap);
                    a.trans_shape_static_capped += 1;
                }
                a.trans_ep = None;
            } else {
                a.trans_ep = Some(ep);
            }
        }

        // ---------------- Round 6: closing down and pressure on the carrier ----------------
        if let Some((os, oi)) = carrier {
            let o = os.index();
            let d = 1 - o;
            // Possession moved on from an open episode's carrier before anyone closed him down.
            for (dd, a) in r6.iter_mut().enumerate() {
                if a.close_ep.is_some_and(|(_, ci)| 1 - dd != o || ci != oi) {
                    a.close_unpressed += 1;
                    a.close_ep = None;
                }
            }
            let new_reception = last_owner_slot != Some((o, oi));
            last_owner_slot = Some((o, oi));
            if oi != 0 {
                let cpos = v2(st.players[o][oi].pos);
                // Any on-pitch player of the defending side, the keeper included.
                let pressed = st.players[d]
                    .iter()
                    .any(|p| !p.sent_off && dist(v2(p.pos), cpos) <= PRESS_RADIUS_M);
                let a = &mut r6[d];
                a.opp_carrier_ticks += 1;
                a.pressured_ticks += u64::from(pressed);
                if new_reception {
                    a.receptions += 1;
                    a.close_ep = Some((st.tick, oi));
                }
                if let Some((t0, _)) = a.close_ep {
                    if pressed {
                        a.close_times.push(
                            (f64::from(st.tick.saturating_sub(t0)) / f64::from(TICKS_PER_SECOND))
                                as f32,
                        );
                        a.close_ep = None;
                    }
                }
            }
        }

        // ---------------- Round 4: attacking support ----------------
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let sign = side.attack_sign(swapped) as f64;
            let opp = side.opponent();
            let players = &st.players[s];
            let a = &mut acc[s];
            if a.run_state.len() != players.len() {
                a.run_state = vec![0; players.len()];
            }
            let own_carrier = carrier.filter(|&(cs, _)| cs == side).map(|(_, ci)| ci);
            // Run abandon (round 4): a committed run (sim run role) that ends, or is replaced,
            // within RUN_ABANDON_TICKS of its start while the opponent does not own the ball and
            // the runner neither owns the ball nor is the receiver of our pass in flight.
            {
                let mems = st.ai_memory.borrow();
                let m = &mems[s];
                if a.run_prev.len() != players.len() {
                    a.run_prev = vec![(0, 0); players.len()];
                }
                // A loose ball with no pass of ours in flight counts as possession lost.
                let opp_owns = carrier.is_some_and(|(cs, _)| cs != side)
                    || (carrier.is_none() && st.ball.pass_in_flight.as_ref().is_none_or(|pf| pf.team != side));
                let pass_to = st.ball.pass_in_flight.as_ref().filter(|pf| pf.team == side).map(|pf| pf.intended_receiver_idx);
                for j in 0..players.len() {
                    let now = (m.run_role.get(j).copied().unwrap_or(0), m.run_since.get(j).copied().unwrap_or(0));
                    let (prole, psince) = a.run_prev[j];
                    if prole != 0 && now != (prole, psince) {
                        let age = st.tick.wrapping_add(1).wrapping_sub(psince);
                        let received = own_carrier == Some(j) || pass_to == Some(j);
                        if age < RUN_ABANDON_TICKS && !opp_owns && !received {
                            a.sup_run_abandon += 1;
                        }
                    }
                    a.run_prev[j] = now;
                }
            }
            let pass_to = st.ball.pass_in_flight.as_ref().filter(|pf| pf.team == side).map(|pf| pf.intended_receiver_idx);
            // Releases (work area 3): a CPU pass decision selecting a committed runner, or a pass
            // launched toward a penetrate / called runner that no CPU release preceded.
            {
                let mems = st.ai_memory.borrow();
                let m = &mems[s];
                if m.run_release != 0 && m.run_release_tick != a.rel_last_stamp {
                    a.rel_last_stamp = m.run_release_tick;
                    a.rel_last_cpu = Some((m.run_release as usize, st.tick));
                    a.sup_releases += 1;
                }
                if let Some(pf) = st.ball.pass_in_flight.as_ref().filter(|pf| pf.team == side && a.prev_pass_to != Some(pf.intended_receiver_idx)) {
                    let r = pf.intended_receiver_idx;
                    let role = m.run_role.get(r).copied().unwrap_or(0);
                    let cpu_released = a.rel_last_cpu.is_some_and(|(ri, t)| ri == r && st.tick.saturating_sub(t) <= 60);
                    // A ground or through pass (recent_kick_kind 1 / 2): a lofted switch that
                    // happens to find a committed runner does not release a held run.
                    let kind = players.get(pf.passer_idx).map_or(0, |k| k.recent_kick_kind);
                    if cpu_released || ((role == 1 || role == 5) && (kind == 1 || kind == 2)) {
                        if !cpu_released {
                            a.sup_releases += 1;
                        }
                        a.rel_pending = Some(r);
                    }
                }
            }
            if let Some(r) = a.rel_pending {
                if let Some((cs, ci)) = carrier {
                    a.rel_passes += 1;
                    a.rel_completed += u64::from(cs == side && ci == r);
                    a.rel_pending = None;
                }
            }
            // Runs in behind: while this side owns the ball (any player, GK included), and while
            // our pass is in flight for its intended receiver, whose reception tick also counts.
            match (own_carrier.is_some() || pass_to.is_some(), second_last_proj(st, opp, sign)) {
                (true, Some(line)) => {
                    for (j, p) in players.iter().enumerate() {
                        if j == 0 || p.sent_off {
                            a.run_state[j] = 0;
                            continue;
                        }
                        if own_carrier.is_none() && pass_to != Some(j) {
                            continue;
                        }
                        let proj = f(p.pos.x) * sign;
                        let v = v2(p.vel);
                        let sp = (v.0 * v.0 + v.1 * v.1).sqrt();
                        if own_carrier == Some(j) {
                            // Reception tick of the pass he was running onto.
                            if a.prev_pass_to == Some(j) && a.run_state[j] == 1 && proj > line && sp > RUN_BEHIND_MPS {
                                a.sup_runs += 1;
                            }
                            a.run_state[j] = 0;
                            continue;
                        }
                        match a.run_state[j] {
                            0 if proj <= line => a.run_state[j] = 1,
                            1 if proj > line => {
                                if sp > RUN_BEHIND_MPS {
                                    a.sup_runs += 1;
                                }
                                a.run_state[j] = 2;
                            }
                            2 if proj < line - RUN_REARM_M => a.run_state[j] = 1,
                            _ => {}
                        }
                    }
                }
                _ => a.run_state.iter_mut().for_each(|r| *r = 0),
            }
            a.prev_pass_to = pass_to;
            let Some(ci) = own_carrier.filter(|&ci| ci != 0) else {
                continue;
            };
            let cpos = v2(players[ci].pos);
            let mut mask = 0_u32;
            let mut n_open = 0_u32;
            let mut n_fwd = 0_u32;
            let mut nearest = f64::INFINITY;
            for (j, p) in players.iter().enumerate() {
                if j == ci || p.sent_off {
                    continue;
                }
                let q = v2(p.pos);
                if !lane_open(st, opp, cpos, q) || offside_position(st, side, j, sign) {
                    continue;
                }
                mask |= 1 << j;
                let d = dist(cpos, q);
                if j == 0 || !(SUPPORT_MIN_M..=SUPPORT_MAX_M).contains(&d) {
                    continue;
                }
                n_open += 1;
                nearest = nearest.min(d);
                if (q.0 - cpos.0) * sign >= FORWARD_OPTION_M {
                    n_fwd += 1;
                }
            }
            a.sup_ticks += 1;
            a.sup_open.push(n_open as f32);
            a.sup_le1 += u64::from(n_open <= 1);
            a.sup_fwd.add(f64::from(n_fwd));
            if n_open > 0 {
                a.sup_nearest.add(nearest);
            }
            a.last_carrier = Some((ci, st.tick, mask));
            let near: Vec<(f64, f64)> = players
                .iter()
                .enumerate()
                .filter(|&(j, p)| j != 0 && j != ci && !p.sent_off)
                .map(|(_, p)| v2(p.pos))
                .filter(|&q| dist(q, cpos) <= CLUSTER_CARRIER_M)
                .collect();
            let clustered = (0..near.len())
                .any(|x| ((x + 1)..near.len()).any(|y| dist(near[x], near[y]) <= CLUSTER_PAIR_M));
            a.sup_cluster += u64::from(clustered);
            let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            for p in players.iter().skip(1).filter(|p| !p.sent_off) {
                let q = v2(p.pos);
                x0 = x0.min(q.0);
                x1 = x1.max(q.0);
                y0 = y0.min(q.1);
                y1 = y1.max(q.1);
            }
            a.sup_width.add(y1 - y0);
            a.sup_depth.add(x1 - x0);
        }

        // ---------------- Collisions (all on-pitch pairs) ----------------
        {
            let pos_of = |k: usize| -> Option<(f64, f64)> {
                let p = st.players[k / per_side].get(k % per_side)?;
                (!p.sent_off).then(|| v2(p.pos))
            };
            let vel_of = |k: usize| -> (f64, f64) {
                st.players[k / per_side]
                    .get(k % per_side)
                    .map_or((0.0, 0.0), |p| v2(p.vel))
            };
            let carrier_flat = carrier.map(|(cs, ci)| cs.index() * per_side + ci);
            // Round 5: open jostle partner as a flat index (`side * per_side + slot`, the sim's
            // frame id, since per_side == the avoidance frame stride).
            let jostle_of = |k: usize| -> Option<(usize, u8)> {
                let p = st.players[k / per_side].get(k % per_side)?;
                let open = psfc_sim::avoidance::JOSTLE_MAX_TICKS
                    + psfc_sim::avoidance::JOSTLE_COOLDOWN_TICKS;
                (p.jostle_partner > 0 && p.jostle_ticks < open)
                    .then(|| (usize::from(p.jostle_partner) - 1, p.jostle_ticks))
            };
            let mut tick_hit = [false; 4];
            let mut tick_deep = [false; 4];
            let (mut tick_gt5, mut tick_gt10) = (false, false);
            let (mut tick_c5, mut tick_c10) = (false, false);
            let (mut tick_r5, mut tick_r10) = (false, false);
            for a in 0..n_flat {
                let pa = pos_of(a);
                for b in (a + 1)..n_flat {
                    let idx = a * n_flat + b;
                    let cls = pair_class(a, b);
                    let pair = pa.zip(pos_of(b));
                    let d = pair.map_or(f64::INFINITY, |(x, y)| {
                        ((x.0 - y.0).powi(2) + (x.1 - y.1).powi(2)).sqrt()
                    });
                    // Round 6: opponent-pair contact episodes, counted on their first tick.
                    if cls == COLL_OPP {
                        let touching = d < CONTACT_M;
                        if touching && !contact_run[idx] {
                            contact_eps += 1;
                            let (sa, sb) = (a / per_side, b / per_side);
                            match carrier_flat {
                                Some(c) if c == a => r6[sa].contact_carrier += 1,
                                Some(c) if c == b => r6[sb].contact_carrier += 1,
                                _ => contact_offball += 1,
                            }
                            // Initiator: the body closing faster along the centre line (the
                            // previous tick's velocities when that tick was open play).
                            let (x, y) = pair.unwrap_or_default();
                            let (ux, uy) = if d > 1e-9 {
                                ((y.0 - x.0) / d, (y.1 - x.1) / d)
                            } else {
                                (0.0, 0.0)
                            };
                            let va = prev_flat_vel[a].unwrap_or_else(|| vel_of(a));
                            let vb = prev_flat_vel[b].unwrap_or_else(|| vel_of(b));
                            let (ca, cb) = (va.0 * ux + va.1 * uy, -(vb.0 * ux + vb.1 * uy));
                            r6[if ca >= cb { sa } else { sb }].contact_initiated += 1;
                            for (k, sk) in [(a, sa), (b, sb)] {
                                if st.controlled_idx[sk] == k % per_side {
                                    r6[sk].contact_controlled += 1;
                                }
                            }
                        }
                        contact_run[idx] = touching;
                    }
                    let jostle = match (jostle_of(a), jostle_of(b)) {
                        (Some((pa_, ta)), Some((pb_, tb))) if pa_ == b && pb_ == a => {
                            Some(ta.max(tb))
                        }
                        _ => None,
                    };
                    let rest_m = jostle.map_or(OVERLAP_DIST_M, |t| {
                        psfc_sim::avoidance::jostle_pair_dist_mm(t) as f64 / 1000.0
                    });
                    depth.jostle_pair_ticks += u64::from(jostle.is_some() && d < OVERLAP_DIST_M);
                    if d < rest_m {
                        let depth_m = rest_m - d;
                        let with_carrier = carrier_flat.is_some_and(|c| c == a || c == b);
                        depth.depth_cm.add(depth_m * 100.0);
                        depth.depth_max_cm = depth.depth_max_cm.max(depth_m * 100.0);
                        tick_gt5 |= depth_m > DEPTH_GT5_M;
                        tick_gt10 |= depth_m > DEPTH_GT10_M;
                        tick_c5 |= with_carrier && depth_m > DEPTH_GT5_M;
                        tick_c10 |= with_carrier && depth_m > DEPTH_GT10_M;
                        let ep = &mut pair_ep[idx];
                        if pair_run[idx] == 0 {
                            // Closing speed at onset: approach velocities of the tick before
                            // (this tick's if none) along the current centre line, > 0 closing.
                            let (x, y) = pair.unwrap_or_default();
                            let restart = prev_flat_vel[a].is_none() || prev_flat_vel[b].is_none();
                            let va = prev_flat_vel[a].unwrap_or_else(|| vel_of(a));
                            let vb = prev_flat_vel[b].unwrap_or_else(|| vel_of(b));
                            let (ux, uy) = if d > 1e-9 {
                                ((y.0 - x.0) / d, (y.1 - x.1) / d)
                            } else {
                                (0.0, 0.0)
                            };
                            let closing = (va.0 - vb.0) * ux + (va.1 - vb.1) * uy;
                            *ep = DepthEp {
                                onset_speed: closing,
                                max_depth: 0.0,
                                carrier: false,
                                restart,
                            };
                            if restart {
                                depth.restart_eps += 1;
                            } else {
                                depth.onset_speed.add(closing);
                            }
                        }
                        ep.max_depth = ep.max_depth.max(depth_m);
                        ep.carrier |= with_carrier;
                        tick_r5 |= !ep.restart && depth_m > DEPTH_GT5_M;
                        tick_r10 |= !ep.restart && depth_m > DEPTH_GT10_M;
                        for c in [COLL_ANY, cls] {
                            let ca = &mut coll[c];
                            if pair_run[idx] == 0 {
                                ca.events += 1;
                            }
                            ca.depth.add(depth_m);
                            ca.depth_max = ca.depth_max.max(depth_m);
                            tick_hit[c] = true;
                            tick_deep[c] |= depth_m > DEEP_OVERLAP_M;
                        }
                        pair_run[idx] += 1;
                    } else {
                        let run = std::mem::take(&mut pair_run[idx]);
                        if run > 0 {
                            coll[COLL_ANY].close_run(run);
                            coll[cls].close_run(run);
                        }
                        depth.close(std::mem::take(&mut pair_ep[idx]), run);
                    }
                }
            }
            depth.ticks_gt5 += u64::from(tick_gt5);
            depth.ticks_gt10 += u64::from(tick_gt10);
            depth.carrier_ticks_gt5 += u64::from(tick_c5);
            depth.carrier_ticks_gt10 += u64::from(tick_c10);
            depth.running_ticks_gt5 += u64::from(tick_r5);
            depth.running_ticks_gt10 += u64::from(tick_r10);
            for (k, v) in prev_flat_vel.iter_mut().enumerate() {
                *v = pos_of(k).map(|_| vel_of(k));
            }
            for (c, hit) in tick_hit.iter().enumerate() {
                if *hit {
                    coll[c].ticks += 1;
                }
                if tick_deep[c] {
                    coll[c].deep_ticks += 1;
                }
            }
        }

        // ---------------- Coordination: chasers, engagers, cruise ----------------
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let players = &st.players[s];
            let a = &mut acc[s];
            let dist_ball = |p: &psfc_sim::PlayerState| {
                let q = v2(p.pos);
                ((q.0 - ball.0).powi(2) + (q.1 - ball.1).powi(2)).sqrt()
            };
            if carrier.is_none() {
                a.loose_ticks += 1;
                let chasers = players
                    .iter()
                    .filter(|p| !p.sent_off)
                    .filter(|p| {
                        let d = dist_ball(p);
                        if !(1e-6..=CHASE_RADIUS_M).contains(&d) {
                            return false;
                        }
                        let q = v2(p.pos);
                        let v = v2(p.vel);
                        let closing = (v.0 * (ball.0 - q.0) + v.1 * (ball.1 - q.1)) / d;
                        closing > CHASE_CLOSING_MPS
                    })
                    .count() as u64;
                if chasers >= 2 {
                    a.dual_chaser_ticks += 1;
                }
                a.max_chasers = a.max_chasers.max(chasers);
            }
            if let Some((cs, ci)) = carrier {
                if cs != side {
                    let cpos = v2(st.players[cs.index()][ci].pos);
                    let near = players
                        .iter()
                        .skip(1)
                        .filter(|p| !p.sent_off)
                        .filter(|p| {
                            let q = v2(p.pos);
                            ((q.0 - cpos.0).powi(2) + (q.1 - cpos.1).powi(2)).sqrt()
                                <= ENGAGE_RADIUS_M
                        })
                        .count();
                    if near >= 3 {
                        a.engager3 += 1;
                    }
                }
            }
            // Round 4 (area T): mark steals and end-of-match stamina.
            {
                let outfield_stam: Vec<f64> = players
                    .iter()
                    .skip(1)
                    .filter(|p| !p.sent_off)
                    .map(|p| f64::from(p.stamina_permille))
                    .collect();
                if !outfield_stam.is_empty() {
                    a.stamina_end = Some(outfield_stam.iter().sum::<f64>() / outfield_stam.len() as f64);
                }
                let marks: Vec<u8> = st.ai_memory.borrow()[s].mark_of.clone();
                if let Some((cs, _)) = carrier.filter(|&(cs, _)| cs != side) {
                    let opps = &st.players[cs.index()];
                    let zone = if five { 7.0 } else { 9.0 } * MARK_STEAL_ZONE_X;
                    for (i, p) in players.iter().enumerate().skip(1) {
                        if p.sent_off {
                            continue;
                        }
                        a.mark_def_ticks += 1;
                        let (old, new) = (
                            a.prev_marks.get(i).copied().unwrap_or(u8::MAX),
                            marks.get(i).copied().unwrap_or(u8::MAX),
                        );
                        if old != u8::MAX && new != u8::MAX && old != new {
                            if let Some(o) = opps.get(old as usize).filter(|o| !o.sent_off) {
                                if dist(v2(p.pos), v2(o.pos)) <= zone {
                                    a.mark_steals += 1;
                                }
                            }
                        }
                    }
                }
                a.prev_marks = marks;
            }
            // Cruise compliance: outfielders not carrying, > 8 m from the ball and not among the
            // side's two outfielders closest to the ball.
            let mut ranked: Vec<(f64, usize)> = (1..players.len())
                .filter(|&i| !players[i].sent_off)
                .map(|i| (dist_ball(&players[i]), i))
                .collect();
            ranked.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            for (rank, &(d, i)) in ranked.iter().enumerate() {
                if rank < 2 || d <= CRUISE_BALL_RADIUS_M || carrier == Some((side, i)) {
                    continue;
                }
                let p = &players[i];
                let v = v2(p.vel);
                a.cruise_n += 1;
                if (v.0 * v.0 + v.1 * v.1).sqrt()
                    > CRUISE_FRACTION * approx_top_speed(p.attributes.pace)
                {
                    a.cruise_over += 1;
                }
            }
        }

        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let sign = side.attack_sign(swapped) as f64;
            let players = &st.players[s];
            let a = &mut acc[s];
            a.open_ticks += 1;

            // ---------------- Goalkeeper ----------------
            let gk = &players[0];
            let gpos = v2(gk.pos);
            let (in6, inbox, depth) = box_flags(st, side, gpos);
            if !in6 {
                a.gk_out6 += 1;
            }
            if !inbox {
                a.gk_outbox += 1;
            }
            a.gk_line_dist.add(depth);
            a.gk_line_dist_max = a.gk_line_dist_max.max(depth);
            if a.gk_prev_in6 == Some(true) && !in6 {
                let gv = v2(gk.vel);
                let to_ball = (ball.0 - gpos.0, ball.1 - gpos.1);
                if gv.0 * to_ball.0 + gv.1 * to_ball.1 > 0.0 {
                    a.gk_rush += 1;
                }
            }
            a.gk_prev_in6 = Some(in6);
            if in6 {
                if a.gk_excursion_len > 0 {
                    close_excursion(a);
                }
            } else {
                a.gk_excursion_len += 1;
            }
            let gk_owns = st.ball.owner == Some((side, 0));
            if gk_owns && !prev_gk_owner[s] {
                a.gk_gathers += 1;
            }
            prev_gk_owner[s] = gk_owns;

            // ---------------- Shape ----------------
            let Some(pt) = poss_team else { continue };
            let ph = usize::from(pt != side);
            let outfield: Vec<usize> = (1..players.len())
                .filter(|&i| !players[i].sent_off)
                .collect();
            let pa = &mut a.phase[ph];
            pa.ticks += 1;
            if !outfield.is_empty() {
                // Anchor distance (static formation slot, forward shift 0).
                let mut offs = Vec::with_capacity(players.len());
                for (i, p) in players.iter().enumerate() {
                    if p.sent_off {
                        continue;
                    }
                    let anc = v2(psfc_sim::ai::world_anchor_for_player(st, side, i, Fp::ZERO));
                    let pos = v2(p.pos);
                    let d = ((pos.0 - anc.0).powi(2) + (pos.1 - anc.1).powi(2)).sqrt();
                    pa.anchor_dist[role_index(p.role)].add(d);
                    offs.push((i, pos.0 - anc.0, pos.1 - anc.1));
                }
                // Shape-corrected: remove the outfield block's mean x offset (team pushing up or
                // dropping off as a unit is not counted as losing shape).
                let out_offs: Vec<_> = offs.iter().filter(|o| o.0 != 0).collect();
                let mean_dx =
                    out_offs.iter().map(|o| o.1).sum::<f64>() / out_offs.len().max(1) as f64;
                for o in &out_offs {
                    let d = ((o.1 - mean_dx).powi(2) + o.2.powi(2)).sqrt();
                    pa.anchor_dist_shape[role_index(players[o.0].role)].add(d);
                }

                // Bounding box of outfielders.
                let xs: Vec<f64> = outfield.iter().map(|&i| f(players[i].pos.x)).collect();
                let ys: Vec<f64> = outfield.iter().map(|&i| f(players[i].pos.y)).collect();
                let depth_m = xs.iter().cloned().fold(f64::MIN, f64::max)
                    - xs.iter().cloned().fold(f64::MAX, f64::min);
                let width_m = ys.iter().cloned().fold(f64::MIN, f64::max)
                    - ys.iter().cloned().fold(f64::MAX, f64::min);
                pa.bbox_area.add(depth_m * width_m);
                pa.bbox_depth.add(depth_m);
                pa.bbox_width.add(width_m);
                pa.length.add(depth_m);
                pa.width.add(width_m);
                let n_out = outfield.len() as f64;
                let cx = xs.iter().sum::<f64>() / n_out;
                let cy = ys.iter().sum::<f64>() / n_out;
                pa.stretch.add(
                    xs.iter()
                        .zip(&ys)
                        .map(|(x, y)| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt())
                        .sum::<f64>()
                        / n_out,
                );
                if outfield.len() >= 2 {
                    for k in 0..outfield.len() {
                        let nearest = (0..outfield.len())
                            .filter(|&j| j != k)
                            .map(|j| ((xs[k] - xs[j]).powi(2) + (ys[k] - ys[j]).powi(2)).sqrt())
                            .fold(f64::INFINITY, f64::min);
                        pa.nearest_mate.push(nearest as f32);
                    }
                }

                if ph == 1 {
                    // Defensive line: role Defender; fall back to the two deepest base anchors.
                    let mut line: Vec<usize> = outfield
                        .iter()
                        .copied()
                        .filter(|&i| players[i].role == PlayerRole::Defender)
                        .collect();
                    if line.len() < 2 {
                        let mut by_depth = outfield.clone();
                        by_depth.sort_by_key(|&i| (players[i].base_anchor_permille.0, i));
                        line = by_depth.into_iter().take(2).collect();
                    }
                    if line.len() >= 2 {
                        let lx: Vec<f64> = line.iter().map(|&i| f(players[i].pos.x)).collect();
                        let m = lx.iter().sum::<f64>() / lx.len() as f64;
                        let var = lx.iter().map(|x| (x - m).powi(2)).sum::<f64>() / lx.len() as f64;
                        pa.line_var.add(var);
                        pa.line_std.add(var.sqrt());
                    }
                    // Behind the ball = strictly between ball and own goal along x.
                    let behind = outfield
                        .iter()
                        .filter(|&&i| (f(players[i].pos.x) - ball.0) * sign < 0.0)
                        .count();
                    pa.behind_ball.add(behind as f64 / outfield.len() as f64);
                    // Swarming around the opposing carrier.
                    if let Some((cs, ci)) = carrier {
                        if cs != side {
                            let cpos = v2(st.players[cs.index()][ci].pos);
                            let near = outfield
                                .iter()
                                .filter(|&&i| {
                                    let p = v2(players[i].pos);
                                    ((p.0 - cpos.0).powi(2) + (p.1 - cpos.1).powi(2)).sqrt()
                                        <= SWARM_RADIUS
                                })
                                .count();
                            pa.carrier_ticks += 1;
                            if near >= 2 {
                                pa.swarm2 += 1;
                            }
                            if near >= 3 {
                                pa.swarm3 += 1;
                            }
                        }
                    }
                }
            }
        }

        // ---------------- Movement + aerial (per player, consecutive open-play ticks) ----------------
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let players = &st.players[s];
            if prev[s].len() != players.len() {
                prev[s] = vec![None; players.len()];
            }
            let a = &mut acc[s];
            let mut airborne = 0_u64;
            for (i, p) in players.iter().enumerate() {
                if p.sent_off {
                    prev[s][i] = None;
                    continue;
                }
                let vel = v2(p.vel);
                let pos = v2(p.pos);
                let z = f(p.z);
                let mut pos_vel = None;
                let mut dspeed = None;
                let mut lat = None;
                let mut theta = None;
                let mut lat_stage = [None; 3];
                let (mut sch_side, mut sch_cand, mut sch_run) = (0_i8, 0_i8, 0_u8);
                if i != 0 && z > AIRBORNE_Z {
                    airborne += 1;
                }
                if let Some(pp) = prev[s][i].as_ref().filter(|pp| pp.id == p.footballer_id) {
                    a.player_ticks += 1;
                    let sp0 = (pp.vel.0.powi(2) + pp.vel.1.powi(2)).sqrt();
                    let sp1 = (vel.0.powi(2) + vel.1.powi(2)).sqrt();
                    let class = usize::from(psfc_sim::ai::move_priority(st, side, i).min(3));
                    let band = usize::from(sp1 >= SPEED_BAND_MPS);
                    a.ticks_class[class] += 1;
                    a.ticks_band[band] += 1;
                    let dv = ((vel.0 - pp.vel.0).powi(2) + (vel.1 - pp.vel.1).powi(2)).sqrt();
                    let acc_mps2 = dv * f64::from(TICKS_PER_SECOND);
                    a.accel.add(acc_mps2);
                    if acc_mps2 > 10.0 {
                        a.accel_gt10 += 1;
                    }
                    let hz = f64::from(TICKS_PER_SECOND);
                    let pv = ((pos.0 - pp.pos.0) * hz, (pos.1 - pp.pos.1) * hz);
                    // Position-correction velocity: displacement not explained by the published vel.
                    a.corr_vel
                        .push(((pv.0 - vel.0).powi(2) + (pv.1 - vel.1).powi(2)).sqrt() as f32);
                    if let Some(ppv) = pp.pos_vel {
                        a.accel_pos
                            .add(((pv.0 - ppv.0).powi(2) + (pv.1 - ppv.1).powi(2)).sqrt() * hz);
                    }
                    pos_vel = Some(pv);
                    a.max_dspeed = a.max_dspeed.max((sp1 - sp0).abs());
                    let ds = sp1 - sp0;
                    if let Some(pds) = pp.dspeed {
                        if pds.abs() > 0.05 && ds.abs() > 0.05 {
                            a.speed_osc_n += 1;
                            if pds.signum() != ds.signum() {
                                a.speed_osc += 1;
                            }
                        }
                    }
                    dspeed = Some(ds);
                    if sp0 > MOVING_SPEED && sp1 > MOVING_SPEED {
                        let dot = pp.vel.0 * vel.0 + pp.vel.1 * vel.1;
                        let cross = pp.vel.0 * vel.1 - pp.vel.1 * vel.0;
                        let deg = cross.atan2(dot).abs().to_degrees();
                        if sp0 > HEADING_P95_MIN_SPEED && sp1 > HEADING_P95_MIN_SPEED {
                            a.heading_gt3.push(deg as f32);
                        }
                        // Side flip: the signed lateral component flips versus the previous sample.
                        let l = cross / sp0;
                        // Steering-stage laterals versus the same reference (previous velocity).
                        let dbg = p.steer_debug;
                        if dbg.tick == st.tick {
                            for (k, v) in [dbg.desired, dbg.selected, dbg.filtered]
                                .into_iter()
                                .enumerate()
                            {
                                let v = v2(v);
                                lat_stage[k] = Some((pp.vel.0 * v.1 - pp.vel.1 * v.0) / sp0);
                            }
                        }
                        let flipped = |a: Option<f64>, b: Option<f64>| match (a, b) {
                            (Some(a), Some(b)) => {
                                a.abs() > SIDE_FLIP_EPS
                                    && b.abs() > SIDE_FLIP_EPS
                                    && a.signum() != b.signum()
                            }
                            _ => false,
                        };
                        if flipped(pp.lat, Some(l)) {
                            a.side_flips += 1;
                            a.flips_class[class] += 1;
                            a.flips_band[band] += 1;
                            // Cause: the earliest steering stage whose own lateral flipped too;
                            // none of them (or no fresh diagnostics) = the motion limits/contact.
                            let cause = (0..3)
                                .find(|&k| flipped(pp.lat_stage[k], lat_stage[k]))
                                .unwrap_or(3);
                            a.flips_cause[cause] += 1;
                        }
                        lat = Some(l);
                        // Schmitt variant: the debounced side changes only after the lateral has
                        // stayed beyond the opposite +-0.05 m/s band for 4 consecutive samples.
                        sch_side = pp.sch_side;
                        let sgn = if l > SIDE_FLIP_SCHMITT_EPS {
                            1
                        } else if l < -SIDE_FLIP_SCHMITT_EPS {
                            -1
                        } else {
                            0
                        };
                        // Any sample not beyond the opposite band breaks the run.
                        if sgn != 0 && sgn != sch_side {
                            sch_run = if pp.sch_cand == sgn { pp.sch_run.saturating_add(1) } else { 1 };
                            sch_cand = sgn;
                            if sch_run >= SIDE_FLIP_SCHMITT_DWELL {
                                if sch_side != 0 {
                                    a.flips_schmitt += 1;
                                }
                                sch_side = sgn;
                                sch_cand = 0;
                                sch_run = 0;
                            }
                        }
                        let th = cross.atan2(dot).to_degrees();
                        if let Some(pth) = pp.theta {
                            if pth.abs() > HEADING_FLIP_MIN_DEG
                                && th.abs() > HEADING_FLIP_MIN_DEG
                                && pth.signum() != th.signum()
                            {
                                a.heading_flips += 1;
                            }
                        }
                        theta = Some(th);
                        a.turn_rate.add(deg * f64::from(TICKS_PER_SECOND));
                        // Component of the velocity change perpendicular to the previous heading.
                        a.lateral_accel
                            .add(cross.abs() / sp0 * f64::from(TICKS_PER_SECOND));
                        let b = if deg < 10.0 {
                            0
                        } else if deg < 45.0 {
                            1
                        } else if deg < 90.0 {
                            2
                        } else {
                            3
                        };
                        a.heading_hist[b] += 1;
                        if dot < 0.0 {
                            a.reversals += 1;
                        }
                    }
                    if pp.z <= AIRBORNE_Z && z > AIRBORNE_Z {
                        if i == 0 {
                            a.jumps_gk += 1;
                        } else {
                            a.jumps_outfield += 1;
                        }
                    }
                    if i != 0 && z > HEADER_MIN_Z && p.recent_kick_ticks > pp.recent_kick_ticks {
                        a.headers += 1;
                        match p.recent_kick_kind {
                            4 | 5 => a.headers_shot += 1,
                            3 => a.headers_clear += 1,
                            _ => a.headers_pass += 1,
                        }
                    }
                }
                prev[s][i] = Some(PrevPlayer {
                    id: p.footballer_id.clone(),
                    vel,
                    pos,
                    pos_vel,
                    dspeed,
                    z,
                    recent_kick_ticks: p.recent_kick_ticks,
                    lat,
                    theta,
                    lat_stage,
                    sch_side,
                    sch_cand,
                    sch_run,
                });
            }
            a.max_airborne = a.max_airborne.max(airborne);
        }
    }

    for a in 0..n_flat {
        for b in (a + 1)..n_flat {
            let run = pair_run[a * n_flat + b];
            if run > 0 {
                coll[COLL_ANY].close_run(run);
                coll[pair_class(a, b)].close_run(run);
            }
            depth.close(pair_ep[a * n_flat + b], run);
        }
    }

    let st = sim.state();
    for a in &mut acc {
        dive_finish(a, st.tick);
    }
    for a in &mut r6 {
        a.close_high_window();
        a.close_hold();
    }
    let final_hash_hex = format!("{:016x}", sim.state_hash());
    let total_poss = (st.possession_ticks[0] + st.possession_ticks[1]).max(1) as f64;

    let mut sides: [Metrics; 2] = [Metrics::new(), Metrics::new()];
    for side in [TeamSide::Home, TeamSide::Away] {
        let s = side.index();
        let a = &acc[s];
        let m = &mut sides[s];
        let stats = st.combined_player_stats(side);
        let sum = |g: fn(&psfc_sim::PlayerMatchStats) -> u16| {
            stats.iter().map(|p| f64::from(g(p))).sum::<f64>()
        };
        let open_min = a.open_ticks as f64 / TICKS_PER_MIN;
        let per10 = |c: u64| {
            if open_min > 0.0 {
                c as f64 * 10.0 / open_min
            } else {
                0.0
            }
        };
        let pct = |c: u64, n: u64| {
            if n == 0 {
                0.0
            } else {
                100.0 * c as f64 / n as f64
            }
        };

        m.insert("match.goals".into(), f64::from(st.score[s]));
        m.insert("match.shots".into(), sum(|p| p.shots));
        m.insert("match.shots_on_target".into(), sum(|p| p.shots_on_target));
        m.insert(
            "match.possession_pct".into(),
            100.0 * st.possession_ticks[s] as f64 / total_poss,
        );
        m.insert("match.offsides".into(), a.offsides as f64);
        m.insert("match.fouls".into(), sum(|p| p.fouls_committed));
        m.insert("match.passes_completed_pct".into(), {
            let att = sum(|p| p.passes_attempted);
            if att > 0.0 {
                100.0 * sum(|p| p.passes_completed) / att
            } else {
                0.0
            }
        });

        m.insert("gk.pct_outside_6yd".into(), pct(a.gk_out6, a.open_ticks));
        m.insert("gk.pct_outside_box".into(), pct(a.gk_outbox, a.open_ticks));
        m.insert("gk.rush_per_10min".into(), per10(a.gk_rush));
        m.insert("gk.rush_count".into(), a.gk_rush as f64);
        m.insert("gk.excursion_mean_s".into(), a.gk_excursions.get());
        m.insert(
            "gk.excursions_gt1s_per_10min".into(),
            per10(a.gk_excursions_gt1s),
        );
        m.insert("gk.line_dist_mean_m".into(), a.gk_line_dist.get());
        m.insert("gk.line_dist_max_m".into(), a.gk_line_dist_max);
        // Round 5: dive lifecycle.
        m.insert("gk.dive.per_10min".into(), per10(a.dives));
        m.insert("gk.dive.count".into(), a.dives as f64);
        put_nonempty(m, "gk.dive.duration_mean_ticks", a.dive_dur);
        m.insert("gk.dive.duration_max_ticks".into(), a.dive_dur_max);
        put_nonempty(m, "gk.dive.down_mean_ticks", a.dive_down);
        m.insert("gk.dive.down_max_ticks".into(), a.dive_down_max);
        put_nonempty(m, "gk.dive.to_normal_mean_ticks", a.dive_to_normal);
        m.insert("gk.dive.gt90_count".into(), a.dive_gt90 as f64);
        m.insert("gk.dive.frozen_ticks".into(), a.dive_frozen_ticks as f64);
        m.insert(
            "gk.dive.live_ball_down_ticks".into(),
            a.dive_live_ball_down_ticks as f64,
        );
        m.insert(
            "gk.dive.live_ball_down_ticks_per_10min".into(),
            per10(a.dive_live_ball_down_ticks),
        );
        for (name, c) in [
            ("dead_ball", a.live_down_branch[0]),
            ("gather", a.live_down_branch[1]),
            ("redive", a.live_down_branch[2]),
            ("scramble", a.live_down_branch[3]),
            ("airborne", a.live_down_airborne),
        ] {
            m.insert(format!("gk.dive.live_ball_down.{name}_ticks_per_10min"), per10(c));
        }
        let saves_ev = a.gk_catches + a.gk_parries + a.gk_tips;
        if saves_ev > 0 {
            m.insert("gk.catch_share_pct".into(), pct(a.gk_catches, saves_ev));
        }
        if a.parry_tracked > 0 {
            m.insert("gk.parry_central_rest_pct".into(), pct(a.parry_central, a.parry_tracked));
        }
        m.insert(
            "gk.dive.frozen_ticks_per_10min".into(),
            per10(a.dive_frozen_ticks),
        );
        m.insert(
            "gk.dive.in_goal_scored_pct".into(),
            pct(a.dive_in_goal, a.dives),
        );
        m.insert(
            "gk.dive.reset_by_kickoff_pct".into(),
            pct(a.dive_kickoff_reset, a.dives),
        );
        let gk_id = &st.players[s][0].footballer_id;
        m.insert(
            "gk.saves".into(),
            stats
                .iter()
                .filter(|p| &p.footballer_id == gk_id)
                .map(|p| f64::from(p.saves))
                .sum(),
        );
        m.insert("gk.catches".into(), a.gk_catches as f64);
        m.insert("gk.parries".into(), a.gk_parries as f64);
        m.insert("gk.tips_over".into(), a.gk_tips as f64);
        m.insert("gk.gathers".into(), a.gk_gathers as f64);
        m.insert(
            "gk.claims_non_save".into(),
            a.gk_gathers.saturating_sub(a.gk_catches) as f64,
        );
        m.insert("gk.goals_conceded".into(), a.goals_conceded as f64);
        m.insert("gk.rebound_goals_conceded".into(), a.rebound_goals as f64);
        if (s == 0 && cfg.home_autopilot) || (s == 1 && cfg.away_autopilot) {
            let mut dev = a.hc_dev.clone();
            m.insert("human.contact.ticks_per_10min".into(), per10(a.hc_contact_ticks));
            m.insert(
                "human.contact.heading_dev_mean_deg".into(),
                if dev.is_empty() {
                    0.0
                } else {
                    dev.iter().map(|&d| f64::from(d)).sum::<f64>() / dev.len() as f64
                },
            );
            m.insert("human.contact.heading_dev_p95_deg".into(), percentile(&mut dev, 0.95));
            m.insert("human.contact.forward_kept_mean".into(), a.hc_fwd_keep.get());
            m.insert("human.contact.reversal_ticks".into(), a.hc_reversals as f64);
            m.insert("human.stumbles_per_10min".into(), per10(a.hc_stumbles));
            m.insert(
                "human.contact_stumbles_per_10min".into(),
                per10(a.hc_contact_stumbles),
            );
            m.insert("human.stumble_mean_ticks".into(), a.hc_stumble_len.get());
        }
        m.insert(
            "gk.goals_conceded_gk_gt3m_off_line".into(),
            a.goals_conceded_gk_off_line as f64,
        );
        m.insert(
            "gk.goals_conceded_no_shot_found".into(),
            a.goals_conceded_no_shot as f64,
        );
        m.insert(
            "gk.line_dist_at_conceded_shot_mean_m".into(),
            a.gk_line_dist_at_conceded_shot.get(),
        );
        if probe.key.is_some() {
            m.insert(
                "gk.scenario_switches_per_10min".into(),
                per10(a.gk_scenario_switches),
            );
            m.insert(
                "gk.scenario_distinct_values".into(),
                a.gk_scenario_ticks.len() as f64,
            );
        }

        for (ph, ph_name) in [(0, "attacking"), (1, "defending")] {
            let pa = &a.phase[ph];
            m.insert(
                format!("shape.{ph_name}.pct_of_open_play"),
                pct(pa.ticks, a.open_ticks),
            );
            for (ri, (rname, _)) in ROLES.iter().enumerate() {
                if pa.anchor_dist[ri].n > 0 {
                    m.insert(
                        format!("shape.{ph_name}.anchor_dist_m.{rname}"),
                        pa.anchor_dist[ri].get(),
                    );
                }
                if pa.anchor_dist_shape[ri].n > 0 {
                    m.insert(
                        format!("shape.{ph_name}.anchor_dist_shape_m.{rname}"),
                        pa.anchor_dist_shape[ri].get(),
                    );
                }
            }
            m.insert(format!("shape.{ph_name}.bbox_area_m2"), pa.bbox_area.get());
            m.insert(format!("shape.{ph_name}.bbox_depth_m"), pa.bbox_depth.get());
            m.insert(format!("shape.{ph_name}.bbox_width_m"), pa.bbox_width.get());
        }
        let d = &a.phase[1];
        m.insert(
            "shape.defending.line_x_variance_m2".into(),
            d.line_var.get(),
        );
        m.insert("shape.defending.line_x_std_m".into(), d.line_std.get());
        m.insert(
            "shape.defending.pct_outfield_behind_ball".into(),
            100.0 * d.behind_ball.get(),
        );
        m.insert(
            "shape.defending.swarm2_pct".into(),
            pct(d.swarm2, d.carrier_ticks),
        );
        m.insert(
            "shape.defending.swarm3_pct".into(),
            pct(d.swarm3, d.carrier_ticks),
        );

        let hn: u64 = a.heading_hist.iter().sum();
        for (b, name) in ["0_10", "10_45", "45_90", "gt90"].iter().enumerate() {
            m.insert(
                format!("move.heading_change_pct.{name}"),
                pct(a.heading_hist[b], hn),
            );
        }
        let pmin = a.player_ticks as f64 / TICKS_PER_MIN;
        m.insert(
            "move.reversals_per_player_min".into(),
            if pmin > 0.0 {
                a.reversals as f64 / pmin
            } else {
                0.0
            },
        );
        m.insert("move.accel_mean_mps2".into(), a.accel.get());
        m.insert("move.turn_rate_mean_deg_per_s".into(), a.turn_rate.get());
        m.insert("move.lateral_accel_mean_mps2".into(), a.lateral_accel.get());
        m.insert(
            "move.accel_gt10_pct".into(),
            pct(a.accel_gt10, a.player_ticks),
        );
        m.insert(
            "move.speed_oscillation_pct".into(),
            pct(a.speed_osc, a.speed_osc_n),
        );
        m.insert("move.accel_from_pos_mean_mps2".into(), a.accel_pos.get());
        m.insert("move.dspeed_max_mps_per_tick".into(), a.max_dspeed);

        // ---------------- Round 3: collisions and coordination ----------------
        let per_min = |c: u64| {
            if open_min > 0.0 {
                c as f64 / open_min
            } else {
                0.0
            }
        };
        for (name, ci) in [
            ("any", COLL_ANY),
            ("teammate", 1 + s),
            ("opponent", COLL_OPP),
        ] {
            let c = &coll[ci];
            m.insert(format!("collision.{name}.ticks_per_min"), per_min(c.ticks));
            m.insert(
                format!("collision.{name}.ticks_gt1cm_per_min"),
                per_min(c.deep_ticks),
            );
            m.insert(
                format!("collision.{name}.events_per_min"),
                per_min(c.events),
            );
            m.insert(format!("collision.{name}.depth_mean_m"), c.depth.get());
            m.insert(format!("collision.{name}.depth_max_m"), c.depth_max);
            m.insert(format!("collision.{name}.stuck_pairs"), c.stuck as f64);
            m.insert(
                format!("collision.{name}.stuck_mean_ticks"),
                c.stuck_dur.get(),
            );
        }
        // Round 5: depth-aware overlaps (match-level; identical in both side maps).
        put_nonempty(m, "collisions.depth.mean_cm", depth.depth_cm);
        m.insert("collisions.depth.max_cm".into(), depth.depth_max_cm);
        m.insert(
            "collisions.depth.ticks_gt5cm_per_10min".into(),
            per10(depth.ticks_gt5),
        );
        m.insert(
            "collisions.depth.ticks_gt10cm_per_10min".into(),
            per10(depth.ticks_gt10),
        );
        m.insert(
            "collisions.depth.carrier_ticks_gt5cm_per_10min".into(),
            per10(depth.carrier_ticks_gt5),
        );
        m.insert(
            "collisions.depth.carrier_ticks_gt10cm_per_10min".into(),
            per10(depth.carrier_ticks_gt10),
        );
        m.insert(
            "collisions.depth.running_ticks_gt5cm_per_10min".into(),
            per10(depth.running_ticks_gt5),
        );
        m.insert(
            "collisions.depth.running_ticks_gt10cm_per_10min".into(),
            per10(depth.running_ticks_gt10),
        );
        put_nonempty(m, "collisions.depth.carrier_episode_mean_ticks", depth.carrier_ep_len);
        put_nonempty(m, "collisions.depth.onset_closing_speed_mean_mps", depth.onset_speed);
        put_nonempty(m, "collisions.depth.onset_closing_speed_deep_mean_mps", depth.onset_speed_deep);
        put_nonempty(m, "collisions.depth.onset_closing_speed_shallow_mean_mps", depth.onset_speed_shallow);
        m.insert(
            "collisions.depth.restart_onset_episodes_per_10min".into(),
            per10(depth.restart_eps),
        );
        m.insert(
            "collisions.depth.jostle_pair_ticks_per_10min".into(),
            per10(depth.jostle_pair_ticks),
        );
        let mut cv = a.corr_vel.clone();
        let over = cv
            .iter()
            .filter(|&&v| f64::from(v) > CORRECTION_VEL_GATE)
            .count() as u64;
        m.insert(
            "collision.correction_vel_pct_gt_0_3".into(),
            pct(over, cv.len() as u64),
        );
        m.insert(
            "collision.correction_vel_p50_mps".into(),
            percentile(&mut cv, 0.50),
        );
        m.insert(
            "collision.correction_vel_p95_mps".into(),
            percentile(&mut cv, 0.95),
        );
        m.insert(
            "collision.correction_vel_p99_mps".into(),
            percentile(&mut cv, 0.99),
        );
        // Conditional on a correction actually happening (contact is rare, so the unconditional
        // percentiles are dominated by exact-zero samples).
        let mut corrected: Vec<f32> = cv
            .iter()
            .copied()
            .filter(|&v| f64::from(v) > CORRECTED_MIN_MPS)
            .collect();
        m.insert(
            "collision.correction_vel_corrected_pct".into(),
            pct(corrected.len() as u64, cv.len() as u64),
        );
        m.insert(
            "collision.correction_vel_corrected_p50_mps".into(),
            percentile(&mut corrected, 0.50),
        );
        m.insert(
            "collision.correction_vel_corrected_p99_mps".into(),
            percentile(&mut corrected, 0.99),
        );
        m.insert(
            "collision.correction_vel_max_mps".into(),
            cv.iter().fold(0.0_f64, |m, &v| m.max(f64::from(v))),
        );

        m.insert(
            "coord.dual_chaser_ticks_per_min".into(),
            per_min(a.dual_chaser_ticks),
        );
        m.insert(
            "coord.dual_chaser_pct_of_loose".into(),
            pct(a.dual_chaser_ticks, a.loose_ticks),
        );
        m.insert(
            "coord.max_simultaneous_chasers".into(),
            a.max_chasers as f64,
        );
        m.insert("coord.engagers3_ticks_per_min".into(), per_min(a.engager3));
        m.insert(
            "coord.engagers3_pct_of_carrier_ticks".into(),
            pct(a.engager3, a.phase[1].carrier_ticks),
        );
        m.insert(
            "coord.cruise_over72_pct".into(),
            pct(a.cruise_over, a.cruise_n),
        );
        if a.mark_def_ticks > 0 {
            m.insert(
                "coord.mark_steal_per_defender_min".into(),
                a.mark_steals as f64 * f64::from(TICKS_PER_SECOND) * 60.0 / a.mark_def_ticks as f64,
            );
        }

        m.insert(
            "move.side_flips_per_player_min".into(),
            if pmin > 0.0 {
                a.side_flips as f64 / pmin
            } else {
                0.0
            },
        );
        let mut hg = a.heading_gt3.clone();
        m.insert(
            "move.heading_change_p95_deg_per_tick_gt3mps".into(),
            percentile(&mut hg, 0.95),
        );

        for (ph, ph_name) in [(0, "attacking"), (1, "defending")] {
            let pa = &a.phase[ph];
            m.insert(format!("shape.{ph_name}.length_m"), pa.length.get());
            m.insert(format!("shape.{ph_name}.width_m"), pa.width.get());
            m.insert(format!("shape.{ph_name}.stretch_m"), pa.stretch.get());
            let mut nm = pa.nearest_mate.clone();
            let mean = if nm.is_empty() {
                0.0
            } else {
                nm.iter().map(|&v| f64::from(v)).sum::<f64>() / nm.len() as f64
            };
            m.insert(format!("shape.{ph_name}.nearest_mate_mean_m"), mean);
            m.insert(
                format!("shape.{ph_name}.nearest_mate_p10_m"),
                percentile(&mut nm, 0.10),
            );
        }

        m.insert("aerial.jumps_outfield".into(), a.jumps_outfield as f64);
        m.insert("aerial.jumps_gk".into(), a.jumps_gk as f64);
        m.insert("aerial.max_airborne_outfield".into(), a.max_airborne as f64);
        m.insert("aerial.headers".into(), a.headers as f64);
        m.insert("aerial.headers_shot".into(), a.headers_shot as f64);
        m.insert("aerial.headers_clear".into(), a.headers_clear as f64);
        m.insert("aerial.headers_pass".into(), a.headers_pass as f64);

        // ---------------- Round 4 ----------------
        // Conditional means are only emitted when they have samples (mean_maps skips missing keys).
        let put_mean = |m: &mut Metrics, k: &str, v: Mean, scale: f64| {
            if v.n > 0 {
                m.insert(k.into(), v.get() * scale);
            }
        };
        m.insert("trans.count_per_10min".into(), per10(a.trans_count));
        let shape_n = a.trans_shape.n;
        put_mean(m, "trans.time_to_shape_s", a.trans_shape, 1.0);
        if shape_n > 0 {
            m.insert(
                "trans.time_to_shape_capped_pct".into(),
                pct(a.trans_shape_capped, shape_n),
            );
            m.insert(
                "trans.in_shape_at_turnover_pct".into(),
                pct(a.trans_shape_at_t0, shape_n),
            );
        }
        put_mean(m, "trans.time_to_shape_static_s", a.trans_shape_static, 1.0);
        if a.trans_shape_static.n > 0 {
            m.insert(
                "trans.time_to_shape_static_capped_pct".into(),
                pct(a.trans_shape_static_capped, a.trans_shape_static.n),
            );
        }
        if a.trans_count > 0 {
            m.insert(
                "trans.time_to_shape_excluded_pct".into(),
                pct(a.trans_shape_excluded, a.trans_count),
            );
            m.insert(
                "trans.time_to_shape_static_excluded_pct".into(),
                pct(a.trans_shape_static_excluded, a.trans_count),
            );
            m.insert(
                "trans.counterpress_pct".into(),
                pct(a.trans_counterpress, a.trans_count),
            );
        }
        put_mean(
            m,
            "trans.pct_outfield_behind_ball_at_3s",
            a.trans_behind3,
            100.0,
        );
        put_mean(
            m,
            "trans.pct_outfield_behind_ball_at_6s",
            a.trans_behind6,
            100.0,
        );
        if a.trans_fwd_speed.n > 0 {
            m.insert(
                "trans.forward_recovery_speed_mps_0_5s".into(),
                a.trans_fwd_speed.get(),
            );
            m.insert(
                "trans.forward_sprint_share_0_5s".into(),
                pct(a.trans_fwd_sprint, a.trans_fwd_speed.n),
            );
            m.insert(
                "trans.forward_sprint_share_0_5s_7mps".into(),
                pct(a.trans_fwd_sprint7, a.trans_fwd_speed.n),
            );
        }
        if a.trans_mid_speed.n > 0 {
            m.insert(
                "trans.mid_recovery_speed_mps_0_5s".into(),
                a.trans_mid_speed.get(),
            );
            m.insert(
                "trans.mid_sprint_share_0_5s".into(),
                pct(a.trans_mid_sprint, a.trans_mid_speed.n),
            );
            m.insert(
                "trans.mid_sprint_share_0_5s_7mps".into(),
                pct(a.trans_mid_sprint7, a.trans_mid_speed.n),
            );
        }
        if let Some(v) = a.stamina_end {
            m.insert("trans.outfield_stamina_end_permille".into(), v);
        }
        put_mean(m, "trans.forwards_staying_high_mean", a.trans_fwd_high, 1.0);

        if a.sup_ticks > 0 {
            let mut so = a.sup_open.clone();
            let mean = so.iter().map(|&v| f64::from(v)).sum::<f64>() / so.len() as f64;
            m.insert("support.open_options_mean".into(), mean);
            m.insert("support.open_options_p10".into(), percentile(&mut so, 0.10));
            m.insert(
                "support.ticks_with_le1_option_pct".into(),
                pct(a.sup_le1, a.sup_ticks),
            );
            m.insert("support.forward_options_mean".into(), a.sup_fwd.get());
            m.insert(
                "support.cluster_pct".into(),
                pct(a.sup_cluster, a.sup_ticks),
            );
            m.insert("support.width_m".into(), a.sup_width.get());
            m.insert("support.depth_m".into(), a.sup_depth.get());
            m.insert(
                "support.carrier_pct_of_open_play".into(),
                pct(a.sup_ticks, a.open_ticks),
            );
        }
        put_mean(m, "support.nearest_option_dist_m", a.sup_nearest, 1.0);
        m.insert("support.runs_in_behind_per_10min".into(), per10(a.sup_runs));
        m.insert("support.run_abandon_per_10min".into(), per10(a.sup_run_abandon));
        m.insert("support.releases_per_10min".into(), per10(a.sup_releases));
        if a.rel_passes > 0 {
            m.insert("support.release_pass_completed_pct".into(), pct(a.rel_completed, a.rel_passes));
        }
        m.insert(
            "support.passes_completed_tracked".into(),
            a.passes_completed as f64,
        );
        if a.passes_completed > 0 {
            m.insert(
                "support.pass_target_open_pct".into(),
                pct(a.passes_open, a.passes_completed),
            );
        }

        let per_pmin = |c: u64, t: u64| {
            let mins = t as f64 / TICKS_PER_MIN;
            if mins > 0.0 {
                c as f64 / mins
            } else {
                0.0
            }
        };
        for c in 0..4 {
            m.insert(
                format!("move.side_flips_by_class.{c}_per_player_min"),
                per_pmin(a.flips_class[c], a.ticks_class[c]),
            );
            m.insert(
                format!("move.side_flips_by_class.{c}_share_pct"),
                pct(a.flips_class[c], a.side_flips),
            );
            m.insert(
                format!("move.class_time_pct.{c}"),
                pct(a.ticks_class[c], a.player_ticks),
            );
        }
        m.insert(
            "move.side_flips_speed_lt3_per_player_min".into(),
            per_pmin(a.flips_band[0], a.ticks_band[0]),
        );
        m.insert(
            "move.side_flips_speed_ge3_per_player_min".into(),
            per_pmin(a.flips_band[1], a.ticks_band[1]),
        );
        m.insert(
            "move.heading_sign_flips_per_player_min".into(),
            per_pmin(a.heading_flips, a.player_ticks),
        );
        m.insert(
            "move.side_flips_schmitt_per_player_min".into(),
            per_pmin(a.flips_schmitt, a.player_ticks),
        );
        for (c, name) in FLIP_CAUSES.iter().enumerate() {
            m.insert(
                format!("move.side_flips_cause.{name}_per_player_min"),
                per_pmin(a.flips_cause[c], a.player_ticks),
            );
        }

        // ---------------- Round 6 ----------------
        let r = &r6[s];
        let ins = |m: &mut Metrics, k: &str, v: f64| {
            m.insert(k.to_string(), v);
        };
        // Defending.
        ins(m, "def.tackle_attempts_per_10min", per10(r.tackle_attempts));
        ins(m, "def.tackles_won_per_10min", per10(r.tackles_won));
        if r.tackle_attempts > 0 {
            ins(m, "def.tackle_success_pct", pct(r.tackles_won, r.tackle_attempts));
        }
        ins(m, "def.interceptions_per_10min", per10(r.interceptions));
        ins(m, "def.interception_events_per_10min", per10(r.interception_events));
        // Pressing.
        let mut ct = r.close_times.clone();
        if !ct.is_empty() {
            let mean = ct.iter().map(|&v| f64::from(v)).sum::<f64>() / ct.len() as f64;
            ins(m, "press.closing_down_mean_s", mean);
            ins(m, "press.closing_down_median_s", percentile(&mut ct, 0.5));
        }
        let resolved = ct.len() as u64 + r.close_unpressed;
        if resolved > 0 {
            ins(m, "press.closing_down_unpressed_pct", pct(r.close_unpressed, resolved));
        }
        ins(m, "press.receptions_per_10min", per10(r.receptions));
        if r.opp_carrier_ticks > 0 {
            ins(m, "press.pressure_share_pct", pct(r.pressured_ticks, r.opp_carrier_ticks));
        }
        // Passing.
        let att: u64 = r.pass_att.iter().sum();
        let cmp: u64 = r.pass_cmp.iter().sum();
        ins(m, "pass.attempts_per_10min", per10(att));
        if att > 0 {
            for (k, name) in PASS_KINDS.iter().enumerate() {
                ins(m, &format!("pass.{name}_share_pct"), pct(r.pass_att[k], att));
            }
            ins(m, "pass.switch_share_pct", pct(r.switch_att, att));
            ins(m, "pass.forward_share_pct", pct(r.forward, att));
            ins(m, "pass.mean_length_m", r.pass_len.get());
            ins(m, "pass.completion_pct", pct(cmp, att));
            ins(m, "pass.intercepted_pct", pct(r.pass_intercepted, att));
        }
        for (k, name) in PASS_KINDS.iter().enumerate() {
            if r.pass_att[k] > 0 {
                ins(m, &format!("pass.completion.{name}_pct"), pct(r.pass_cmp[k], r.pass_att[k]));
            }
        }
        if r.switch_att > 0 {
            ins(m, "pass.completion.switch_pct", pct(r.switch_cmp, r.switch_att));
        }
        ins(m, "pass.clearances_per_10min", per10(r.clearances));
        ins(m, "pass.restart_passes_per_10min", per10(r.restart_passes));
        // Shooting.
        ins(m, "shot.count", r.shots as f64);
        ins(m, "shot.per_10min", per10(r.shots));
        ins(m, "shot.xg", r.xg);
        ins(m, "shot.xg_per_10min", if open_min > 0.0 { r.xg * 10.0 / open_min } else { 0.0 });
        ins(m, "shot.penalties", r.penalties_taken as f64);
        let (stat_shots, stat_sot) = (m["match.shots"], m["match.shots_on_target"]);
        if stat_shots > 0.0 {
            ins(m, "shot.sot_pct", 100.0 * stat_sot / stat_shots);
            ins(m, "shot.goals_per_shot", f64::from(st.score[s]) / stat_shots);
        }
        if r.shots > 0 {
            ins(m, "shot.mean_distance_m", r.shot_dist.get());
            ins(m, "shot.xg_per_shot", r.xg / r.shots as f64);
            ins(m, "shot.outside_box_pct", pct(r.outside_box, r.shots));
        }
        // Punishing errors.
        ins(m, "punish.high_turnovers_won_per_10min", per10(r.high_to));
        ins(m, "punish.shots_within_10s_per_10min", per10(r.shots_after_high));
        ins(m, "punish.goals_within_10s_per_10min", per10(r.goals_after_high));
        if r.high_to > 0 {
            ins(m, "punish.shot_pct_of_high_turnovers", pct(r.high_to_shot, r.high_to));
            ins(m, "punish.goal_pct_of_high_turnovers", pct(r.high_to_goal, r.high_to));
        }
        // Referee events.
        ins(m, "ref.fouls", r.fouls as f64);
        ins(m, "ref.fouls_per_10min", per10(r.fouls));
        for k in FOUL_KINDS {
            let c = r.foul_kinds.get(k).copied().unwrap_or(0);
            ins(m, &format!("ref.fouls.{k}_per_10min"), per10(c));
        }
        ins(m, "ref.yellow_cards", r.yellows as f64);
        ins(m, "ref.red_cards", r.reds as f64);
        ins(m, "ref.yellow_cards_per_10min", per10(r.yellows));
        ins(m, "ref.red_cards_per_10min", per10(r.reds));
        ins(m, "ref.blue_cards", r.blues as f64);
        ins(m, "ref.keeper_8s", r.keeper_8s as f64);
        if r.yellows > 0 {
            ins(m, "ref.fouls_per_yellow", r.fouls as f64 / r.yellows as f64);
        }
        ins(m, "ref.penalties_awarded", r.pens_awarded as f64);
        ins(m, "ref.penalties_conceded", r.pens_conceded as f64);
        ins(m, "ref.advantages_played", r.advantages as f64);
        // Contact (episodes_per_10min / off_ball_* are match-level, identical in both maps).
        ins(m, "contact.episodes_per_10min", per10(contact_eps));
        // Loose ball (match-level, identical in both maps).
        let longest = loose_longest.max(loose_run);
        ins(m, "loose.longest_s", longest as f64 / 60.0);
        ins(m, "loose.stretches_over_10s", (loose_long + u64::from(loose_run >= 600)) as f64);
        ins(m, "contact.off_ball_episodes_per_10min", per10(contact_offball));
        ins(m, "contact.carrier_episodes_per_10min", per10(r.contact_carrier));
        ins(m, "contact.initiated_per_10min", per10(r.contact_initiated));
        ins(m, "contact.controlled_player_episodes_per_10min", per10(r.contact_controlled));
        // Keeper ball-in-hands holds.
        ins(m, "gk.hands.holds", r.holds.len() as f64);
        let hold_max = r.holds.iter().fold(0.0_f64, |x, &v| x.max(f64::from(v)));
        if !r.holds.is_empty() {
            let mean = r.holds.iter().map(|&v| f64::from(v)).sum::<f64>() / r.holds.len() as f64;
            ins(m, "gk.hands.hold_mean_s", mean);
        }
        ins(m, "gk.hands.hold_max_s", hold_max);
        let over = |t: f64| r.holds.iter().filter(|&&v| f64::from(v) > t).count() as f64;
        ins(m, "gk.hands.gt6s_count", over(GK_HOLD_SIX_S));
        ins(m, "gk.hands.gt8s_count", over(GK_HOLD_EIGHT_S));
    }

    let mut match_metrics = Metrics::new();
    match_metrics.insert("goals_total".into(), f64::from(st.score[0] + st.score[1]));
    match_metrics.insert(
        "shots_total".into(),
        sides[0]["match.shots"] + sides[1]["match.shots"],
    );
    match_metrics.insert("ticks_simulated".into(), f64::from(st.tick));
    match_metrics.insert(
        "open_play_minutes".into(),
        open_ticks_total as f64 / TICKS_PER_MIN,
    );
    match_metrics.insert(
        "open_play_pct_of_ticks".into(),
        100.0 * open_ticks_total as f64 / f64::from(st.tick.max(1)),
    );

    let [home, away] = sides;
    Ok(SeedReport {
        seed,
        final_hash_hex,
        ticks_simulated: st.tick,
        finished: sim.is_finished(),
        score: st.score,
        match_metrics,
        home,
        away,
        gk_scenario_field: probe.key.map(|(in_p, k)| {
            if in_p {
                format!("PlayerState.{k}")
            } else {
                format!("MatchState.{k}")
            }
        }),
        gk_scenario_ticks: [
            acc[0].gk_scenario_ticks.clone(),
            acc[1].gk_scenario_ticks.clone(),
        ],
    })
}

fn mean_maps<'a>(maps: impl Iterator<Item = &'a Metrics>) -> Metrics {
    let mut sum: BTreeMap<String, (f64, u32)> = BTreeMap::new();
    for m in maps {
        for (k, v) in m {
            let e = sum.entry(k.clone()).or_insert((0.0, 0));
            e.0 += v;
            e.1 += 1;
        }
    }
    sum.into_iter()
        .map(|(k, (s, n))| (k, s / f64::from(n)))
        .collect()
}

/// Assembles a config report from its seeds' reports.
fn config_report(cfg: &AnalyzeConfig, per_seed: Vec<SeedReport>, keep_per_seed: bool) -> ConfigReport {
    let mean_home = mean_maps(per_seed.iter().map(|r| &r.home));
    let mean_away = mean_maps(per_seed.iter().map(|r| &r.away));
    let mean_teams = mean_maps([&mean_home, &mean_away].into_iter());
    ConfigReport {
        id: cfg.id(),
        label: cfg.label(),
        command: cfg.command_line(),
        config: cfg.clone(),
        gameplay_version: psfc_sim::GAMEPLAY_VERSION.to_string(),
        final_hashes: per_seed.iter().map(|r| r.final_hash_hex.clone()).collect(),
        mean_match: mean_maps(per_seed.iter().map(|r| &r.match_metrics)),
        mean_home,
        mean_away,
        mean_teams,
        per_seed: if keep_per_seed { per_seed } else { Vec::new() },
    }
}

/// Default worker count: the machine's available parallelism.
pub fn default_jobs() -> usize {
    std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get)
}

/// Runs every (config, seed) match on at most `jobs` worker threads. Each match is independent
/// and deterministic, so the result does not depend on `jobs` or on scheduling; 11v11 matches
/// are queued first (longest first) to keep the workers busy to the end.
pub fn analyze_configs(
    cfgs: &[AnalyzeConfig],
    jobs: usize,
    keep_per_seed: bool,
) -> Result<Vec<ConfigReport>, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let mut tasks: Vec<(usize, u64)> = cfgs
        .iter()
        .enumerate()
        .flat_map(|(ci, c)| (0..u64::from(c.seeds.max(1))).map(move |i| (ci, c.seed_base + i)))
        .collect();
    tasks.sort_by_key(|&(ci, _)| u8::from(!matches!(cfgs[ci].format, FormatKind::ElevenASide)));
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<SeedReport, String>)>> = Mutex::new(Vec::with_capacity(tasks.len()));
    let workers = jobs.clamp(1, tasks.len().max(1));
    let panicked = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(ci, seed)) = tasks.get(k) else {
                        break;
                    };
                    let r = analyze_seed(&cfgs[ci], seed);
                    done.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((k, r));
                })
            })
            .collect();
        // Join every worker (no short circuit) before looking at the outcome.
        let failed: Vec<bool> = handles.into_iter().map(|h| h.join().is_err()).collect();
        failed.contains(&true)
    });
    if panicked {
        return Err("analysis thread panicked".to_string());
    }
    let mut done = done.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
    done.sort_by_key(|(k, _)| *k);
    let mut per_cfg: Vec<Vec<SeedReport>> = vec![Vec::new(); cfgs.len()];
    for (k, r) in done {
        per_cfg[tasks[k].0].push(r?);
    }
    Ok(cfgs
        .iter()
        .zip(per_cfg)
        .map(|(c, mut seeds)| {
            seeds.sort_by_key(|s| s.seed);
            config_report(c, seeds, keep_per_seed)
        })
        .collect())
}

/// The configs of a named preset (`--seeds`, `--seed-base` and `--minutes` apply to all).
pub fn preset_configs(name: &str, seeds: u32, seed_base: u64, minutes: u32) -> Result<Vec<AnalyzeConfig>, String> {
    use CpuDifficulty::{Amateur, Legendary, Professional, SemiPro, WorldClass};
    let mk = |format, home_difficulty, away_difficulty, home_autopilot, away_autopilot| AnalyzeConfig {
        format,
        seeds,
        seed_base,
        minutes,
        home_difficulty,
        away_difficulty,
        home_autopilot,
        away_autopilot,
    };
    let formats = [FormatKind::FiveASide, FormatKind::ElevenASide];
    Ok(match name {
        "baseline" => vec![
            mk(FormatKind::FiveASide, WorldClass, WorldClass, false, false),
            mk(FormatKind::FiveASide, Professional, Professional, false, false),
            mk(FormatKind::ElevenASide, Professional, Professional, false, false),
            // Round 4: human-side code paths (auto-switch, controlled player, teammate contain).
            mk(FormatKind::FiveASide, WorldClass, WorldClass, true, false),
            mk(FormatKind::ElevenASide, Professional, Professional, true, false),
        ],
        // Round 6: CPU vs CPU at the same level, every level, both formats.
        "levels" => formats
            .iter()
            .flat_map(|&f| CpuDifficulty::ALL.map(|d| mk(f, d, d, false, false)))
            .collect(),
        // Round 6: each adjacent pair and Legendary vs Amateur, both orientations so home
        // advantage cancels (higher level at home first).
        "ladder" => formats
            .iter()
            .flat_map(|&f| {
                [(Amateur, SemiPro), (SemiPro, Professional), (Professional, WorldClass), (WorldClass, Legendary), (Amateur, Legendary)]
                    .into_iter()
                    .flat_map(move |(lo, hi)| [mk(f, hi, lo, false, false), mk(f, lo, hi, false, false)])
            })
            .collect(),
        // Round 6: one auto-piloted (human code path) side against a CPU side of the same level,
        // and the mirror.
        "parity" => formats
            .iter()
            .flat_map(|&f| {
                [Professional, WorldClass]
                    .into_iter()
                    .flat_map(move |d| [mk(f, d, d, true, false), mk(f, d, d, false, true)])
            })
            .collect(),
        o => {
            return Err(format!(
                "unknown --preset '{o}' (expected baseline, levels, ladder or parity, or a comma-separated list)"
            ))
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Definitions
// ---------------------------------------------------------------------------------------------

pub fn metric_definitions() -> BTreeMap<String, String> {
    let d: &[(&str, &str)] = &[
        ("general.sampling", "The sim is ticked at 60 Hz with both controllers set to SideController::Cpu(difficulty) and idle external input; MatchState is sampled after every tick. 'Open play' = MatchPhase::OpenPlay. Per-player deltas only use pairs of consecutive open-play ticks with the same footballer in the slot; sent-off players are skipped. Coordinates are metres, x along the pitch, own goal line at x = -attack_sign(second_half_swapped) * pitch_length/2."),
        ("general.phase", "Per side and open-play tick: 'attacking' if ball.owner is that side, else (ball loose) if ball.last_touch_team is that side; 'defending' if the owner / last toucher is the opponent; ticks with no owner and no last touch are excluded from phase metrics."),
        ("general.means", "mean_home / mean_away are means over seeds; mean_teams is the mean of mean_home and mean_away (for *_max keys this is a mean of per-match maxima)."),
        ("match.goals", "Final score for the side."),
        ("match.shots", "Sum of PlayerMatchStats.shots over all players who appeared (starters + subs)."),
        ("match.shots_on_target", "Sum of PlayerMatchStats.shots_on_target (the sim rolls this back on blocks/woodwork misses)."),
        ("match.possession_pct", "100 * possession_ticks[side] / (possession_ticks[home] + possession_ticks[away]) as kept by the sim."),
        ("match.offsides", "Count of MatchEventType::Offside events whose team is this side (the offending side)."),
        ("match.fouls", "Sum of PlayerMatchStats.fouls_committed."),
        ("match.passes_completed_pct", "100 * sum(passes_completed) / sum(passes_attempted)."),
        ("match(meta).goals_total / shots_total", "Both sides combined."),
        ("match(meta).open_play_minutes", "Open-play ticks / 3600."),
        ("match(meta).open_play_pct_of_ticks", "Open-play ticks as % of all simulated ticks (includes kick-offs, set pieces, celebrations, half time)."),
        ("final_hashes", "MatchSimulation::state_hash() after the final tick, one per seed, hex. Identical hashes on a rerun prove determinism; any sim change will change them."),
        ("gk.pct_outside_6yd", "% of open-play ticks where the GK (slot 0) is outside the goal area: depth from own goal line > 5.5 m OR |y| > goal_width/2 + 5.5 m. Same FIFA goal-area geometry for 5v5 and 11v11 (MatchFormat has no goal-area field)."),
        ("gk.pct_outside_box", "% of open-play ticks where the GK is outside the penalty area: depth > penalty_box_depth OR |y| > penalty_box_width/2 (from MatchFormat)."),
        ("gk.rush_count / gk.rush_per_10min", "Rush event = open-play tick where the GK was inside the goal area on the previous open-play tick, is outside it now, and dot(gk.vel, ball.xy - gk.pos) > 0 (moving toward the ball). Per 10 min = count * 10 / open-play minutes."),
        ("gk.excursion_mean_s / gk.excursions_gt1s_per_10min", "Excursion = maximal run of consecutive open-play ticks with the GK outside the goal area (ended by re-entering or by open play stopping; one still open at full time is dropped). Mean duration in seconds, and the rate of excursions longer than 1 s per 10 open-play minutes (filters edge flicker out of rush counts)."),
        ("gk.line_dist_mean_m / gk.line_dist_max_m", "GK distance |gk.x - own_goal_x| in metres over open-play ticks (mean / max)."),
        ("gk.dive.per_10min / gk.dive.count", "Round 5. A dive starts on a sampled tick (every phase, not only open play) on which a player of the side (in practice the GK slot) is in PlayerActionState::Diving and was not on the previous tick's dive track. Count per match and per 10 open-play minutes."),
        ("gk.dive.duration_mean_ticks / duration_max_ticks", "Dive duration = ticks from the first Diving tick to the first following tick that is not Diving (Cooldown, Normal after the kickoff reset, ...): the time the keeper is committed to the dive. Mean over the side's dives and match maximum. Dives still Diving at full time are closed at the final tick."),
        ("gk.dive.down_mean_ticks / down_max_ticks", "Diving ticks with z <= 40 mm (on the turf; before round 5 this was the sim's dive-exit gate, since round 5 the dive runs its kind's table length and lands at its ground-contact edge), per dive; mean and match maximum."),
        ("gk.dive.to_normal_mean_ticks", "Ticks from the first Diving tick until the player is next in PlayerActionState::Normal (Diving + Cooldown + any other non-Normal action in between); mean over dives. A dive not back in Normal at full time counts up to the final tick."),
        ("gk.dive.gt90_count", "Dives whose duration (as in duration_mean_ticks) exceeds 90 ticks, per match. Before round 5 that was the GoalScored celebration length, so it flagged dives frozen by the celebration; since round 5 a full-extension dive is 96 ticks by design (DIVE_TOTAL_TICKS[3]), so this now counts those and the frozen signals are frozen_ticks and reset_by_kickoff_pct."),
        ("gk.dive.frozen_ticks / frozen_ticks_per_10min", "Ticks on which a diving player (between his dive start and his return to Normal) is in Diving, GettingUp or Cooldown while the phase is MatchPhase::GoalScored AND his action state is identical to the previous sampled GoalScored tick (the counter did not advance). Before round 5 tick() returned early in that phase so every such tick counted; since round 5 the lifecycle keeps counting down, so this is the frozen-keeper time proper. Per match, and per 10 open-play minutes."),
        ("gk.dive.in_goal_scored_pct", "% of dives with at least one Diving tick sampled while the phase is GoalScored (the dive runs into the goal celebration)."),
        ("gk.dive.reset_by_kickoff_pct", "% of dives whose Diving state ended on a tick right after a GoalScored tick (the next phase's kickoff arrangement reset the action to Normal): the keeper never got up on his own during the celebration. Expected to drop to 0 once dives keep running during GoalScored."),
        ("collisions.depth.mean_cm / max_cm", "Round 5. Conditional means in gk.dive.* and collisions.depth.* (*_mean_*) are omitted from a match with no samples, so seed means average over the matches that have them. Match-level (identical in both side maps). Penetration depth = 0.8 m - centre distance, in cm, over every overlapping on-pitch pair (both teams, GKs included) on every open-play tick (the same pair-ticks as collision.any.depth_*): mean and match maximum."),
        ("collisions.depth.ticks_gt5cm_per_10min / ticks_gt10cm_per_10min", "Open-play ticks with at least one pair deeper than 5 cm / 10 cm, per 10 open-play minutes."),
        ("collisions.depth.jostle_pair_ticks_per_10min", "Round 5. Pair-ticks of a mutual jostle (PlayerState::jostle_partner pointing at each other, jostle_ticks < 90: 60 open + 30 cooldown) whose centres are closer than 0.8 m. Such a pair rests at 0.58 m by design (2 x JOSTLE_RADIUS_MM) and ramps back to 0.8 m over the cooldown (avoidance::jostle_pair_dist_mm), so every collision.* and collisions.depth.* measure judges it against that distance instead of 0.8 m; this key shows how much legal shoulder contact was excluded that way."),
        ("collisions.depth.carrier_ticks_gt5cm_per_10min / carrier_ticks_gt10cm_per_10min", "Same, counting only pairs one of whose bodies is the ball carrier (MatchState.ball.owner on that tick; no carrier while the ball is loose or in flight)."),
        ("collisions.depth.running_ticks_gt5cm_per_10min / running_ticks_gt10cm_per_10min", "Same as ticks_gt5cm / ticks_gt10cm, counting only pairs whose overlap episode began in running play (not on the first open-play tick after a stoppage; see restart_onset_episodes_per_10min): interpenetration produced by movement rather than by the restart arrangement."),
        ("collisions.depth.carrier_episode_mean_ticks", "Mean length in ticks of overlap episodes (a pair's maximal run of consecutive open-play ticks below 0.8 m, as collision.<class>.events_per_min) in which one body of the pair was the ball carrier on at least one tick."),
        ("collisions.depth.onset_closing_speed_mean_mps / _deep_mean_mps / _shallow_mean_mps", "Closing speed at overlap onset (first tick of an episode): (v_a - v_b) . unit(p_b - p_a) with both bodies' velocities of the previous tick (which must be open play) and this tick's centre line, m/s, > 0 = approaching. Mean over running-play episodes (restart-onset episodes excluded), over those whose deepest tick exceeded 5 cm (deep), and over the others (shallow)."),
        ("collisions.depth.restart_onset_episodes_per_10min", "Overlap episodes already present on the first open-play tick after a stoppage (the restart arrangement placed the pair closer than 0.8 m; no approach velocity exists), per 10 open-play minutes. Excluded from the onset closing-speed means; their depths still count in mean_cm / max_cm / ticks_gt*."),
        ("gk.saves", "PlayerMatchStats.saves of the GK slot's footballer."),
        ("gk.catches / gk.parries / gk.tips_over", "MatchEventType::Save events for this side classified by detail text: 'catches' -> catch, 'tips' -> tip over, anything else -> parry."),
        ("gk.gathers", "Open-play ticks where ball.owner becomes (side, 0) after not being (side, 0) on the previous open-play tick (any GK gaining possession: catches, claims, picking up loose balls)."),
        ("gk.claims_non_save", "gk.gathers - gk.catches (possession gains that were not a shot catch: crosses, loose balls, back passes; approximate)."),
        ("gk.goals_conceded", "Opponent score increments (includes own goals)."),
        ("human.contact.ticks_per_10min", "Steering-authority round; human (autopilot) sides only. Open-play ticks on which the side's controlled outfield player (MatchState::controlled_idx) had an opponent closer than 0.82 m (the sim's 0.81 m shell plus 1 cm contact slop), per 10 open-play minutes."),
        ("human.contact.heading_dev_mean_deg", "Steering-authority round. Over those contact ticks whose pre-contact command (PlayerState::steer_debug.pre_contact: the velocity after the motion limits, before the non-penetration constraint, the hard-core response and the outcome ladder) is at least 0.5 m/s: mean angle in degrees between that command and the end-of-tick velocity. This is the heading change contact induces on the controlled player."),
        ("human.contact.heading_dev_p95_deg", "Steering-authority round. Nearest-rank 95th percentile of the angle in human.contact.heading_dev_mean_deg."),
        ("human.contact.forward_kept_mean", "Steering-authority round. Mean over the same ticks of (end-of-tick velocity . command) / |command|^2: the share of the command's speed kept along its own direction (1 = untouched)."),
        ("human.contact.reversal_ticks", "Steering-authority round. Count of those contact ticks on which the end-of-tick velocity points against the command (negative dot product): contact reversed the controlled player's heading. Must be 0."),
        ("human.contact_stumbles_per_10min", "Steering-authority round. The part of human.stumbles_per_10min that is a contact stumble from the body-contact outcome ladder (PlayerState::contact_stumble_ticks > 0 at onset; slowed, still steering); the rest are tackle falls (PlayerActionState::Stumbled)."),
        ("human.stumbles_per_10min", "Steering-authority round; human sides only. Stumble episodes that start while the player is the side's controlled player (PlayerActionState::Stumbled, or the human contact stumble PlayerState::contact_stumble_ticks > 0), per 10 open-play minutes."),
        ("human.stumble_mean_ticks", "Steering-authority round. Mean length in ticks of those stumble episodes (open-play ticks from onset until neither stumble state is active)."),
        ("gk.rebound_goals_conceded", "Round-5 fix. Goals conceded within 120 ticks (2 s) of this side's keeper's own parry or tip-over (MatchEventType::Save not classified as a catch): the rebound the keeper could not get up for."),
        ("gk.dive.live_ball_down_ticks / live_ball_down_ticks_per_10min", "Round-5 fix. Ticks the keeper spends in Diving or GettingUp while the ball is in open play, not in his hands, and within 4 m of him: time he is out of action with a live ball next to him. Per match and per 10 open-play minutes."),
        ("gk.dive.live_ball_down.<branch>_ticks_per_10min", "Keeper live-ball branch split of gk.dive.live_ball_down_ticks per 10 open-play minutes, by PlayerState::gk_recovery.branch on the tick: gather (GatherFromGround, hands on the way to a loose ball within reach), redive (a chained reflex dive from the ground at a follow-up shot), scramble (ScrambleUp: live ball within 4 m but out of reach), dead_ball (everything else, mainly the uncut airborne phase of the dive). gather + redive + scramble + dead_ball = live_ball_down_ticks_per_10min; airborne is the subset of dead_ball ticks in the dive proper (Diving before its ground-contact edge: launch, flight and landing, which the branch never cuts)."),
        ("gk.catch_share_pct", "gk.catches / (gk.catches + gk.parries + gk.tips_over) * 100 (MatchEventType::Save events); omitted from a match without saves. Report target 55-70 % (FIFA 10-14 keepers caught most saves)."),
        ("gk.parry_central_rest_pct", "% of this keeper's parries (Save events classified as parry, including blocks off his body on the ground) whose ball comes to rest in the central channel, or goes in: the ball is followed from the save until it is owned, touched by anyone, slower than 1 m/s, out of open play or 240 ticks old; central = a goal conceded meanwhile, or at that moment within 6 m of the goal line and between the posts. Omitted without parries. Report target <= 15 %."),
        ("gk.goals_conceded_gk_gt3m_off_line", "Conceded goals where the GK's distance from his own goal line at the tick of the scoring side's last Shot event (within 10 s before the goal) was > 3 m."),
        ("gk.goals_conceded_no_shot_found", "Conceded goals with no Shot event by the scoring side in the preceding 10 s (own goals, deflections); excluded from the line-distance check."),
        ("gk.line_dist_at_conceded_shot_mean_m", "Mean GK line distance at the attributed shot tick over conceded goals with a shot found."),
        ("gk.scenario_switches_per_10min / gk.scenario_distinct_values", "Only present when a GK scenario field exists in the public state: the first serde key of the GK PlayerState (then of MatchState; per-side arrays indexed by side) containing 'scenario', 'gk_mode', 'keeper_mode' or equal to 'gk_state'. Switches = open-play ticks where the serialized value differs from the previous sample (MatchState fields are sampled every 30 ticks). seed reports also list ticks per value."),
        ("shape.<phase>.pct_of_open_play", "% of the side's open-play ticks classified in that phase."),
        ("shape.<phase>.anchor_dist_m.<role>", "Mean distance in metres between each player and psfc_sim::ai::world_anchor_for_player(state, side, idx, 0) (static formation slot, no shift) by PlayerRole."),
        ("shape.<phase>.anchor_dist_shape_m.<role>", "Same for outfielders after subtracting the outfield block's mean x-offset from anchors on that tick: measures loss of shape independent of the whole team pushing up / dropping as a unit."),
        ("shape.<phase>.bbox_area_m2 / bbox_depth_m / bbox_width_m", "Axis-aligned bounding box of on-pitch outfielders (GK excluded): depth = x-extent, width = y-extent, area = depth * width."),
        ("shape.defending.line_x_variance_m2 / line_x_std_m", "Population variance (and std dev) of x of the back line while defending. Back line = outfielders with role Defender; if fewer than 2 (5v5 1-2-1 has one), the 2 outfielders with the deepest base_anchor_permille.x."),
        ("shape.defending.pct_outfield_behind_ball", "Mean % of the side's outfielders strictly goal-side of the ball ((x - ball.x) * attack_sign < 0) while defending."),
        ("shape.defending.swarm2_pct / swarm3_pct", "% of defending ticks where the opponent owns the ball (a carrier exists) with >= 2 (>= 3) of this side's outfielders within 1.6 m of the carrier."),
        ("move.heading_change_pct.<bucket>", "Per player per consecutive open-play tick pair with speed > 1 m/s on both ticks: |angle between vel_t-1 and vel_t| bucketed 0-10, 10-45, 45-90, >90 degrees; % of samples. All on-pitch players incl. GK."),
        ("move.turn_rate_mean_deg_per_s", "Mean of the per-tick heading change (degrees) * 60 over the heading-histogram samples (speed > 1 m/s on both ticks)."),
        ("move.lateral_accel_mean_mps2", "Mean |cross(vel_t-1, vel_t)| / |vel_t-1| * 60 over the same samples: velocity change perpendicular to the previous heading (m/s^2)."),
        ("move.reversals_per_player_min", "Count of those samples with dot(vel_t, vel_t-1) < 0, divided by player-minutes (all consecutive open-play player-ticks / 3600)."),
        ("move.accel_mean_mps2", "Mean |vel_t - vel_t-1| * 60 over all consecutive open-play player-tick pairs (m/s^2)."),
        ("move.accel_gt10_pct", "% of those player-tick pairs with |vel_t - vel_t-1| * 60 > 10 m/s^2 (roughly above a sprinter's peak acceleration)."),
        ("move.accel_from_pos_mean_mps2", "Same as accel_mean_mps2 but from the second difference of positions over three consecutive open-play ticks (|(p_t - p_t-1) - (p_t-1 - p_t-2)| * 3600): what the renderer actually sees, independent of the vel field."),
        ("move.speed_oscillation_pct", "Over three consecutive open-play ticks where both speed changes exceed 0.05 m/s: % where the speed change flips sign (speed up / slow down / speed up sawtooth). A smooth accelerate-cruise-decelerate profile scores near 0."),
        ("move.dspeed_max_mps_per_tick", "Max ||vel_t| - |vel_t-1|| over the match (m/s per tick)."),
        ("collision.<class>.ticks_per_min", "Round 3. Pair classes: any (every on-pitch pair, both teams, GKs included), teammate (pairs of this side's players only), opponent (home-away pairs). An overlap is a pair whose centres are closer than 0.8 m (the sim's min_sep = 2 x 0.4 m body radius) on an open-play tick, sampled after the sim's separation pass. ticks_per_min = open-play ticks with at least one overlapping pair of the class / open-play minutes. 'any' and 'opponent' are match-level and identical in the home and away maps; 'teammate' is the side's own pairs, so match any = home teammate + away teammate + opponent for events."),
        ("collision.<class>.ticks_gt1cm_per_min", "Open-play ticks with at least one pair of the class overlapping by more than 1 cm (centre distance < 0.79 m), per open-play minute. The state is sampled after the sim's separation pass, which leaves resolved pairs at 0.8 m minus fixed-point rounding (resting contact); this variant counts only residual penetration the pass did not resolve."),
        ("collision.correction_vel_corrected_pct / corrected_p50_mps / corrected_p99_mps / max_mps", "Same samples restricted to corrected ones (> 0.01 m/s; fixed-point noise is ~1e-7 m/s): % of samples corrected, nearest-rank p50 / p99 of the corrected samples, and the match maximum over all samples. Contact is rare, so the unconditional p50/p95 are ~0 and the conditional ones characterise the push-out itself."),
        ("collision.<class>.events_per_min","Overlap episodes per open-play minute: a pair's maximal run of consecutive open-play ticks below 0.8 m counts once (runs are cut when open play stops)."),
        ("collision.<class>.depth_mean_m / depth_max_m", "Overlap depth 0.8 m - centre distance over all overlapping pair-ticks of the class: mean, and maximum over the match."),
        ("collision.<class>.stuck_pairs / stuck_mean_ticks", "Stuck pair = overlap episode lasting more than 10 consecutive open-play ticks (no relative-speed condition). Count per match and mean episode length in ticks (60 ticks = 1 s; 0 when there are none)."),
        ("collision.correction_vel_p50_mps / p95 / p99 / pct_gt_0_3", "Position-correction velocity per player per consecutive open-play tick pair: |(pos_t - pos_t-1) * 60 - vel_t| in m/s, all on-pitch players incl. GK. vel_t is the published end-of-tick velocity, which the sim integrated (pos += vel * dt) before the separation pass, so with no contact the value is 0 apart from touchline clamps; with contact it is push-out displacement / dt minus the separation pass's own velocity impulse/slip (both act along the contact, so this is a lower bound of the pure push-out speed). Nearest-rank percentiles over the match; pct_gt_0_3 = % of samples above 0.3 m/s (the research report's p99 target)."),
        ("coord.dual_chaser_ticks_per_min / dual_chaser_pct_of_loose", "Open-play ticks with ball.owner == None (includes passes and shots in flight) on which >= 2 of this side's on-pitch players (GK included) are within 8 m of the ball (xy) and closing on it at > 1.5 m/s (vel . unit(ball - pos)); per open-play minute, and as % of loose-ball ticks."),
        ("coord.max_simultaneous_chasers", "Maximum number of this side's players meeting the chaser condition on one loose-ball tick."),
        ("coord.engagers3_ticks_per_min / engagers3_pct_of_carrier_ticks", "Open-play ticks where the opponent owns the ball and >= 3 of this side's outfielders are within 2.5 m of the carrier; per open-play minute, and as % of ticks with an opposing carrier (same denominator as swarm3_pct)."),
        ("coord.cruise_over72_pct", "Over outfielder-ticks of eligible players (not the ball carrier, more than 8 m from the ball, and not one of the side's two outfielders closest to the ball, ties by slot): % with speed > 0.72 * top speed. Top speed approximates the sim's step_all_players at full stamina with full sprint throttle and no carrier/jockey/direction penalty: (5.45 + 0.026 * pace) m/s * 1.220 (every format, avoidance::MAX_SPRINT_BONUS_PM); stamina, the facing-alignment scale and run boosts are ignored, so a tired player's real top speed is lower than assumed (the metric is a lower bound on violations)."),
        ("move.side_flips_per_player_min", "Per player, over the heading-histogram samples (speed > 1 m/s on both ticks): lateral component l_t = cross(vel_t-1, vel_t) / |vel_t-1| (m/s, sign = turning left/right of the previous heading). A side flip is a sample whose l_t and the previous tick's l_t-1 are both above 0.02 m/s in magnitude with opposite signs (avoidance oscillation). Count / player-minutes."),
        ("move.heading_change_p95_deg_per_tick_gt3mps", "95th percentile (nearest rank) of the per-tick heading change |angle(vel_t-1, vel_t)| in degrees, over player-tick pairs with speed > 3 m/s on both ticks."),
        ("shape.<phase>.length_m / width_m / stretch_m", "Round 3 team shape over on-pitch outfielders (GK excluded): length = x extent, width = y extent (same numbers as bbox_depth_m / bbox_width_m, named after the literature), stretch index = mean distance of outfielders to their centroid. Phase attacking = in possession, defending = out of possession (general.phase). Peer-reviewed 11v11 envelope: length 31-46 m, width 35-48 m, stretch 7-16 m; there is no published 5v5 envelope."),
        ("shape.<phase>.nearest_mate_mean_m / nearest_mate_p10_m", "For every on-pitch outfielder and tick of the phase, distance to the nearest other outfielder of the same side; mean and 10th percentile (nearest rank)."),
        ("aerial.jumps_outfield / aerial.jumps_gk","Count of z going from <= 0 to > 0 between consecutive open-play ticks (outfielders / GK; GK dives that leave the ground count)."),
        ("aerial.max_airborne_outfield", "Max number of the side's outfielders with z > 0 on one open-play tick."),
        ("general.autopilot", "Round 4. --home-controller / --away-controller autopilot sets that side to SideController::Human and, before every tick, feeds it psfc_sim::ai::suggest_cpu_input(sim.state(), side, difficulty) (the side-effect-free CPU input, computed from the state after the previous tick, i.e. one tick of input latency; the other side's frame is idle and ignored). This drives the human-side paths (auto-switch, controlled player, teammate contain) that CPU-vs-CPU never runs; the frame is tagged RESERVED_VIRTUAL_USER_FLAG, so the controlled player's movement intent is the virtual user's (AI command filter, full avoidance), as on a CPU side, while a person's stick is never filtered. Config ids/labels name such a side 'autopilot-<difficulty>'; CPU-only ids are unchanged. Final hashes are deterministic: the unit test autopilot_match_is_deterministic runs the same autopilot config twice and asserts identical state_hash."),
        ("general.turnover", "Round 4. A turnover against side L happens on the open-play tick t0 on which the opponent O becomes ball.owner while the previous open-play owner was a player of L whose last owned tick is at most 120 ticks (2 s) earlier, with no stoppage in between (any non-open-play tick clears the last owner). So the ball goes from L to O directly (tackle, interception of a pass, keeper claim of a shot or cross) or after a loose spell of at most 2 s; a loose ball contested for longer, and restarts (throw-ins, goal kicks, free kicks), are not turnovers. A transition episode for L starts at t0 and ends at the first of: a stoppage, L owning the ball again, or t0 + 15 s. All trans.* metrics are in the losing side's map."),
        ("trans.count_per_10min", "Turnovers suffered by the side (general.turnover) per 10 open-play minutes."),
        ("trans.time_to_shape_s / time_to_shape_capped_pct / time_to_shape_excluded_pct", "Seconds from t0 to the first episode tick on which at least 80% of the side's on-pitch outfielders are either within 5 m of psfc_sim::ai::defensive_shape_anchor(state, side, idx) (the defensive-block slot the AI is assigned, ball-relative via the team memory's ref_ball; falls back to the static slot for unassigned players) or strictly goal-side of the ball ((x - ball.x) * attack_sign < 0). Episodes reaching 15 s without it score 15 s and count as capped (capped_pct = % of scored episodes). Episodes that end earlier by a stoppage or by the side regaining the ball, before reaching shape, are not scored (excluded_pct = % of all turnovers). The tick t0 itself is checked (0 s = already in shape)."),
        ("trans.in_shape_at_turnover_pct", "% of scored time_to_shape episodes (defensive_shape_anchor variant) already in shape on the turnover tick t0 (time 0 s). A high value means the criterion is met by position at the moment of the loss (players already goal-side of the ball), not by a recovery run."),
        ("trans.time_to_shape_static_s /_static_capped_pct / _static_excluded_pct", "Same with the static formation slot world_anchor_for_player(state, side, idx, 0) instead of defensive_shape_anchor: a reference that does not depend on the AI's own block logic, for before/after comparisons across AI changes."),
        ("trans.pct_outfield_behind_ball_at_3s / _at_6s", "% of the side's on-pitch outfielders strictly goal-side of the ball at exactly t0 + 3 s (180 ticks) and t0 + 6 s (360 ticks), over episodes still running at that tick (no stoppage, not regained)."),
        ("trans.forward_recovery_speed_mps_0_5s / forward_sprint_share_0_5s", "Over episode ticks t0 .. t0 + 5 s (exclusive) and the side's on-pitch players with PlayerRole::Forward: mean |vel| (m/s), and % of those player-ticks with |vel| > 6 m/s."),
        ("trans.mid_recovery_speed_mps_0_5s / mid_sprint_share_0_5s", "Same for PlayerRole::Midfielder."),
        ("trans.forward_sprint_share_0_5s_7mps / mid_sprint_share_0_5s_7mps", "Round 4 (area T). Same as forward_sprint_share_0_5s / mid_sprint_share_0_5s with the threshold at 7.0 m/s (25.2 km/h, the literature's sprint band) instead of 6 m/s, which coincides with the sim's 70% class-3 cruise cap and so counted capped jogging as sprinting."),
        ("trans.outfield_stamina_end_permille", "Round 4 (area T). Mean stamina_permille of the side's on-pitch outfielders on the last open-play tick of the match (the cost guard for pressing / recovery-sprint urgency)."),
        ("coord.mark_steal_per_defender_min", "Round 4 (area T). Changes of a defender's mark target (TeamAiMemory::mark_of goes from opponent A to a different opponent B, both not AI_NONE) while A is still within 1.35 x the marking zone (9 m in 11v11, 7 m in 5v5) of the defender's position, per defender-minute; defender-minutes count on-pitch outfielder ticks of open play while the opponent owns the ball. The FIFA 12 'steal' failure mode."),
        ("trans.forwards_staying_high_mean", "Mean number of the side's on-pitch Forwards ahead of the ball ((x - ball.x) * attack_sign > 0) at t0 + 6 s, over episodes still running then (rest offence kept high)."),
        ("trans.counterpress_pct", "% of turnovers after which the side owns the ball again within 6 s (t0 + 360 ticks) with no stoppage in between."),
        ("general.support", "Round 4. Support metrics are sampled on open-play ticks where an outfielder (slot != 0) of the side is ball.owner (carrier ticks). Open lane to a teammate: no on-pitch opponent (GK included) within 1.5 m of the segment carrier -> teammate. Offside: mirrors the sim's is_player_offside_at_pass: offsides_enabled, teammate (not the GK) past the offside-zone line (halfway in 11v11, +half_length/3 in 5v5 Rush), more than 0.15 m ahead of the ball and more than 0.2 m ahead of the second-last on-pitch opponent (GK included), all along the attacking axis (this is the task's 'ahead of the second-last opponent' rule with the sim's own zone, ball and tolerance conditions, so it matches what the referee would flag). Open option: an outfield teammate 6-30 m from the carrier with an open lane and not offside."),
        ("support.open_options_mean / open_options_p10 / ticks_with_le1_option_pct", "Number of open options per carrier tick: mean, 10th percentile (nearest rank) across carrier ticks, and % of carrier ticks with 0 or 1 open option."),
        ("support.nearest_option_dist_m", "Mean distance carrier -> nearest open option, over carrier ticks with at least one open option."),
        ("support.forward_options_mean", "Mean number of open options at least 3 m ahead of the carrier along the attacking axis ((x_mate - x_carrier) * attack_sign >= 3)."),
        ("support.runs_in_behind_per_10min", "Per outfielder other than the owner, on open-play ticks while his side owns the ball (any owner incl. GK), against the line L = second-last opponent's x along the attacking axis on that tick: a run counts when the player was at or behind L on an earlier such tick (armed) and is now ahead of L with |vel| > 5 m/s. Since the work-area-3 second pass, the ticks of the side's own pass in flight also count for the pass's intended receiver (the other players' states are held), and so does the reception tick on which that receiver becomes the owner. After crossing (counted or not) he must drop more than 1 m behind L to be armed again; losing possession or a stoppage disarms everyone. Count per 10 open-play minutes."),
        ("support.run_abandon_per_10min", "Round 4 (work area 3). Committed runs abandoned per 10 open-play minutes: a run role in the sim's TeamAiMemory (run_role / run_since: penetrate, support-from-behind, box, decoy, called) that ends or is replaced fewer than 60 ticks after it began, on an open-play tick on which the opponent does not own the ball, the ball is not loose (no owner and no pass of the side in flight), and the runner neither owns it nor is the intended receiver of the side's pass in flight. Runs ended by a stoppage (non-open-play tick), by possession loss, or by receiving the ball are not abandons (FIFA 12's 'change their minds three or four times' failure)."),
        ("support.releases_per_10min", "Round 4 (work area 3). Releases of committed runners per 10 open-play minutes: a CPU pass decision selecting a committed runner (TeamAiMemory::run_release with a new run_release_tick), or a ground or through pass of the side (the passer's recent_kick_kind 1 or 2; lofted switches excluded) launched toward a penetrate or called runner (run_role 1 or 5) that no CPU release of the same runner preceded within 60 ticks."),
        ("support.release_pass_completed_pct", "% of passes launched toward a released / committed runner (as counted for releases_per_10min) whose next open-play owner is that runner; an opponent owning it, another teammate collecting it, or a stoppage (offside, out of play) before any owner is a failure."),
        ("support.cluster_pct", "% of carrier ticks where two outfield teammates other than the carrier are within 4 m of each other and both within 15 m of the carrier."),
        ("support.width_m / support.depth_m", "y-extent / x-extent of the side's on-pitch outfielders (carrier included) on carrier ticks, mean."),
        ("support.carrier_pct_of_open_play", "Carrier ticks as % of the side's open-play ticks (sample size of the support metrics)."),
        ("support.pass_target_open_pct / passes_completed_tracked", "From the event stream plus owner transitions (the sim's Pass event carries no receiver): a MatchEventType::Pass of the side within 2 ticks after its last carrier tick starts a pass by that carrier, remembering which teammates (GK included, no distance band) had an open, non-offside lane on that last carrier tick. The pass is completed when the next open-play owner is a teammate other than the passer; any other next owner, or a stoppage, ends it. pass_target_open_pct = % of completed passes whose receiver had an open lane at the moment of the pass; passes_completed_tracked = their count per match (open-play passes only; Pass events also cover clearances, which count when a teammate collects them; set-piece passes are not tracked)."),
        ("move.side_flips_by_class.<c>_per_player_min / _share_pct", "Round 4. Side flips (move.side_flips_per_player_min) split by psfc_sim::ai::move_priority(state, side, idx) on the tick of the flip (0 carrier / elected chaser / committed keeper, 1 engager or human-controlled, 2 tactical mover, 3 idle / cruising / yielding; outside a fresh plan everyone but the carrier reads 2). per_player_min = flips in class c / player-minutes spent in class c (all consecutive open-play player-tick pairs whose current tick is in class c); share_pct = % of all the side's flips that occurred in class c."),
        ("move.class_time_pct.<c>", "% of consecutive open-play player-tick pairs whose current tick has move_priority c (the exposure behind the per-class rates)."),
        ("move.side_flips_speed_lt3_per_player_min / _ge3_per_player_min", "Side flips split by the current tick's speed |vel_t| < 3 m/s or >= 3 m/s, each divided by the player-minutes spent in that speed band."),
        ("move.side_flips_schmitt_per_player_min", "Round 5 (WA1). Schmitt-band variant of move.side_flips_per_player_min over the same samples: a per-player debounced side (left/right of the previous heading) changes only after the lateral component l_t has stayed beyond the opposite +-0.05 m/s band for 4 consecutive samples; each change from one side to the other counts one flip (the first side taken after a gap does not count; the state resets when a tick has no heading sample). Ignores sub-quantum tick-to-tick noise and counts weaving whose half-period is >= 4 ticks. Count / player-minutes."),
        ("move.side_flips_cause.<cause>_per_player_min", "Round 5 (WA1). Raw side flips (move.side_flips_per_player_min) split by the earliest steering stage whose own lateral component (versus the same previous-tick velocity) flipped sign with the same 0.02 m/s dead band on the same tick pair: desired = the desired velocity before local avoidance flipped (decision side: intent, target, input); sampler = the avoidance-selected velocity flipped while the desired one did not; filter = only the filtered command flipped; limiter = none of the three flipped (motion limits, turn limiter, contact constraint; also flips without fresh psfc_sim PlayerState::steer_debug diagnostics, e.g. scripted actions). Each divided by all player-minutes, so the four sum to the raw rate."),
        ("move.heading_sign_flips_per_player_min", "Over the heading-histogram samples (speed > 1 m/s on both ticks): signed heading change theta_t = atan2(cross(vel_t-1, vel_t), dot(vel_t-1, vel_t)) in degrees. A heading sign flip is a sample where |theta_t| > 1 deg and the previous consecutive sample's |theta_t-1| > 1 deg with opposite signs (left-right-left steering wobble, independent of the 0.02 m/s lateral dead band of side flips). Count / player-minutes."),
        ("aerial.headers (+ _shot/_clear/_pass)", "Outfielder with z > 0.14 m whose recent_kick_ticks rose versus the previous tick (a new contact); split by recent_kick_kind: 4/5 shot, 3 clearance/lob, else pass/flick."),
        // ---------------- Round 6 ----------------
        ("general.round6", "Round 6 (measurement round). Unless stated otherwise the round-6 keys are per side; *_per_10min = count * 10 / the side's open-play minutes (the match clock only runs in open play, so at --minutes 10 a per-10-minute rate equals the per-match count). Conditional means and shares are omitted from a match without samples, so seed means average over the matches that have them. Events are read on the tick they are emitted (MatchSimulation::drain_events after every tick, all phases); the state is sampled after the same tick."),
        ("general.pass_tracking", "Round 6. A tracked pass is a MatchEventType::Pass of the side emitted on an open-play tick whose previous tick was also open play (a kick-off or set-piece delivery is taken on the tick the phase turns OpenPlay, so those are restart passes, pass.restart_passes_per_10min) and launched with a pass in flight (BallState::pass_in_flight of that team, launched this tick, passer = the event's footballer). A Pass event with no pass in flight is a clearance (pass.clearances_per_10min). Its kind is the passer's PlayerState::recent_kick_kind on the launch tick: 1 ground, 2 through, 3 lofted (lob, cross, lofted through). It ends at the first of: a stoppage (incomplete); a Pass or Shot event by another player (a first-time kick: completed if a teammate kicked, intercepted if an opponent did); or an open-play tick with a ball owner (completed if a teammate other than the passer, intercepted if an opponent, incomplete if the passer himself). Deflections without ownership do not end it: the next owner decides, so a pass a defender touches on its way to a teammate counts as completed here, where Opta's completion ('goes to a teammate directly without a touch from an opposition player', Opta Analyst definitions) would not."),
        ("general.reception", "Round 6. A reception is an open-play tick on which ball.owner is an outfield player (slot != 0) of the opponent who is not the last owner seen in the current open-play stretch (a loose ball between the same player's touches is not a new reception; a stoppage clears the last owner)."),
        ("general.high_turnover", "Round 6. A turnover (general.turnover) won by this side whose new owner stands in his attacking half (x * attack_sign > 0) on the turnover tick t0 opens a 10 s (600-tick) punishing window, closed early by a stoppage (the goal tick itself still counts) or by the side's next high turnover."),
        ("general.contact_episode", "Round 6. A contact episode is a maximal run of consecutive open-play ticks on which a home-away pair of on-pitch players has centres closer than 0.82 m (the sim's 0.81 m contact shell plus 1 cm slop, as human.contact.*; a mutual jostle at 0.58 m counts), counted once on its first tick; a stoppage ends every episode."),
        ("def.tackle_attempts_per_10min", "Round 6. Onsets of PlayerActionState::Tackling or Sliding (a player whose action is a tackle or slide on an open-play tick and was not on the previous tick), plus won tackles (MatchEventType::Tackle) by a player who was in neither action on that or the previous tick (the AI's step-in claim, which has no tackle action), per 10 open-play minutes."),
        ("def.tackles_won_per_10min", "Round 6. MatchEventType::Tackle events of the side (the sim emits one when a tackle, slide or step-in wins or pokes the ball away), per 10 open-play minutes."),
        ("def.tackle_success_pct", "Round 6. 100 * tackles won / tackle attempts (as def.tackle_attempts_per_10min); omitted without attempts."),
        ("def.interceptions_per_10min", "Round 6. Opponent tracked passes (general.pass_tracking) that end intercepted by this side: the next owner, or the next player to kick the ball first time, is a player of this side. Per 10 open-play minutes."),
        ("def.interception_events_per_10min", "Round 6. The sim's own MatchEventType::Interception events of the side (a player gaining control while the opponent's pass is in flight), per 10 open-play minutes; for comparison with def.interceptions_per_10min."),
        ("press.closing_down_mean_s / closing_down_median_s", "Round 6. Closing-down time: for each opponent reception (general.reception), seconds from the reception tick until the first open-play tick on which the same opponent still owns the ball and at least one of this side's on-pitch players (keeper included) is within 2 m of him (0 if already within 2 m at the reception). Mean and median (nearest rank) over closed-down receptions. Receptions whose carrier lost or released the ball first are press.closing_down_unpressed_pct; episodes cut by a stoppage are dropped."),
        ("press.closing_down_unpressed_pct", "Round 6. % of resolved receptions (closed down + released) whose carrier released or lost the ball before any of this side's players came within 2 m."),
        ("press.receptions_per_10min", "Round 6. Opponent receptions (general.reception) per 10 open-play minutes: the sample size of the closing-down metrics."),
        ("press.pressure_share_pct", "Round 6. % of open-play ticks with an opposing outfield carrier (ball.owner, slot != 0) on which at least one of this side's on-pitch players (keeper included) is within 2 m of him."),
        ("pass.attempts_per_10min", "Round 6. Tracked open-play passes of the side (general.pass_tracking) per 10 open-play minutes."),
        ("pass.<kind>_share_pct", "Round 6. % of tracked passes by kind: ground (recent_kick_kind 1), through (2), lofted (3)."),
        ("pass.switch_share_pct", "Round 6. % of tracked passes whose intended target (PassInFlight::target_pos) is at least 50% of the pitch width across from the passer (|dy| >= 0.5 * pitch_width): the StatsBomb Open Data switch ('ball transitioned at least 50% of the pitch', StatsBomb Open Data Specification v1.1); scaled to the format's pitch width. Switches are also counted in their kind."),
        ("pass.forward_share_pct", "Round 6. % of tracked passes whose passer-to-target direction is within 75 degrees of the attacking direction (dx > 0 along attack_sign and atan2(|dy|, dx) < 75 deg); sideways is 75-105 deg as in the Opta-based augmented possession framework (Liverpool John Moores University research repository, 'Creating an augmented possession framework to evaluate phases of play')."),
        ("pass.mean_length_m", "Round 6. Mean distance (m) from the passer to the pass's intended target_pos over tracked passes (the intended, not the travelled, length)."),
        ("pass.completion_pct / pass.intercepted_pct", "Round 6. % of tracked passes completed / intercepted (general.pass_tracking). Unlike match.passes_completed_pct (the sim's own PlayerMatchStats counters over every pass, restarts included) this covers open-play passes only."),
        ("pass.completion.<kind>_pct / pass.completion.switch_pct", "Round 6. Completion % of tracked passes of that kind (ground, through, lofted) and of switches; omitted for a kind with no attempts."),
        ("pass.clearances_per_10min / pass.restart_passes_per_10min", "Round 6. Pass events with no pass in flight (the sim's clearances and headed clearances) and Pass events launched from a restart (kick-off, throw-in, corner, free kick, goal kick), per 10 open-play minutes; neither is a tracked pass."),
        ("shot.count / shot.per_10min", "Round 6. MatchEventType::Shot events of the side (foot shots and headers; penalties included), per match and per 10 open-play minutes."),
        ("shot.sot_pct", "Round 6. 100 * match.shots_on_target / match.shots (the sim's PlayerMatchStats counters, which roll back on blocks and woodwork misses); omitted without shots."),
        ("shot.mean_distance_m", "Round 6. Mean distance (m) from the shot origin (BallState::shot_origin on the shot tick, else the shooter's position) to the centre of the attacked goal."),
        ("shot.xg / xg_per_10min / xg_per_shot", "Round 6. Expected goals summed over the side's Shot events (per match, per 10 open-play minutes, and per shot). Per shot: 0.8 for a penalty (the shot taken from a SetPiece PenaltyKick phase on the previous tick); otherwise the open-play logistic model of D. Sumpter's Soccermatics course, lesson 2 'Fitting the xG model' (soccermatics.readthedocs.io), fitted on the 8,451 non-penalty shots of Wyscout's public Premier League 2017/18 event data (Pappalardo et al. 2019, 'A public data set of spatio-temporal match events in soccer competitions', Scientific Data 6:236): xG = 1 / (1 + exp(-L)), L = 0.5103 + 0.6338 a - 0.2798 d + 0.1243 x - 0.0300 c + 0.0014 x^2 + 0.0041 c^2 - 0.1251 a x, where x = distance from the attacked goal line (m, clamped to 0.1-40 m, the model's fitted region), c = |y| (m from the long axis), d = sqrt(x^2 + c^2) and a = the angle (rad) the goal mouth subtends at the shot (atan(w x / (x^2 + c^2 - w^2 / 4)), + pi when negative, w = goal width 7.32 m). Headers use the same model (the course fits them separately as an exercise), so headed xG is overstated."),
        ("shot.goals_per_shot", "Round 6. The side's goals (final score, own goals by the opponent included) / match.shots; omitted without shots."),
        ("shot.outside_box_pct", "Round 6. % of the side's shots whose origin is outside the attacked penalty area (MatchFormat penalty_box_depth / width)."),
        ("shot.penalties", "Round 6. Shots taken as penalty kicks, per match."),
        ("punish.high_turnovers_won_per_10min", "Round 6. Turnovers won in the opponent's half (general.high_turnover) per 10 open-play minutes."),
        ("punish.shots_within_10s_per_10min / goals_within_10s_per_10min", "Round 6. The side's Shot events / goals inside an open punishing window (general.high_turnover), per 10 open-play minutes: chances made from errors in the opponent's build-up."),
        ("punish.shot_pct_of_high_turnovers / goal_pct_of_high_turnovers", "Round 6. % of high turnovers whose window contains at least one shot / goal by the side ('how often chances after a defensive error are converted')."),
        ("ref.fouls / ref.fouls_per_10min", "Round 6. MatchEventType::Foul events whose team is this side (the offending side), per match and per 10 open-play minutes. Counts every Foul event (match.fouls counts PlayerMatchStats.fouls_committed, which the sim increments only for challenge fouls)."),
        ("ref.fouls.<kind>_per_10min", "Round 6. Foul events by kind (foul_kind in analytics.rs): from the referee's call on the event when it has one (MatchEvent::call.offence): challenge (tackle, sliding tackle, charge, challenge on a keeper holding the ball), holding_pushing (holding, sustained push), impeding (impeding with or without contact); otherwise from the detail text: double_touch (restart double-touch infringement), challenge ('Foul by ...' without a call), other."),
        ("ref.blue_cards / keeper_8s", "MatchEventType::BlueCard events (EA FC Rush sin bins) received by this side, and MatchEventType::KeeperEightSeconds events whose team is this side (its keeper held the ball over 8 s; the corner goes to the opponents), per match."),
        ("ref.yellow_cards / red_cards (+ _per_10min)", "Round 6. MatchEventType::YellowCard / RedCard events of the side (second yellows emit both), per match and per 10 open-play minutes."),
        ("ref.fouls_per_yellow", "Round 6. ref.fouls / ref.yellow_cards; omitted without a yellow card."),
        ("ref.penalties_awarded / penalties_conceded", "Round 6. MatchEventType::PenaltyKick events whose team is this side (awarded) / the opponent (conceded), per match."),
        ("ref.advantages_played", "Round 6. MatchEventType::Advantage events whose team is this side (advantage played for this side after an opponent foul), per match."),
        ("loose.longest_s / loose.stretches_over_10s", "Match-level (identical in both maps). The longest continuous stretch of open play (MatchPhase::OpenPlay) in which nobody owns the ball (BallState::owner is None), in seconds, and the number of such stretches of 10 s or more. A pass or shot in flight counts as loose. A real loose ball is contested within a few seconds; a stretch of tens of seconds means chasers are failing to take it (docs/loose-ball-orbit.md)."),
        ("contact.episodes_per_10min / off_ball_episodes_per_10min", "Round 6. Match-level (identical in both maps). Contact episodes (general.contact_episode) per 10 open-play minutes, and those in which neither body was the ball carrier (ball.owner) on the first tick."),
        ("contact.carrier_episodes_per_10min", "Round 6. Contact episodes whose first tick has this side's player as the ball carrier (the carrier being contacted); off-ball + home carrier + away carrier = all episodes."),
        ("contact.initiated_per_10min", "Round 6. Contact episodes initiated by this side: on the first tick, this side's body had the larger closing speed along the centre line (velocity . unit vector toward the other body, using the previous tick's velocities when that tick was open play; ties go to home). Home + away = all episodes."),
        ("contact.controlled_player_episodes_per_10min", "Round 6. Contact episodes involving the side's controlled player (MatchState::controlled_idx on the first tick; the human-controlled player on an autopilot side, the CPU's active player otherwise)."),
        ("gk.hands.holds / hold_mean_s / hold_max_s", "Round 6. A hold is a maximal run of consecutive ticks (any phase) on which ball.owner is this side's slot 0 with BallState::gk_hold_ticks > 0 (ball in the keeper's hands; the Laws' count starts at control, even with the keeper on the ground). Count per match, mean and maximum duration in seconds (mean omitted without holds)."),
        ("gk.hands.gt6s_count / gt8s_count", "Round 6. Holds longer than 6 s (the six-second rule before 2025/26) and 8 s (IFAB Law 12 from 2025/26: a corner to the opponents), per match. Expected 0."),
    ];
    d.iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------------------------

pub(crate) fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e9 {
        format!("{v:.0}")
    } else if v.abs() >= 100.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

const SECTIONS: [(&str, &str); 17] = [
    ("match.", "Match"),
    ("shot.", "Shooting and xG"),
    ("pass.", "Pass mix and completion"),
    ("def.", "Defending: tackles and interceptions"),
    ("press.", "Closing down and pressure"),
    ("punish.", "Punishing errors"),
    ("ref.", "Referee events"),
    ("contact.", "Contact episodes"),
    ("gk.", "Goalkeeper"),
    ("shape.", "Defence and shape"),
    ("trans.", "Defensive transition"),
    ("support.", "Attacking support"),
    ("move.", "Movement smoothness"),
    ("collision.", "Collisions and push-out"),
    ("collisions.", "Collision depth"),
    ("coord.", "Coordination"),
    ("aerial.", "Aerial"),
];

/// Peer-reviewed 11v11 team-shape envelope (research report, Parameters table).
const SHAPE_ENVELOPE: [(&str, f64, f64); 3] = [
    ("length_m", 31.0, 46.0),
    ("width_m", 35.0, 48.0),
    ("stretch_m", 7.0, 16.0),
];

fn render_shape_envelope(out: &mut String, r: &ConfigReport) {
    let _ = writeln!(out, "### Team shape vs envelope (teams mean)\n");
    let eleven = matches!(r.config.format, FormatKind::ElevenASide);
    let _ = writeln!(
        out,
        "| metric | in possession | out of possession | 11v11 envelope (m) |\n|---|---:|---:|---|"
    );
    let get = |k: String| {
        r.mean_teams
            .get(&k)
            .map_or_else(|| "n/a".to_string(), |v| fmt_num(*v))
    };
    for (k, lo, hi) in SHAPE_ENVELOPE {
        // For 11v11 mark values outside the envelope; 5v5 has none to compare against.
        let cell = |ph: &str| {
            let key = format!("shape.{ph}.{k}");
            match r.mean_teams.get(&key) {
                Some(v) if eleven && (*v < lo || *v > hi) => format!("{} (outside)", fmt_num(*v)),
                _ => get(key),
            }
        };
        let _ = writeln!(
            out,
            "| {k} | {} | {} | {lo:.0}-{hi:.0} |",
            cell("attacking"),
            cell("defending")
        );
    }
    for k in ["nearest_mate_mean_m", "nearest_mate_p10_m"] {
        let _ = writeln!(
            out,
            "| {k} | {} | {} | none published (in-possession mean near 9-10 m, estimate) |",
            get(format!("shape.attacking.{k}")),
            get(format!("shape.defending.{k}"))
        );
    }
    if eleven {
        let _ = writeln!(
            out,
            "\nEnvelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).\n"
        );
    } else {
        let _ = writeln!(
            out,
            "\nNote: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.\n"
        );
    }
}

pub fn render_markdown(report: &AnalysisReport, include_definitions: bool) -> String {
    let mut out = String::new();
    if let Some(p) = &report.preset {
        let _ = writeln!(out, "Preset: `{p}`\n");
    }
    if let Some(s) = &report.summary {
        out.push_str(&crate::summary::render_summaries(s));
    }
    for r in &report.reports {
        let _ = writeln!(out, "## {}\n", r.label);
        let _ = writeln!(out, "Command: `{}`\n", r.command);
        let _ = writeln!(out, "Gameplay version: `{}`\n", r.gameplay_version);
        let _ = writeln!(
            out,
            "| seed | final state_hash | score (H-A) |\n|---|---|---|"
        );
        if r.per_seed.is_empty() {
            for (i, h) in r.final_hashes.iter().enumerate() {
                let _ = writeln!(out, "| {} | `{h}` | |", r.config.seed_base + i as u64);
            }
        } else {
            for s in &r.per_seed {
                let _ = writeln!(
                    out,
                    "| {} | `{}` | {}-{} |",
                    s.seed, s.final_hash_hex, s.score[0], s.score[1]
                );
            }
        }
        out.push('\n');
        let _ = writeln!(
            out,
            "Match meta (mean over seeds): {}\n",
            r.mean_match
                .iter()
                .map(|(k, v)| format!("{k} = {}", fmt_num(*v)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for (prefix, title) in SECTIONS {
            let _ = writeln!(out, "### {title}\n");
            let _ = writeln!(
                out,
                "| metric | home | away | teams mean |\n|---|---:|---:|---:|"
            );
            for (k, v) in r.mean_teams.iter().filter(|(k, _)| k.starts_with(prefix)) {
                let h = r.mean_home.get(k).copied().unwrap_or(f64::NAN);
                let a = r.mean_away.get(k).copied().unwrap_or(f64::NAN);
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | **{}** |",
                    &k[prefix.len()..],
                    fmt_num(h),
                    fmt_num(a),
                    fmt_num(*v)
                );
            }
            out.push('\n');
        }
        render_shape_envelope(&mut out, r);
        if !r.per_seed.is_empty() {
            let _ = writeln!(out, "### Per seed (home / away)\n");
            let mut hdr = "| metric |".to_string();
            let mut sep = "|---|".to_string();
            for s in &r.per_seed {
                let _ = write!(hdr, " seed {} |", s.seed);
                sep.push_str("---:|");
            }
            let _ = writeln!(out, "{hdr}\n{sep}");
            for k in r.mean_teams.keys() {
                let mut row = format!("| {k} |");
                for s in &r.per_seed {
                    let h = s.home.get(k).copied().unwrap_or(f64::NAN);
                    let a = s.away.get(k).copied().unwrap_or(f64::NAN);
                    let _ = write!(row, " {} / {} |", fmt_num(h), fmt_num(a));
                }
                let _ = writeln!(out, "{row}");
            }
            out.push('\n');
            for s in &r.per_seed {
                if let Some(field) = &s.gk_scenario_field {
                    let _ = writeln!(
                        out,
                        "GK scenario field `{field}` (seed {}): home {:?}; away {:?}\n",
                        s.seed, s.gk_scenario_ticks[0], s.gk_scenario_ticks[1]
                    );
                }
            }
        }
        if r.per_seed.iter().all(|s| s.gk_scenario_field.is_none()) && !r.per_seed.is_empty() {
            let _ = writeln!(out, "GK scenario field: not present in the public state.\n");
        }
    }
    if include_definitions {
        let _ = writeln!(out, "## Metric definitions\n");
        for (k, v) in &report.definitions {
            let _ = writeln!(out, "- **{k}**: {v}");
        }
        out.push('\n');
    }
    out
}

/// A config id written before the five difficulty levels (`easy` / `normal` / `hard`) in the
/// current labels (`amateur` / `professional` / `world_class`, as `CpuDifficulty` deserializes
/// them), so older baselines still pair with current runs.
fn current_id(id: &str) -> String {
    let mut s = id.to_string();
    for (old, new) in [("easy", "amateur"), ("normal", "professional"), ("hard", "world_class")] {
        s = s
            .replace(&format!("_{old}_"), &format!("_{new}_"))
            .replace(&format!("-{old}_"), &format!("-{new}_"));
    }
    s
}

/// Before/after table for every report id present in both (older `easy`/`normal`/`hard` ids
/// pair with their current labels).
pub fn render_compare(before: &AnalysisReport, after: &AnalysisReport) -> String {
    let mut out = String::new();
    for a in &after.reports {
        let Some(b) = before
            .reports
            .iter()
            .find(|b| b.id == a.id)
            .or_else(|| before.reports.iter().find(|b| current_id(&b.id) == a.id))
        else {
            let _ = writeln!(out, "## {} (no baseline with id `{}`)\n", a.label, a.id);
            continue;
        };
        let _ = writeln!(out, "## {} — before vs after (teams mean)\n", a.label);
        let _ = writeln!(
            out,
            "| metric | before | after | delta |\n|---|---:|---:|---:|"
        );
        let keys: std::collections::BTreeSet<&String> =
            a.mean_teams.keys().chain(b.mean_teams.keys()).collect();
        for k in keys {
            let bv = b.mean_teams.get(k).copied();
            let av = a.mean_teams.get(k).copied();
            // Keys missing on either side (e.g. round-3 metrics against an older baseline) are "n/a".
            let cell = |v: Option<f64>| v.map_or_else(|| "n/a".to_string(), fmt_num);
            let delta = match (bv, av) {
                (Some(x), Some(y)) => format!("{:+.2}", y - x),
                _ => "n/a".to_string(),
            };
            let _ = writeln!(out, "| {k} | {} | {} | {delta} |", cell(bv), cell(av));
        }
        let same = a.final_hashes == b.final_hashes;
        let _ = writeln!(out, "\nFinal hashes identical to baseline: {same}\n");
    }
    out
}

// ---------------------------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------------------------

pub const USAGE: &str =
    "psfc-replay analyze [--format 5v5|11v11] [--seeds N=3] [--seed-base B=1] [--minutes M=10] \
[--home-difficulty amateur|semi_pro|professional|world_class|legendary] [--away-difficulty ...] \
(easy|normal|hard also accepted) [--home-controller cpu|autopilot] [--away-controller cpu|autopilot] \
[--preset baseline|levels|ladder|parity (or a comma-separated list)] [--jobs N=cores] \
[--json <path>] [--md <path>] [--per-seed] [--compare <baseline.json>]";

pub const SUMMARIZE_USAGE: &str =
    "psfc-replay summarize --json <report.json> [--json <more.json> ...] [--out-json <path>] [--md <path>]";

/// `psfc-replay summarize`: recomputes the round-6 summaries (and refreshes the definitions) of
/// one or more saved `analyze --json` reports, merged by config id, without re-running matches.
/// The inputs must carry per-seed data (every `--json` report does).
pub fn run_summarize(args: &[String]) -> Result<(), String> {
    let (mut inputs, mut out_json, mut md_path) = (Vec::new(), None, None);
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let v = || args.get(i + 1).cloned().ok_or_else(|| format!("missing {a} value"));
        match a {
            "--json" => inputs.push(v()?),
            "--out-json" => out_json = Some(v()?),
            "--md" => md_path = Some(v()?),
            "--help" | "-h" => {
                println!("{SUMMARIZE_USAGE}");
                return Ok(());
            }
            o => return Err(format!("unknown argument '{o}'\n{SUMMARIZE_USAGE}")),
        }
        i += 2;
    }
    let mut merged: Option<AnalysisReport> = None;
    for p in &inputs {
        let raw = fs::read_to_string(p).map_err(|e| format!("failed to read '{p}': {e}"))?;
        let r: AnalysisReport =
            serde_json::from_str(&raw).map_err(|e| format!("invalid report JSON '{p}': {e}"))?;
        match merged.as_mut() {
            None => merged = Some(r),
            Some(m) => {
                for c in r.reports {
                    if !m.reports.iter().any(|x| x.id == c.id) {
                        m.reports.push(c);
                    }
                }
                m.preset = match (m.preset.take(), r.preset) {
                    (Some(a), Some(b)) => Some(format!("{a},{b}")),
                    (a, b) => a.or(b),
                };
                m.wall_time_s = match (m.wall_time_s, r.wall_time_s) {
                    (Some(a), Some(b)) => Some(a + b),
                    (a, b) => a.or(b),
                };
            }
        }
    }
    let mut report = merged.ok_or_else(|| format!("summarize needs at least one --json input\n{SUMMARIZE_USAGE}"))?;
    report.summary = Some(crate::summary::summarize(&report.reports));
    report.definitions = metric_definitions();
    if let Some(p) = &out_json {
        let s = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        fs::write(p, s).map_err(|e| format!("failed to write '{p}': {e}"))?;
    }
    let mut md_report = report.clone();
    for r in &mut md_report.reports {
        r.per_seed.clear();
    }
    if let Some(p) = &md_path {
        let md = format!("# Match analytics\n\n{}", render_markdown(&md_report, true));
        fs::write(p, md).map_err(|e| format!("failed to write '{p}': {e}"))?;
    }
    if let Some(s) = &report.summary {
        println!("{}", crate::summary::render_summaries(s));
    }
    Ok(())
}

pub fn run_analyze(args: &[String]) -> Result<(), String> {
    let started = std::time::Instant::now();
    let mut format = FormatKind::FiveASide;
    let mut seeds = 3_u32;
    let mut seed_base = 1_u64;
    let mut minutes = 10_u32;
    let mut home = CpuDifficulty::Professional;
    let mut away = CpuDifficulty::Professional;
    let mut json_path: Option<String> = None;
    let mut md_path: Option<String> = None;
    let mut compare_path: Option<String> = None;
    let mut per_seed = false;
    let mut preset: Option<String> = None;
    let mut home_ap = false;
    let mut away_ap = false;
    let mut jobs = default_jobs();
    let parse_controller = |v: &str| -> Result<bool, String> {
        match v.to_ascii_lowercase().as_str() {
            "cpu" => Ok(false),
            "autopilot" => Ok(true),
            o => Err(format!("invalid controller '{o}' (expected cpu|autopilot)")),
        }
    };

    let mut i = 0;
    let val = |i: usize, name: &str| -> Result<String, String> {
        args.get(i)
            .cloned()
            .ok_or_else(|| format!("missing {name} value"))
    };
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--format" => {
                i += 1;
                format = FormatKind::parse(&val(i, a)?)?;
            }
            "--seeds" => {
                i += 1;
                seeds = val(i, a)?.parse().map_err(|_| "invalid --seeds")?;
            }
            "--seed-base" => {
                i += 1;
                seed_base = val(i, a)?.parse().map_err(|_| "invalid --seed-base")?;
            }
            "--minutes" => {
                i += 1;
                minutes = val(i, a)?.parse().map_err(|_| "invalid --minutes")?;
            }
            "--home-difficulty" => {
                i += 1;
                home = parse_difficulty(&val(i, a)?)?;
            }
            "--away-difficulty" => {
                i += 1;
                away = parse_difficulty(&val(i, a)?)?;
            }
            "--home-controller" => {
                i += 1;
                home_ap = parse_controller(&val(i, a)?)?;
            }
            "--away-controller" => {
                i += 1;
                away_ap = parse_controller(&val(i, a)?)?;
            }
            "--json" => {
                i += 1;
                json_path = Some(val(i, a)?);
            }
            "--md" => {
                i += 1;
                md_path = Some(val(i, a)?);
            }
            "--compare" => {
                i += 1;
                compare_path = Some(val(i, a)?);
            }
            "--preset" => {
                i += 1;
                preset = Some(val(i, a)?);
            }
            "--jobs" => {
                i += 1;
                jobs = val(i, a)?.parse().map_err(|_| "invalid --jobs")?;
                if jobs == 0 {
                    return Err("--jobs must be >= 1".into());
                }
            }
            "--per-seed" => per_seed = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument '{other}'\n{USAGE}")),
        }
        i += 1;
    }
    if minutes == 0 {
        return Err("--minutes must be >= 1".into());
    }

    let configs: Vec<AnalyzeConfig> = match preset.as_deref() {
        None => vec![AnalyzeConfig {
            format,
            seeds,
            seed_base,
            minutes,
            home_difficulty: home,
            away_difficulty: away,
            home_autopilot: home_ap,
            away_autopilot: away_ap,
        }],
        Some(list) => {
            // Several presets run as one job list; a config shared by two presets runs once.
            let mut out: Vec<AnalyzeConfig> = Vec::new();
            for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                for c in preset_configs(name, seeds, seed_base, minutes)? {
                    if !out.iter().any(|o| o.id() == c.id()) {
                        out.push(c);
                    }
                }
            }
            out
        }
    };

    let mut reports = analyze_configs(&configs, jobs, true)?;
    let summary = crate::summary::summarize(&reports);
    let wall = started.elapsed().as_secs_f64();
    eprintln!(
        "psfc-replay analyze: {} configs, {} matches, {wall:.1} s wall on {jobs} jobs",
        configs.len(),
        configs.iter().map(|c| c.seeds.max(1)).sum::<u32>()
    );
    let report = AnalysisReport {
        tool: format!("psfc-replay analyze {}", env!("CARGO_PKG_VERSION")),
        reports: reports.clone(),
        definitions: metric_definitions(),
        preset: preset.clone(),
        summary: Some(summary),
        wall_time_s: Some(wall),
    };

    // Console: tables (per-seed only when asked), definitions go to the md file.
    if !per_seed {
        for r in &mut reports {
            r.per_seed.clear();
        }
    }
    let console = AnalysisReport {
        reports,
        ..report.clone()
    };
    println!("{}", render_markdown(&console, false));

    if let Some(p) = &json_path {
        let s = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        fs::write(p, s).map_err(|e| format!("failed to write '{p}': {e}"))?;
    }
    if let Some(p) = &md_path {
        let md_report = if per_seed {
            report.clone()
        } else {
            console.clone()
        };
        let md = format!("# Match analytics\n\n{}", render_markdown(&md_report, true));
        fs::write(p, md).map_err(|e| format!("failed to write '{p}': {e}"))?;
    }
    if let Some(p) = &compare_path {
        let raw = fs::read_to_string(p).map_err(|e| format!("failed to read '{p}': {e}"))?;
        let before: AnalysisReport =
            serde_json::from_str(&raw).map_err(|e| format!("invalid baseline JSON '{p}': {e}"))?;
        println!("{}", render_compare(&before, &report));
    }
    if json_path.is_none() {
        // JSON is always available on stdout when no file is requested.
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_minute_match_is_populated_and_deterministic() {
        let cfg = AnalyzeConfig {
            format: FormatKind::FiveASide,
            seeds: 1,
            seed_base: 7,
            minutes: 1,
            home_difficulty: CpuDifficulty::WorldClass,
            away_difficulty: CpuDifficulty::Professional,
            home_autopilot: false,
            away_autopilot: false,
        };
        let a = analyze_seed(&cfg, 7).expect("run a");
        let b = analyze_seed(&cfg, 7).expect("run b");
        assert!(a.finished, "1-minute match should reach full time");
        assert_eq!(a.final_hash_hex, b.final_hash_hex);
        assert_eq!(a.home, b.home);
        assert_eq!(a.away, b.away);
        assert_eq!(a.match_metrics, b.match_metrics);
        assert!(a.match_metrics["open_play_minutes"] > 0.5);
        for side in [&a.home, &a.away] {
            for key in [
                "match.possession_pct",
                "gk.pct_outside_6yd",
                "gk.line_dist_mean_m",
                "shape.defending.line_x_variance_m2",
                "shape.defending.swarm2_pct",
                "shape.defending.pct_outfield_behind_ball",
                "shape.attacking.bbox_area_m2",
                "shape.defending.anchor_dist_m.defender",
                "move.heading_change_pct.0_10",
                "move.reversals_per_player_min",
                "move.accel_mean_mps2",
                "aerial.jumps_outfield",
            ] {
                let v = side
                    .get(key)
                    .unwrap_or_else(|| panic!("missing metric {key}"));
                assert!(v.is_finite(), "{key} not finite");
            }
            assert!(side["gk.line_dist_mean_m"] > 0.0);
            assert!(side["shape.attacking.bbox_area_m2"] > 0.0);
            assert!(side["move.accel_mean_mps2"] > 0.0);
            let hist: f64 = ["0_10", "10_45", "45_90", "gt90"]
                .iter()
                .map(|b| side[&format!("move.heading_change_pct.{b}")])
                .sum();
            assert!(
                (hist - 100.0).abs() < 1e-6,
                "heading histogram sums to {hist}"
            );
        }
        let poss = a.home["match.possession_pct"] + a.away["match.possession_pct"];
        assert!((poss - 100.0).abs() < 1e-6);

        // Round-3 movement-coordination metrics: present, finite, sane and deterministic.
        for side in [&a.home, &a.away] {
            let mut keys: Vec<String> = Vec::new();
            for class in ["any", "teammate", "opponent"] {
                for k in [
                    "ticks_per_min",
                    "events_per_min",
                    "depth_mean_m",
                    "depth_max_m",
                    "stuck_pairs",
                    "stuck_mean_ticks",
                ] {
                    keys.push(format!("collision.{class}.{k}"));
                }
            }
            for ph in ["attacking", "defending"] {
                for k in [
                    "length_m",
                    "width_m",
                    "stretch_m",
                    "nearest_mate_mean_m",
                    "nearest_mate_p10_m",
                ] {
                    keys.push(format!("shape.{ph}.{k}"));
                }
            }
            for k in [
                "collision.correction_vel_p50_mps",
                "collision.correction_vel_p95_mps",
                "collision.correction_vel_p99_mps",
                "collision.correction_vel_pct_gt_0_3",
                "coord.dual_chaser_ticks_per_min",
                "coord.dual_chaser_pct_of_loose",
                "coord.max_simultaneous_chasers",
                "coord.engagers3_ticks_per_min",
                "coord.engagers3_pct_of_carrier_ticks",
                "coord.cruise_over72_pct",
                "move.side_flips_per_player_min",
                "move.heading_change_p95_deg_per_tick_gt3mps",
            ] {
                keys.push(k.to_string());
            }
            for key in &keys {
                let v = side
                    .get(key)
                    .unwrap_or_else(|| panic!("missing metric {key}"));
                assert!(v.is_finite() && *v >= 0.0, "{key} = {v}");
            }
            let c = |k: &str| side[k];
            assert!(c("collision.correction_vel_p50_mps") <= c("collision.correction_vel_p95_mps"));
            assert!(c("collision.correction_vel_p95_mps") <= c("collision.correction_vel_p99_mps"));
            assert!(c("collision.any.events_per_min") >= c("collision.teammate.events_per_min"));
            assert!(c("collision.any.events_per_min") >= c("collision.opponent.events_per_min"));
            assert!(c("collision.any.depth_max_m") <= OVERLAP_DIST_M);
            assert!(c("coord.max_simultaneous_chasers") >= 1.0);
            assert!(c("move.heading_change_p95_deg_per_tick_gt3mps") <= 180.0);
            for ph in ["attacking", "defending"] {
                assert!(c(&format!("shape.{ph}.length_m")) > 0.0);
                assert!(c(&format!("shape.{ph}.width_m")) > 0.0);
                assert!(c(&format!("shape.{ph}.stretch_m")) > 0.0);
                assert!(
                    c(&format!("shape.{ph}.nearest_mate_p10_m"))
                        <= c(&format!("shape.{ph}.nearest_mate_mean_m")) + 1e-9
                );
            }
        }
        // Match-level collision classes are identical in both side maps.
        for k in [
            "collision.any.events_per_min",
            "collision.opponent.ticks_per_min",
        ] {
            assert_eq!(a.home[k], a.away[k], "{k}");
        }
        // Teammate events of both sides + opponent events = all events (same open-play minutes).
        let sum = a.home["collision.teammate.events_per_min"]
            + a.away["collision.teammate.events_per_min"]
            + a.home["collision.opponent.events_per_min"];
        assert!((sum - a.home["collision.any.events_per_min"]).abs() < 1e-9);
    }

    #[test]
    fn autopilot_match_is_deterministic() {
        let cfg = AnalyzeConfig {
            format: FormatKind::FiveASide,
            seeds: 1,
            seed_base: 3,
            minutes: 2,
            home_difficulty: CpuDifficulty::WorldClass,
            away_difficulty: CpuDifficulty::WorldClass,
            home_autopilot: true,
            away_autopilot: false,
        };
        assert_eq!(cfg.id(), "5v5_autopilot-world_class_vs_world_class_2min_1x3");
        let a = analyze_seed(&cfg, 3).expect("run a");
        let b = analyze_seed(&cfg, 3).expect("run b");
        assert!(a.finished);
        assert_eq!(a.final_hash_hex, b.final_hash_hex);
        assert_eq!(a.home, b.home);
        assert_eq!(a.away, b.away);
        // The auto-piloted side actually plays: it touches the ball and has carrier ticks.
        assert!(
            a.home["match.possession_pct"] > 5.0,
            "{}",
            a.home["match.possession_pct"]
        );
        assert!(a.home["support.carrier_pct_of_open_play"] > 0.0);
        // And it differs from the CPU-vs-CPU match on the same seed.
        let cpu = analyze_seed(
            &AnalyzeConfig {
                home_autopilot: false,
                ..cfg.clone()
            },
            3,
        )
        .expect("cpu run");
        assert_ne!(cpu.final_hash_hex, a.final_hash_hex);
    }

    #[test]
    fn round4_metrics_are_present_and_sane() {
        let cfg = AnalyzeConfig {
            format: FormatKind::FiveASide,
            seeds: 1,
            seed_base: 1,
            minutes: 3,
            home_difficulty: CpuDifficulty::WorldClass,
            away_difficulty: CpuDifficulty::WorldClass,
            home_autopilot: false,
            away_autopilot: false,
        };
        let r = analyze_seed(&cfg, 1).expect("run");
        for side in [&r.home, &r.away] {
            for k in [
                "trans.count_per_10min",
                "support.open_options_mean",
                "support.open_options_p10",
                "support.ticks_with_le1_option_pct",
                "support.forward_options_mean",
                "support.runs_in_behind_per_10min",
                "support.cluster_pct",
                "support.width_m",
                "support.depth_m",
                "move.side_flips_speed_lt3_per_player_min",
                "move.side_flips_speed_ge3_per_player_min",
                "move.heading_sign_flips_per_player_min",
            ] {
                let v = side.get(k).unwrap_or_else(|| panic!("missing {k}"));
                assert!(v.is_finite() && *v >= 0.0, "{k} = {v}");
            }
            assert!(side["trans.count_per_10min"] > 0.0);
            assert!(side["support.open_options_p10"] <= side["support.open_options_mean"] + 1e-9);
            assert!(
                side["support.forward_options_mean"] <= side["support.open_options_mean"] + 1e-9
            );
            let share: f64 = (0..4)
                .map(|c| side[&format!("move.side_flips_by_class.{c}_share_pct")])
                .sum();
            let time: f64 = (0..4)
                .map(|c| side[&format!("move.class_time_pct.{c}")])
                .sum();
            assert!((time - 100.0).abs() < 1e-6, "class time sums to {time}");
            if side["move.side_flips_per_player_min"] > 0.0 {
                assert!((share - 100.0).abs() < 1e-6, "flip shares sum to {share}");
            }
            if let Some(t) = side.get("trans.time_to_shape_s") {
                assert!((0.0..=15.0).contains(t));
            }
            for k in ["trans.counterpress_pct", "support.pass_target_open_pct"] {
                if let Some(v) = side.get(k) {
                    assert!((0.0..=100.0).contains(v), "{k} = {v}");
                }
            }
        }
    }

    #[test]
    fn segment_distance_and_lane() {
        assert!((dist_to_segment((0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)) - 1.0).abs() < 1e-12);
        assert!((dist_to_segment((3.0, 0.0), (-1.0, 0.0), (1.0, 0.0)) - 2.0).abs() < 1e-12);
        assert!((dist_to_segment((1.0, 1.0), (0.0, 0.0), (0.0, 0.0)) - 2f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn percentile_is_nearest_rank() {
        let mut v = vec![5.0_f32, 1.0, 4.0, 2.0, 3.0];
        assert_eq!(percentile(&mut v, 0.5), 3.0);
        assert_eq!(percentile(&mut v, 0.99), 5.0);
        assert_eq!(percentile(&mut v, 0.1), 1.0);
        assert_eq!(percentile(&mut [], 0.5), 0.0);
    }

    #[test]
    fn compare_tolerates_missing_keys() {
        let mk = |keys: &[(&str, f64)]| {
            let cfg = AnalyzeConfig {
                format: FormatKind::FiveASide,
                seeds: 1,
                seed_base: 1,
                minutes: 1,
                home_difficulty: CpuDifficulty::Professional,
                away_difficulty: CpuDifficulty::Professional,
                home_autopilot: false,
                away_autopilot: false,
            };
            let m: Metrics = keys.iter().map(|(k, v)| ((*k).to_string(), *v)).collect();
            AnalysisReport {
                tool: String::new(),
                definitions: BTreeMap::new(),
                preset: None,
                summary: None,
                wall_time_s: None,
                reports: vec![ConfigReport {
                    id: cfg.id(),
                    label: cfg.label(),
                    command: cfg.command_line(),
                    config: cfg,
                    gameplay_version: String::new(),
                    final_hashes: vec![],
                    mean_match: Metrics::new(),
                    mean_home: m.clone(),
                    mean_away: m.clone(),
                    mean_teams: m,
                    per_seed: vec![],
                }],
            }
        };
        let before = mk(&[("move.accel_mean_mps2", 1.0)]);
        let after = mk(&[
            ("move.accel_mean_mps2", 1.5),
            ("collision.any.events_per_min", 2.0),
        ]);
        let out = render_compare(&before, &after);
        assert!(
            out.contains("| collision.any.events_per_min | n/a | 2 | n/a |"),
            "{out}"
        );
        assert!(
            out.contains("| move.accel_mean_mps2 | 1 | 1.50 | +0.50 |"),
            "{out}"
        );
    }

    /// Does a definitions-table entry cover `key`? Entries list alternatives separated by " / "
    /// (a bare alternative takes the first one's dotted prefix), an optional "(+ _suffix)" that
    /// applies to every alternative, and at most one `<placeholder>` per alternative.
    fn definition_covers(def: &str, key: &str) -> bool {
        let (body, suffix) = match def.split_once(" (+ ") {
            Some((b, s)) => (b, Some(s.trim_end_matches(')'))),
            None => (def, None),
        };
        let alts: Vec<&str> = body.split(" / ").map(str::trim).collect();
        let prefix = alts[0].rsplit_once('.').map_or("", |(p, _)| p);
        let matches = |pat: &str| match pat.split_once('<') {
            None => pat == key,
            Some((head, rest)) => rest.split_once('>').is_some_and(|(_, tail)| {
                key.len() > head.len() + tail.len()
                    && key.starts_with(head)
                    && key.ends_with(tail)
                    && key[head.len()..key.len() - tail.len()]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
            }),
        };
        alts.iter().any(|alt| {
            let full = if alt.contains('.') {
                (*alt).to_string()
            } else {
                format!("{prefix}.{alt}")
            };
            matches(&full) || suffix.is_some_and(|s| matches(&format!("{full}{s}")))
        })
    }

    #[test]
    fn report_floats_round_trip_bit_exact() {
        // `--compare` and `summarize` re-read saved reports: every f64 must come back unchanged.
        for v in [4.040_810_234_566_076_5e-8_f64, 0.1 + 0.2, 1.0 / 3.0, 87.812_345_678_901_23] {
            let s = serde_json::to_string(&v).expect("serialize");
            let back: f64 = serde_json::from_str(&s).expect("parse");
            assert_eq!(back.to_bits(), v.to_bits(), "{s}");
        }
    }

    #[test]
    fn legacy_ids_pair_with_current_labels() {
        assert_eq!(
            current_id("5v5_autopilot-hard_vs_hard_10min_3x1"),
            "5v5_autopilot-world_class_vs_world_class_10min_3x1"
        );
        assert_eq!(
            current_id("11v11_normal_vs_easy_10min_3x1"),
            "11v11_professional_vs_amateur_10min_3x1"
        );
        assert_eq!(
            current_id("5v5_world_class_vs_legendary_10min_3x1"),
            "5v5_world_class_vs_legendary_10min_3x1"
        );
    }

    #[test]
    fn definition_matcher() {
        assert!(definition_covers(
            "press.closing_down_mean_s / closing_down_median_s",
            "press.closing_down_median_s"
        ));
        assert!(definition_covers("pass.<kind>_share_pct", "pass.through_share_pct"));
        assert!(!definition_covers("pass.<kind>_share_pct", "pass.completion.through_pct"));
        assert!(definition_covers(
            "ref.yellow_cards / red_cards (+ _per_10min)",
            "ref.red_cards_per_10min"
        ));
        assert!(definition_covers(
            "pass.completion.<kind>_pct / pass.completion.switch_pct",
            "pass.completion.switch_pct"
        ));
        assert!(!definition_covers("shot.count / shot.per_10min", "shot.xg"));
    }

    #[test]
    fn xg_model_is_sane() {
        let xg = |x, c| xg_open_play(x, c, 7.32);
        // Central shots: decreasing with distance, penalty-spot open play around 0.18.
        let central: Vec<f64> = [3.0, 5.0, 8.0, 11.0, 16.5, 25.0, 40.0]
            .iter()
            .map(|&x| xg(x, 0.0))
            .collect();
        assert!(central.windows(2).all(|w| w[0] > w[1]), "{central:?}");
        assert!((0.15..0.22).contains(&xg(11.0, 0.0)), "{}", xg(11.0, 0.0));
        assert!(xg(5.0, 0.0) > 0.35 && xg(40.0, 0.0) < 0.03);
        // Wider is worse at the same depth; beyond the fitted 40 m it stays at the 40 m value.
        assert!(xg(11.0, 0.0) > xg(11.0, 8.0) && xg(11.0, 8.0) > xg(11.0, 16.0));
        assert_eq!(xg(60.0, 0.0), xg(40.0, 0.0));
        for x in [0.0, 0.5, 2.0, 10.0, 30.0, 52.5] {
            for c in [0.0, 2.0, 3.66, 10.0, 34.0] {
                let v = xg(x, c);
                assert!(v.is_finite() && v > 0.0 && v < 1.0, "xg({x}, {c}) = {v}");
            }
        }
    }

    #[test]
    fn presets_list_the_expected_configs() {
        let ids = |p: &str| -> Vec<String> {
            preset_configs(p, 3, 1, 10)
                .expect("preset")
                .iter()
                .map(AnalyzeConfig::id)
                .collect()
        };
        // The baseline preset (and so its ids for --compare) is unchanged.
        assert_eq!(
            ids("baseline"),
            [
                "5v5_world_class_vs_world_class_10min_3x1",
                "5v5_professional_vs_professional_10min_3x1",
                "11v11_professional_vs_professional_10min_3x1",
                "5v5_autopilot-world_class_vs_world_class_10min_3x1",
                "11v11_autopilot-professional_vs_professional_10min_3x1",
            ]
        );
        let levels = ids("levels");
        assert_eq!(levels.len(), 10);
        assert!(levels.contains(&"11v11_semi_pro_vs_semi_pro_10min_3x1".to_string()));
        let ladder = preset_configs("ladder", 3, 1, 10).expect("ladder");
        assert_eq!(ladder.len(), 20);
        // Every pairing appears in both orientations.
        for c in &ladder {
            assert_ne!(c.home_difficulty, c.away_difficulty);
            assert!(ladder.iter().any(|o| o.format == c.format
                && o.home_difficulty == c.away_difficulty
                && o.away_difficulty == c.home_difficulty));
        }
        assert!(ids("ladder").contains(&"5v5_legendary_vs_amateur_10min_3x1".to_string()));
        let parity = preset_configs("parity", 3, 1, 10).expect("parity");
        assert_eq!(parity.len(), 8);
        assert!(parity
            .iter()
            .all(|c| c.home_autopilot != c.away_autopilot && c.home_difficulty == c.away_difficulty));
        assert!(preset_configs("nope", 3, 1, 10).is_err());
    }

    #[test]
    fn round6_metrics_are_present_and_sane() {
        let cfg = AnalyzeConfig {
            format: FormatKind::FiveASide,
            seeds: 1,
            seed_base: 2,
            minutes: 3,
            home_difficulty: CpuDifficulty::WorldClass,
            away_difficulty: CpuDifficulty::Amateur,
            home_autopilot: false,
            away_autopilot: false,
        };
        let a = analyze_seed(&cfg, 2).expect("run a");
        let b = analyze_seed(&cfg, 2).expect("run b");
        assert_eq!(a.final_hash_hex, b.final_hash_hex);
        assert_eq!((&a.home, &a.away), (&b.home, &b.away), "round-6 metrics are deterministic");
        const ALWAYS: [&str; 37] = [
            "def.tackle_attempts_per_10min",
            "def.tackles_won_per_10min",
            "def.interceptions_per_10min",
            "def.interception_events_per_10min",
            "press.receptions_per_10min",
            "pass.attempts_per_10min",
            "pass.clearances_per_10min",
            "pass.restart_passes_per_10min",
            "shot.count",
            "shot.per_10min",
            "shot.xg",
            "shot.xg_per_10min",
            "shot.penalties",
            "punish.high_turnovers_won_per_10min",
            "punish.shots_within_10s_per_10min",
            "punish.goals_within_10s_per_10min",
            "ref.fouls",
            "ref.fouls_per_10min",
            "ref.fouls.challenge_per_10min",
            "ref.fouls.double_touch_per_10min",
            "ref.fouls.other_per_10min",
            "ref.yellow_cards",
            "ref.red_cards",
            "ref.yellow_cards_per_10min",
            "ref.red_cards_per_10min",
            "ref.penalties_awarded",
            "ref.penalties_conceded",
            "ref.advantages_played",
            "contact.episodes_per_10min",
            "contact.off_ball_episodes_per_10min",
            "contact.carrier_episodes_per_10min",
            "contact.initiated_per_10min",
            "contact.controlled_player_episodes_per_10min",
            "gk.hands.holds",
            "gk.hands.hold_max_s",
            "gk.hands.gt6s_count",
            "gk.hands.gt8s_count",
        ];
        let defs = metric_definitions();
        let round6 = ["def.", "press.", "pass.", "shot.", "punish.", "ref.", "contact.", "gk.hands."];
        for side in [&a.home, &a.away] {
            for k in ALWAYS {
                let v = side.get(k).unwrap_or_else(|| panic!("missing {k}"));
                assert!(v.is_finite() && *v >= 0.0, "{k} = {v}");
            }
            // Every round-6 key has a definition.
            for k in side.keys().filter(|k| round6.iter().any(|p| k.starts_with(p))) {
                assert!(
                    defs.keys().any(|d| definition_covers(d, k)),
                    "no definition covers {k}"
                );
            }
            let g = |k: &str| side.get(k).copied();
            // Percentages are percentages; the three pass kinds partition the tracked passes.
            for (k, v) in side
                .iter()
                .filter(|(k, _)| k.ends_with("_pct") && round6.iter().any(|p| k.starts_with(p)))
            {
                assert!((0.0..=100.0 + 1e-9).contains(v), "{k} = {v}");
            }
            if g("pass.attempts_per_10min").unwrap_or(0.0) > 0.0 {
                let kinds: f64 = PASS_KINDS
                    .iter()
                    .map(|n| g(&format!("pass.{n}_share_pct")).unwrap())
                    .sum();
                assert!((kinds - 100.0).abs() < 1e-6, "pass kinds sum to {kinds}");
                assert!(g("pass.mean_length_m").unwrap() > 1.0);
                assert!(
                    g("pass.completion_pct").unwrap() + g("pass.intercepted_pct").unwrap()
                        <= 100.0 + 1e-9
                );
            }
            // Shots: the event count equals the sim's counter; xG per shot is a probability.
            assert_eq!(g("shot.count"), g("match.shots"));
            if let Some(x) = g("shot.xg_per_shot") {
                assert!(x > 0.0 && x < 1.0, "xg_per_shot {x}");
                assert!(g("shot.mean_distance_m").unwrap() > 0.5);
            }
            assert!(g("shot.xg").unwrap() <= g("shot.count").unwrap() + 1e-9);
            if let (Some(m), Some(md)) = (
                g("press.closing_down_mean_s"),
                g("press.closing_down_median_s"),
            ) {
                assert!(m >= 0.0 && (0.0..=60.0).contains(&md));
            }
            assert!(
                g("def.tackles_won_per_10min").unwrap()
                    <= g("def.tackle_attempts_per_10min").unwrap() + 1e-9
            );
            assert!(
                g("punish.shots_within_10s_per_10min").unwrap()
                    <= g("shot.per_10min").unwrap() + 1e-9
            );
            // The keeper never holds the ball past the Laws' eight seconds.
            assert_eq!(g("gk.hands.gt8s_count"), Some(0.0));
            assert!(g("gk.hands.hold_max_s").unwrap() <= GK_HOLD_EIGHT_S);
        }
        // Contact episodes partition into off-ball and the two carriers, and into the two
        // initiators; the match-level counts agree between the maps.
        let (h, w) = (&a.home, &a.away);
        let all = h["contact.episodes_per_10min"];
        assert_eq!(all, w["contact.episodes_per_10min"]);
        assert!(all > 0.0, "a 3-minute match has body contact");
        let parts = h["contact.off_ball_episodes_per_10min"]
            + h["contact.carrier_episodes_per_10min"]
            + w["contact.carrier_episodes_per_10min"];
        assert!((parts - all).abs() < 1e-9, "{parts} vs {all}");
        let init = h["contact.initiated_per_10min"] + w["contact.initiated_per_10min"];
        assert!((init - all).abs() < 1e-9, "{init} vs {all}");
        // Each side's interceptions are the opponent's passes lost to it.
        for (def, att) in [(h, w), (w, h)] {
            if let Some(lost_pct) = att.get("pass.intercepted_pct") {
                let lost = att["pass.attempts_per_10min"] * lost_pct / 100.0;
                assert!((lost - def["def.interceptions_per_10min"]).abs() < 1e-6);
            }
        }
        // Somebody passed and received in three minutes.
        assert!(h["pass.attempts_per_10min"] + w["pass.attempts_per_10min"] > 0.0);
        assert!(h["press.receptions_per_10min"] + w["press.receptions_per_10min"] > 0.0);
    }

    #[test]
    fn parallel_execution_matches_sequential() {
        let cfg = AnalyzeConfig {
            format: FormatKind::FiveASide,
            seeds: 2,
            seed_base: 5,
            minutes: 1,
            home_difficulty: CpuDifficulty::Professional,
            away_difficulty: CpuDifficulty::WorldClass,
            home_autopilot: false,
            away_autopilot: false,
        };
        let one = analyze_configs(std::slice::from_ref(&cfg), 1, true).expect("1 job");
        let two = analyze_configs(std::slice::from_ref(&cfg), 2, true).expect("2 jobs");
        assert_eq!(one[0].final_hashes, two[0].final_hashes);
        assert_eq!(one[0].mean_teams, two[0].mean_teams);
        assert_eq!(
            one[0].per_seed.iter().map(|s| s.seed).collect::<Vec<_>>(),
            [5, 6]
        );
    }
}
