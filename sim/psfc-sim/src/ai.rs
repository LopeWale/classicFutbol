//! Deterministic Goalkeeper AI, 3-Tier Outfield Tactical AI, and Physics-Based CPU Controller.

use std::borrow::Cow;
use std::sync::LazyLock;

use crate::config::{CpuDifficulty, TeamSide};
use crate::input::{
    charge_units_to_ticks, InputFrame, BTN_CONTAIN, BTN_FINESSE, BTN_JOCKEY, BTN_LOB, BTN_PASS,
    BTN_SHOOT, BTN_SKILL, BTN_SPRINT, BTN_TACKLE, BTN_THROUGH,
};
use crate::math::{Fp, Vec2, Vec3};
use crate::sim::step_free_ball_kinematics;
use crate::snapshot::PlayerRole;
use crate::state::{MatchPhase, MatchState, PlayerActionState, PlayerState, RestartKind};

// ---------------------------------------------------------------------------------------------
// CPU difficulty: one profile per FIFA level (`docs/cpu-difficulty-levels.md`).
// ---------------------------------------------------------------------------------------------

/// FIFA's four per-level CPU qualities in permille, `Amateur..Legendary` (FIFPlay, FIFA 19-FC 26
/// difficulty table: attacking intelligence, GK and defending intelligence, reaction speed,
/// marking and space; the only quantified per-level table, not EA-attributed). The knobs below are
/// placed on these axes: Professional is the old Normal, World Class the old Hard, and the other
/// three levels sit where their axis value puts them on the line through those two, so Semi-Pro to
/// Professional is the big reaction jump FIFA 12 players describe and Legendary is one step past
/// World Class. Values a straight line would push past what a body can do are clamped (noted).
pub const LEVEL_AXIS_ATTACK_PM: [i64; 5] = [200, 400, 500, 750, 900];
pub const LEVEL_AXIS_DEFEND_PM: [i64; 5] = [200, 400, 500, 750, 900];
pub const LEVEL_AXIS_REACT_PM: [i64; 5] = [400, 500, 700, 800, 900];
pub const LEVEL_AXIS_MARK_PM: [i64; 5] = [300, 500, 600, 800, 900];

/// Every CPU difficulty knob for one level. Difficulty scales the CPU's decisions, reactions,
/// marking and execution, never attributes or physics (FIFA; `docs/cpu-difficulty-levels.md`);
/// each player's own attributes (Reactions, Vision, Shooting, Passing) still scale his part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelProfile {
    pub level: CpuDifficulty,
    // --- Reaction speed ---
    /// Ticks between the on-ball CPU's (virtual user's) pass / shot / cross decisions.
    pub decision_cadence: u32,
    /// The on-ball CPU decides at once when tightly pressed (instead of waiting for its beat).
    pub urgent_press: bool,
    /// Ticks before the press-or-fall-back decision after a turnover.
    pub cp_react_ticks: u16,
    /// Per-tick low-pass weight (permille) of the team shape's ball reference (higher = faster).
    pub shape_react_pm: i64,
    /// Keeper shot-reflex ticks added on top of the human reaction floor (never below it).
    pub gk_react_extra_ticks: i64,
    // --- Attacking intelligence ---
    /// Interceptor margin (ticks) a ground pass must clear; through balls ask 3 more.
    pub pass_safety_ticks: i32,
    /// Max misread (ticks) of that margin: a low level sees passes as safer than they are.
    pub pass_read_err_ticks: i32,
    /// Score weight (milli per tick of margin) of a safe pass over a risky one.
    pub pass_safety_weight: i64,
    /// Base perception (permille, Vision 70) of the inventive options: through balls, switches,
    /// crosses and cutbacks. Vision moves it by `VISION_SEE_PM_PER_POINT` per point.
    pub see_options_pm: i64,
    /// Taught skill moves. (The name is kept for saved profiles; the CPU no longer plays driven
    /// ground passes, which FIFA 10-12 did not have.)
    pub driven_and_skills: bool,
    /// Finesse shots / chips are in the shot repertoire.
    pub finesse_shot: bool,
    pub chip_shot: bool,
    /// Minimum chance quality (xG proxy, permille) to take a shot; a high level waits for a better
    /// chance, a low level shoots on sight.
    pub shot_min_quality_pm: i64,
    /// Patience: the chance (permille) of taking a chance between the gate and a good chance
    /// (`shot_sure_quality_pm`, always taken). A declined chance is recycled backward, not dribbled
    /// on, and the team then takes only a good chance for [`SHOT_PATIENCE_BEATS`] decision beats or
    /// until the ball has gone back out of range (`MatchState::shot_patience`); with no pass and an
    /// opponent on him the carrier shoots it after all (`docs/passing-and-shooting.md`).
    pub shot_take_at_gate_pm: i64,
    pub shot_sure_quality_pm: i64,
    /// The carrier passes up a shot for a clearly better-placed, reachable teammate.
    pub shot_reads_alternatives: bool,
    /// The carrier reads blockers in the shooting corridor (a low level shoots into them).
    pub shot_reads_blockers: bool,
    /// Aim point, permille of the goal half-width (closer to the post = harder to save, riskier).
    /// With the shot error, an aim half way to the post reproduces where real shots cross the
    /// line from 11-16.5 m (a quarter within 1.2 m of the centre, 7 in 10 inside the posts).
    pub shot_aim_pm: i64,
    /// Off-ball run frequency divisor (FIFA 12 "Run frequency" slider): a low level's runners
    /// make one run in this many of their chances.
    pub run_cadence_mult: u32,
    /// Free space / nearest opponent (mm) at which the carrier sprints into space.
    pub sprint_carry_space_mm: i64,
    pub sprint_carry_clear_mm: i64,
    // --- Defending intelligence ---
    /// The engaging defender's goal-side contain distance and his sprint-to-jockey switch distance.
    pub contain_mm: i64,
    pub sprint_close_mm: i64,
    /// Committed presser's gap adjustment (mm, negative = tighter).
    pub presser_gap_adj_mm: i64,
    /// Standing-tackle attempt cadence (ticks) and reach (mm) for the CPU-controlled defender.
    pub tackle_cadence: i64,
    pub tackle_reach_mm: i64,
    /// Timed tackle: commit when the ball 4 ticks ahead is within this of the boot (0: never reads it).
    pub tackle_window_mm: i64,
    /// Line-stepping judgement error (permille scale).
    pub shape_err_pm: i64,
    /// Interception read: a defender contests an opponent's pass he reaches within this many ticks
    /// (or this many ticks behind the intended receiver).
    pub intercept_contest_ticks: u32,
    /// Zonal holders' leash (mm) to step into the best passing lane.
    pub lane_block_leash_mm: i64,
    /// Keeper claim / sweep arrival margins and loose-ball judgement error (ticks).
    pub gk_claim_base: i64,
    pub gk_sweep_base: i64,
    pub gk_judgement_err_ticks: i64,
    // --- Marking and space ---
    /// Minimum ticks a presser / mark is held, and the tick advantage a replacement needs.
    pub mark_hold: u16,
    pub mark_margin: u32,
    /// Marker's distance (mm) from his man, and the extra permille pull toward the man.
    pub mark_dist_mm: i64,
    pub mark_pull_pm: i64,
    /// The virtual user's Teammate Contain (FIFA 12 "secondary contain", FC 26 CPU "double
    /// contain"): while its controlled player engages the carrier within this share (permille of
    /// half the pitch length) of its own goal line, it holds the button and an AI teammate closes
    /// the carrier down as the second man. 0: never.
    pub teammate_contain_zone_pm: i64,
    // --- Execution ---
    /// CPU shot and pass error multipliers (permille of the attribute-based error), power-bar
    /// timing error (charge units) and first-touch tolerance change (mm/s) for the CPU side.
    /// `shot_sky_pm`: chance (permille) the CPU over-hits a shot from 14 m into the red bar and
    /// skies it (half that inside 7 m, twice that from 28 m).
    pub shot_sky_pm: i64,
    pub shot_err_pm: i64,
    pub pass_err_pm: i64,
    /// Pass pace error (permille of the solved distance, either way): under-hit passes fall short
    /// into the defender's path, over-hit ones run past the receiver (FIFA 11, Rutter: "too much
    /// button and you'll over hit. Too little button and the pass will fall short").
    pub pass_pace_err_pm: i64,
    pub charge_err_units: i64,
    /// First-touch tolerance change (mm/s). 0 at every level: FIFA 10-12 receivers controlled a
    /// normal pass "with little difficulty ... Messi or Titus Bramble" (EA, describing the games
    /// before FIFA 13's first-touch error), and no source ties trapping to difficulty. A low level
    /// shows in its defenders' interception effort (`intercept_contest_ticks`), not in mis-traps
    /// (`docs/cpu-difficulty-levels.md`).
    pub touch_adj_mm_s: i64,
}

/// The five level profiles, `Amateur..Legendary` (indexed by [`CpuDifficulty::level`]).
///
/// Off the axis line (calibrated by measurement, `docs/cpu-difficulty-levels.md`): the keeper's
/// extra latency at Amateur / Semi-Pro is 2 / 1 tick, not the line's 3 / 2 (the old Easy +3 cut
/// the keeper's save rate to 49% in Easy-vs-Easy 5v5); Amateur's pass safety is the old Easy -2;
/// and the knobs new this round (shot gate, patience, aim, sky, shot / pass / pace error, touch,
/// tackle window, run frequency) were set by measurement against the report's bands and the
/// requirement that each level beats the one below it. The one-model retune (positioning and
/// execution error at Amateur, Semi-Pro and Legendary, interception read and lane leash at World
/// Class) restored that ordering once the engager cap stopped the top levels' three-man swarm.
/// The shot-volume retune (`docs/shot-volume-fix.md`) set the take rate, gate and sure chance for
/// both formats together once patience became a decision per chance, and moved World Class and
/// Legendary's finishing toward Professional's, with the aim nearer the post. The ladder fix that
/// followed gave Semi-Pro looser passing and first touches (pass error 2200, pace error 210, touch
/// -5500 mm/s), a step that had thinned (`docs/shot-volume-fix.md`, step 5). The passing and
/// shooting fix (`docs/passing-and-shooting.md`) moved the good chance, always taken, from a
/// near-certain one (280-320, inside about 8.5 m) to an open chance from about 12-13 m (200 / 190 /
/// 180 from Professional to Legendary, so the top level is the most decisive), and gave Legendary
/// World Class's gate (90, was 100: it waited while it carried the ball in) and cleaner finishing
/// (shot error 400, was 600), which restored its lead over World Class once both passed cleanly.
/// The shot error model (`docs/shot-volume-and-accuracy.md`) made `shot_err_pm` the level's share
/// of one attribute-based error (1500 / 1150 / 1000 / 850 / 450) and moved every aim inside,
/// toward the middle of the goal (44% to 72% of the way to the post). Legendary's share is about
/// half of World Class's, as it was before, and its aim the widest: at 600 and 64% it took more
/// shots than World Class but scored on no more of them, and the top rung of the ladder closed.
/// Amateur's share is 1500: at 1300 it scored on 16% of its shots against Semi-Pro's 20% and the
/// bottom rung was not established over 48 matches of 11v11 (19-18-11); at 1500, 12% (26-12-10).
pub const LEVEL_PROFILES: [LevelProfile; 5] = [
    LevelProfile {
        level: CpuDifficulty::Amateur,
        decision_cadence: 21,
        urgent_press: false,
        cp_react_ticks: 18,
        shape_react_pm: 110,
        gk_react_extra_ticks: 2,
        pass_safety_ticks: -2,
        pass_read_err_ticks: 10,
        pass_safety_weight: 54,
        see_options_pm: 250,
        driven_and_skills: false,
        finesse_shot: false,
        chip_shot: false,
        shot_min_quality_pm: 60,
        shot_take_at_gate_pm: 250,
        shot_sure_quality_pm: 300,
        shot_reads_alternatives: false,
        shot_reads_blockers: false,
        shot_aim_pm: 440,
        run_cadence_mult: 3,
        sprint_carry_space_mm: 8_000,
        sprint_carry_clear_mm: 3_760,
        contain_mm: 1_310,
        sprint_close_mm: 3_270,
        presser_gap_adj_mm: 120,
        tackle_cadence: 30,
        tackle_reach_mm: 1_004,
        tackle_window_mm: 0,
        shape_err_pm: 1_700,
        intercept_contest_ticks: 6,
        lane_block_leash_mm: 2_400,
        gk_claim_base: 8,
        gk_sweep_base: 11,
        gk_judgement_err_ticks: 4,
        mark_hold: 40,
        mark_margin: 11,
        mark_dist_mm: 1_725,
        mark_pull_pm: -150,
        teammate_contain_zone_pm: 0,
        shot_sky_pm: 230,
        shot_err_pm: 1500,
        pass_err_pm: 2500,
        pass_pace_err_pm: 250,
        charge_err_units: 4,
        touch_adj_mm_s: 0,
    },
    LevelProfile {
        level: CpuDifficulty::SemiPro,
        decision_cadence: 17,
        urgent_press: false,
        cp_react_ticks: 15,
        shape_react_pm: 134,
        gk_react_extra_ticks: 1,
        pass_safety_ticks: 1,
        pass_read_err_ticks: 6,
        pass_safety_weight: 118,
        see_options_pm: 600,
        driven_and_skills: false,
        finesse_shot: true,
        chip_shot: false,
        shot_min_quality_pm: 75,
        shot_take_at_gate_pm: 200,
        shot_sure_quality_pm: 300,
        shot_reads_alternatives: true,
        shot_reads_blockers: true,
        shot_aim_pm: 470,
        run_cadence_mult: 2,
        sprint_carry_space_mm: 6_400,
        sprint_carry_clear_mm: 3_120,
        contain_mm: 1_116,
        sprint_close_mm: 2_790,
        presser_gap_adj_mm: 40,
        tackle_cadence: 23,
        tackle_reach_mm: 1_068,
        tackle_window_mm: 450,
        shape_err_pm: 1_180,
        intercept_contest_ticks: 10,
        lane_block_leash_mm: 2_800,
        gk_claim_base: 7,
        gk_sweep_base: 10,
        gk_judgement_err_ticks: 3,
        mark_hold: 32,
        mark_margin: 9,
        mark_dist_mm: 1_475,
        mark_pull_pm: -50,
        teammate_contain_zone_pm: 0,
        shot_sky_pm: 210,
        shot_err_pm: 1150,
        pass_err_pm: 2200,
        pass_pace_err_pm: 210,
        charge_err_units: 3,
        touch_adj_mm_s: 0,
    },
    LevelProfile {
        level: CpuDifficulty::Professional,
        decision_cadence: 9,
        urgent_press: true,
        cp_react_ticks: 9,
        shape_react_pm: 230,
        gk_react_extra_ticks: 0,
        pass_safety_ticks: 4,
        pass_read_err_ticks: 2,
        pass_safety_weight: 150,
        see_options_pm: 950,
        driven_and_skills: false,
        finesse_shot: true,
        chip_shot: false,
        shot_min_quality_pm: 90,
        shot_take_at_gate_pm: 200,
        shot_sure_quality_pm: 200,
        shot_reads_alternatives: true,
        shot_reads_blockers: true,
        shot_aim_pm: 500,
        run_cadence_mult: 1,
        sprint_carry_space_mm: 5_600,
        sprint_carry_clear_mm: 2_800,
        contain_mm: 1_020,
        sprint_close_mm: 2_550,
        presser_gap_adj_mm: 0,
        tackle_cadence: 20,
        tackle_reach_mm: 1_100,
        tackle_window_mm: 520,
        shape_err_pm: 1_000,
        intercept_contest_ticks: 18,
        lane_block_leash_mm: 3_000,
        gk_claim_base: 6,
        gk_sweep_base: 9,
        gk_judgement_err_ticks: 2,
        mark_hold: 28,
        mark_margin: 8,
        mark_dist_mm: 1_350,
        mark_pull_pm: 0,
        teammate_contain_zone_pm: 0,
        shot_sky_pm: 190,
        shot_err_pm: 1000,
        pass_err_pm: 1000,
        pass_pace_err_pm: 120,
        charge_err_units: 2,
        touch_adj_mm_s: 0,
    },
    LevelProfile {
        level: CpuDifficulty::WorldClass,
        decision_cadence: 5,
        urgent_press: true,
        cp_react_ticks: 6,
        shape_react_pm: 360,
        gk_react_extra_ticks: 0,
        pass_safety_ticks: 5,
        pass_read_err_ticks: 0,
        pass_safety_weight: 230,
        see_options_pm: 1_000,
        driven_and_skills: true,
        finesse_shot: true,
        chip_shot: true,
        shot_min_quality_pm: 90,
        shot_take_at_gate_pm: 200,
        shot_sure_quality_pm: 190,
        shot_reads_alternatives: true,
        shot_reads_blockers: true,
        shot_aim_pm: 570,
        run_cadence_mult: 1,
        sprint_carry_space_mm: 3_600,
        sprint_carry_clear_mm: 2_000,
        contain_mm: 780,
        sprint_close_mm: 1_950,
        presser_gap_adj_mm: -100,
        tackle_cadence: 12,
        tackle_reach_mm: 1_180,
        tackle_window_mm: 580,
        shape_err_pm: 550,
        intercept_contest_ticks: 24,
        lane_block_leash_mm: 3_650,
        gk_claim_base: 4,
        gk_sweep_base: 7,
        gk_judgement_err_ticks: 0,
        mark_hold: 20,
        mark_margin: 6,
        mark_dist_mm: 1_100,
        mark_pull_pm: 100,
        teammate_contain_zone_pm: 667,
        shot_sky_pm: 165,
        shot_err_pm: 850,
        pass_err_pm: 750,
        pass_pace_err_pm: 90,
        charge_err_units: 1,
        touch_adj_mm_s: 0,
    },
    LevelProfile {
        level: CpuDifficulty::Legendary,
        // Linear 1 tick, clamped to 2: FIFA's AI runs at 30 Hz (product.ini `AI_RUN_AT_30HZ`).
        decision_cadence: 2,
        urgent_press: true,
        cp_react_ticks: 3,
        // Linear 826, clamped: a 2-tick time constant is the 30 Hz AI's resolution.
        shape_react_pm: 500,
        gk_react_extra_ticks: 0,
        pass_safety_ticks: 6,
        pass_read_err_ticks: 0,
        pass_safety_weight: 278,
        see_options_pm: 1_000,
        driven_and_skills: true,
        finesse_shot: true,
        chip_shot: true,
        shot_min_quality_pm: 90,
        shot_take_at_gate_pm: 200,
        shot_sure_quality_pm: 180,
        shot_reads_alternatives: true,
        shot_reads_blockers: true,
        shot_aim_pm: 720,
        run_cadence_mult: 1,
        sprint_carry_space_mm: 2_400,
        sprint_carry_clear_mm: 1_520,
        // Linear 636, clamped to body contact range (two 0.35 m bodies).
        contain_mm: 700,
        sprint_close_mm: 1_590,
        presser_gap_adj_mm: -160,
        tackle_cadence: 7,
        tackle_reach_mm: 1_228,
        tackle_window_mm: 620,
        shape_err_pm: 140,
        intercept_contest_ticks: 26,
        lane_block_leash_mm: 3_800,
        gk_claim_base: 3,
        gk_sweep_base: 6,
        gk_judgement_err_ticks: 0,
        mark_hold: 16,
        mark_margin: 5,
        mark_dist_mm: 975,
        mark_pull_pm: 150,
        teammate_contain_zone_pm: 1_000,
        shot_sky_pm: 160,
        shot_err_pm: 450,
        pass_err_pm: 500,
        pass_pace_err_pm: 60,
        charge_err_units: 0,
        touch_adj_mm_s: 0,
    },
];

/// Perception change per Vision point above / below 70 (permille of `see_options_pm`).
pub const VISION_SEE_PM_PER_POINT: i64 = 12;

/// The CPU never shoots from beyond this distance (mm): an absolute football distance, the same
/// in every format (was 22 m in 5v5).
pub const CPU_MAX_SHOT_DIST_MM: i64 = 30_000;

/// Shooting patience (FIFA's Chance Creation: Shooting "Little": "The team will be patient, and
/// only shoot if the opportunity is extremely good, opting to keep possession"): after the virtual
/// user passes up a chance, its team takes only a sure chance (`shot_sure_quality_pm`) for this many
/// of its decision beats, or until the ball has gone back out of shooting range
/// ([`ball_out_of_shooting_range`]). A decision per chance, not a dice roll per AI frame: the window
/// is counted in the virtual user's own decision beats, so it lasts as long as the level's
/// decision interval makes it.
pub const SHOT_PATIENCE_BEATS: u32 = 16;

/// Where the ball counts as back out of shooting range for the patience window: the goal-mouth
/// chance from the ball below this share (permille) of the level's gate. Half the gate is about
/// 23 m out centrally for Professional (gate 90) and about 28 m for Amateur (gate 60).
pub const SHOT_PATIENCE_RANGE_PM: i64 = 500;

/// The level profile for `d`.
#[inline]
pub const fn level_profile(d: CpuDifficulty) -> &'static LevelProfile {
    &LEVEL_PROFILES[d.level() as usize]
}

/// The level the human side's AI teammates and keeper play at: one fixed profile, whatever level
/// the CPU opponent is set to. FIFA's difficulty is the opponent's ("set the difficulty level of
/// your opponent"; EA's Player Based Difficulty names "Star players on the CPU's AI team"); EA tunes
/// "AI teammates" separately from "CPU controlled players on the opposing team" (FIFA 21 TU6), and
/// the user's AI teammates and keepers also play online, where there is no difficulty at all. So a
/// level changes only the CPU side, and the person's side is the same reference at every level
/// (Professional, FIFA's middle level). Sources in `docs/cpu-difficulty-levels.md`.
pub const HUMAN_SIDE_AI_LEVEL: CpuDifficulty = CpuDifficulty::Professional;

/// The level `side`'s AI plays at: the configured level for a CPU side, [`HUMAN_SIDE_AI_LEVEL`]
/// for the AI teammates and keeper of a human side.
#[inline]
pub fn side_ai_level(state: &MatchState, side: TeamSide) -> CpuDifficulty {
    let ctrl = match side {
        TeamSide::Home => state.rules.home_controller,
        TeamSide::Away => state.rules.away_controller,
    };
    match ctrl {
        crate::config::SideController::Cpu(d) => d,
        crate::config::SideController::Human => HUMAN_SIDE_AI_LEVEL,
    }
}

/// `Some(profile)` when `side` is CPU-controlled (execution error applies to the CPU's own kicks
/// and touches only; a human's kicks carry his own input and assistance error).
#[inline]
pub fn cpu_side_profile(state: &MatchState, side: TeamSide) -> Option<&'static LevelProfile> {
    let ctrl = match side {
        TeamSide::Home => state.rules.home_controller,
        TeamSide::Away => state.rules.away_controller,
    };
    match ctrl {
        crate::config::SideController::Cpu(d) => Some(level_profile(d)),
        crate::config::SideController::Human => None,
    }
}

/// The execution-error profile behind a kick or touch of `side`: the CPU side's level, or, when the
/// kick comes from the CPU's virtual user driving a human side (a frame tagged
/// `RESERVED_VIRTUAL_USER_FLAG`: the auto-pilot, "sim to end"), the human side's AI level
/// (`HUMAN_SIDE_AI_LEVEL`). FIFA's CPU AI is "the virtual user controlling the team"; its execution
/// error is the virtual user's, whichever side it drives. A person's own kicks carry none (his
/// error is his own stick and power bar).
#[inline]
pub fn execution_profile(state: &MatchState, side: TeamSide, virtual_user: bool) -> Option<&'static LevelProfile> {
    cpu_side_profile(state, side).or_else(|| virtual_user.then(|| level_profile(HUMAN_SIDE_AI_LEVEL)))
}

/// Permille multiplier on the attribute-based shot error under the execution profile `p`: the
/// level's shot error relative to Professional (1000 with none, so a person's shot carries the
/// same error as a Professional CPU's).
#[inline]
pub fn shot_error_pm(p: Option<&LevelProfile>) -> i64 {
    p.map_or(1_000, |p| p.shot_err_pm)
}

/// Permille multiplier on the attribute-based aim error of a header under `p` (1000 with none):
/// the level's shot error relative to Professional (`shot_err_pm`), as for a foot shot.
#[inline]
pub fn header_error_pm(p: Option<&LevelProfile>) -> i64 {
    p.map_or(1_000, |p| p.shot_err_pm)
}

/// Permille multiplier on the attribute-based pass error under `p` (1000 with none).
#[inline]
pub fn pass_error_pm(p: Option<&LevelProfile>) -> i64 {
    p.map_or(1_000, |p| p.pass_err_pm * CPU_PASS_ERR_BASE_PM / 1_000)
}

/// Pace error (permille of the solved pass distance) under `p` (0 with none).
#[inline]
pub fn pass_pace_error_pm(p: Option<&LevelProfile>) -> i64 {
    p.map_or(0, |p| p.pass_pace_err_pm)
}

/// Chance (permille, before the shot's situational error multiplier) that a shot under `p` is
/// mis-hit over the bar (0 with none: a person's high misses come from his own power bar).
#[inline]
pub fn shot_sky_pm(p: Option<&LevelProfile>) -> i64 {
    p.map_or(0, |p| p.shot_sky_pm)
}

/// First-touch tolerance change (mm/s) under `p` (0 with none).
#[inline]
pub fn touch_adjust_mm_s(p: Option<&LevelProfile>) -> i64 {
    p.map_or(0, |p| p.touch_adj_mm_s)
}

/// Permille multiplier on the attribute-based shot error of `side`'s kick (1000 for a human side).
#[inline]
pub fn cpu_shot_error_pm(state: &MatchState, side: TeamSide) -> i64 {
    shot_error_pm(cpu_side_profile(state, side))
}

/// Permille multiplier on the attribute-based pass error of `side`'s kick (1000 for a human side).
#[inline]
pub fn cpu_pass_error_pm(state: &MatchState, side: TeamSide) -> i64 {
    pass_error_pm(cpu_side_profile(state, side))
}

/// Pace error (permille of the solved pass distance) for `side`'s CPU passes (0 for a human side).
#[inline]
pub fn cpu_pass_pace_error_pm(state: &MatchState, side: TeamSide) -> i64 {
    pass_pace_error_pm(cpu_side_profile(state, side))
}

/// Chance (permille) that a CPU shot of `side` is mis-hit over the bar (0 for a human side).
#[inline]
pub fn cpu_shot_sky_pm(state: &MatchState, side: TeamSide) -> i64 {
    shot_sky_pm(cpu_side_profile(state, side))
}

/// First-touch tolerance change (mm/s) for `side`'s receivers (0 for a human side).
#[inline]
pub fn cpu_touch_adjust_mm_s(state: &MatchState, side: TeamSide) -> i64 {
    touch_adjust_mm_s(cpu_side_profile(state, side))
}

/// The CPU's lateral pass error at Professional relative to the attribute-based error (FIFA's CPU
/// Pass Error slider analogue; calibrated by measurement).
pub const CPU_PASS_ERR_BASE_PM: i64 = 5_000;

#[derive(Clone, Copy, Debug)]
pub struct AiMoveIntent {
    pub move_dir: Vec2,
    pub sprint: bool,
    pub jockey: bool,
    /// A committed dive, scheduled backward from the ball's arrival ([`schedule_dive`]).
    pub trigger_dive: Option<DiveTrigger>,
}

/// The control touch: ticks a carrier needs on the ball before he plays a pass he is not forced
/// into. FIFA 11's first fix was "ping-pong passing" (EA, "Personality goes a long way"): with Pro
/// Passing "you won't get many chances at first-time passing ... taking a slight touch by stopping
/// the ball should give a better outcome" (PlayStation LifeStyle review) and players "take the ball
/// into their stride before getting another pass away" (Footy Boots review). In 4v4 free play the
/// second touch follows the first after 0.93 s on average and 0.35 s at the quickest, with 2.39
/// touches per possession (J. Human Kinetics 2025, touch restrictions in small-sided games); 3v3
/// players keep the ball about 2 s over three touches (Christopher et al. 2016). The quickest
/// measured touch (0.35 s) is the best dribbler's; 0.5 s at Dribbling 70, 0.65 s at 40.
/// An opponent this close can tackle before the control touch is finished: one 0.6 m step plus the
/// standing tackle's boot reach (`sim::STAND_TACKLE_BOOT_REACH_MM`, 0.59 m).
const FIRST_TIME_TACKLE_MM: i64 = 1_200;

pub fn control_touch_ticks(attrs: &crate::PlayerAttributes) -> u16 {
    (21 + (99 - i64::from(attrs.dribbling)).max(0) * 3 / 10) as u16
}

/// Power-bar curve of a pass (`execute_kick`'s `pref_dist`): an empty bar aims 4.5 m, a full bar
/// 33 m. The footballer's leg, the same in every format (the former 5v5 curve was 3.8 + 22.5 m).
pub const PASS_POWER_BASE_MM: i64 = 4_500;
pub const PASS_POWER_SPAN_MM: i64 = 28_500;

/// Computes exact desired charge ticks (`1..=22`) matching `execute_kick`'s `pref_dist` curve
/// so CPU passes/lobs arrive crisp at the intended teammate instead of falling short. Power
/// depends on the distance only, never on the format.
pub fn desired_pass_charge_ticks(dist: Fp, is_lob: bool) -> u8 {
    let raw = (((dist.to_milli() - PASS_POWER_BASE_MM).max(0) * 22) / PASS_POWER_SPAN_MM).clamp(4, 20) as u8;
    if is_lob {
        raw.clamp(9, 19)
    } else {
        raw
    }
}

/// Deterministically projects the ball's full 3D `(x, y, z)` coordinates `ticks_ahead` into the future
/// using the exact shared `step_free_ball_kinematics` physics stepper (`step_ball` parity).
pub fn predict_ball_3d_at_ticks(state: &MatchState, ticks_ahead: u32) -> Vec3 {
    if ticks_ahead == 0 {
        return state.ball.pos;
    }
    if let Some((owner_side, owner_idx)) = state.ball.owner {
        let p = &state.players[owner_side.index()][owner_idx];
        let dt_total = Fp::from_ratio(ticks_ahead.min(18) as i64, 60);
        let xy = (state.ball.pos.xy() + p.vel.scale(dt_total)).clamp_box(
            state.format.half_length(),
            state.format.half_width(),
        );
        return Vec3::new(xy.x, xy.y, state.ball.pos.z);
    }

    let mut pos = state.ball.pos;
    let mut vel = state.ball.vel;
    let mut spin_side = state.ball.spin_side;
    let mut spin_top = state.ball.spin_top;
    let half_len = state.format.half_length();
    let half_wid = state.format.half_width();

    let steps = ticks_ahead.min(96);
    for _ in 0..steps {
        step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
        let clamped_xy = pos.xy().clamp_box(half_len, half_wid);
        pos.x = clamped_xy.x;
        pos.y = clamped_xy.y;
        if pos.z <= Fp::from_milli(10) && vel.xy().len_sq() < Fp::from_milli(25) {
            break;
        }
    }
    pos
}

/// Deterministically projects the ball's `(x, y)` ground coordinates `ticks_ahead` into the future.
#[inline]
pub fn predict_ball_xy_at_ticks(state: &MatchState, ticks_ahead: u32) -> Vec2 {
    predict_ball_3d_at_ticks(state, ticks_ahead).xy()
}

/// Scenario-based goalkeeper movement / dive intent for `players[side][0]`.
///
/// Pure view over [`decide_goalkeeper`] (which also returns the updated [`GoalkeeperBrain`]); the
/// simulation calls `decide_goalkeeper` and stores the brain so commitments and hysteresis persist.
pub fn compute_goalkeeper_intent(
    state: &MatchState,
    side: TeamSide,
    human_gk_rush: bool,
) -> AiMoveIntent {
    decide_goalkeeper(state, side, human_gk_rush).0
}

/// Returns `(button, charge_ticks, aim)`; `charge_ticks` is already scaled to the button's power bar.
/// Scans the pitch for the safest GK outlet pass or lofted clearance so the Goalkeeper
/// never distributes blindly into an opposing striker standing in the box.
pub fn choose_safe_gk_distribution(state: &MatchState, side: TeamSide) -> (u16, u16, Vec2) {
    let s_idx = side.index();
    let opp_idx = side.opponent().index();
    let gk_pos = state.players[s_idx][0].pos;
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let forward_vec = Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO);

    let mut best_short: Option<(Vec2, Fp, Fp)> = None;
    let mut best_long: Option<(Vec2, Fp, Fp)> = None;

    for mate in state.players[s_idx].iter().skip(1) {
        if mate.sent_off {
            continue;
        }
        let to_mate = mate.pos - gk_pos;
        if state.five_outlets_and_cover && (to_mate.dot(forward_vec) < Fp::ZERO || !available_for_shape(mate)) {
            continue;
        }
        let dist = to_mate.len();
        if dist < Fp::from_milli(3_200) {
            continue;
        }
        let dir = to_mate.normalize_or_zero();

        let mut opp_clear = Fp::from_milli(18_000);
        let mut lane_clear = Fp::from_milli(12_000);
        for opp in &state.players[opp_idx] {
            if opp.sent_off {
                continue;
            }
            opp_clear = opp_clear.min(opp.pos.dist(mate.pos));
            let rel = opp.pos - gk_pos;
            let along = rel.dot(dir);
            if along > Fp::from_milli(900) && along < dist + Fp::from_milli(600) {
                let closest = gk_pos + dir.scale(along);
                lane_clear = lane_clear.min(opp.pos.dist(closest));
                // A presser can close the lane before the pass gets there.
                // Limit the read to the first 350 ms and keep today's blocker.
                if state.five_outlets_and_cover {
                    let horizon = Fp::from_milli((along.to_milli() / 16).min(350));
                    let future = opp.pos + opp.vel.scale(horizon);
                    lane_clear = lane_clear.min(future.dist(closest_on_segment(gk_pos, mate.pos, future)));
                }
            }
        }

        let fwd_gain = (mate.pos.x - gk_pos.x).mul(Fp::from_int(attack_sign as i32));
        // A short distribution reaches 32 m: the keeper's leg, not the pitch, sets it.
        let short_max = Fp::from_milli(32_000);
        if dist <= short_max
            && lane_clear >= Fp::from_milli(2_400)
            && opp_clear >= Fp::from_milli(3_100)
        {
            let short_score = opp_clear.mul(Fp::from_milli(2_100))
                + lane_clear.mul(Fp::from_milli(2_400))
                + fwd_gain.mul(Fp::from_milli(260))
                - (dist - Fp::from_milli(12_000)).abs().mul(Fp::from_milli(280));
            if best_short.is_none_or(|(_, _, bs)| short_score > bs) {
                best_short = Some((dir, dist, short_score));
            }
        }

        let long_score = opp_clear.mul(Fp::from_milli(1_800)) + fwd_gain.mul(Fp::from_milli(420));
        if best_long.is_none_or(|(_, _, bl)| long_score > bl) {
            best_long = Some((dir, dist, long_score));
        }
    }

    if let Some((dir, dist, _)) = best_short {
        let charge = desired_pass_charge_ticks(dist, false) as u16;
        return (BTN_PASS, charge_units_to_ticks(charge.clamp(6, 18), BTN_PASS), dir);
    }

    if let Some((dir, dist, _)) = best_long {
        let charge = desired_pass_charge_ticks(dist, true) as u16;
        return (BTN_LOB, charge_units_to_ticks(charge.clamp(11, 19), BTN_LOB), dir);
    }

    let flank_y = if gk_pos.y >= Fp::ZERO {
        Fp::from_milli(-380)
    } else {
        Fp::from_milli(380)
    };
    (
        BTN_LOB,
        charge_units_to_ticks(14, BTN_LOB),
        Vec2::new(forward_vec.x, flank_y).normalize_or_zero(),
    )
}

// ---------------------------------------------------------------------------------------------
// Goalkeeper scenario brain (see `docs/goalkeeper-ai.md`).
// ---------------------------------------------------------------------------------------------

use crate::state::{GkScenario, GoalkeeperBrain};

/// Keeper style derived from attributes (documented in `docs/goalkeeper-ai.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GkStyle {
    /// `positioning >= 80 && pace >= 60`: large sweep radius, smaller sweep margin.
    Sweeper,
    /// `goalkeeping >= 85 && strength >= 70`: larger cross command zone, smaller claim margin.
    Commanding,
    /// Everyone else: stays close to the goal, sweeps only inside a short radius.
    Line,
}

/// Attribute + difficulty derived goalkeeper decision parameters (all integer millimetres / ticks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GkProfile {
    pub style: GkStyle,
    pub difficulty: CpuDifficulty,
    /// Max distance from the goal centre at which the keeper will sweep a loose ball.
    pub sweep_radius_mm: i64,
    /// Max distance from the goal centre at which the keeper will claim a high ball.
    pub command_radius_mm: i64,
    /// Arrival advantage (ticks) over the best attacker required to claim a cross / collect in the box.
    pub claim_margin_ticks: i64,
    /// Arrival advantage (ticks) over the best attacker required to sweep outside the box.
    pub sweep_margin_ticks: i64,
    /// Shot reflex latency added on top of the attribute latency and the human floor (ticks).
    pub react_adjust_ticks: i64,
    /// Max deterministic judgement error (ticks) applied to the keeper's own arrival estimate.
    pub judgement_err_ticks: i64,
}

/// Derives the keeper style from attributes.
pub const fn goalkeeper_style(a: &crate::snapshot::PlayerAttributes) -> GkStyle {
    if a.positioning >= 80 && a.pace >= 60 {
        GkStyle::Sweeper
    } else if a.goalkeeping >= 85 && a.strength >= 70 {
        GkStyle::Commanding
    } else {
        GkStyle::Line
    }
}

/// The level `side`'s keeper plays at: the CPU side's level, or [`HUMAN_SIDE_AI_LEVEL`] for the
/// keeper of a human-controlled side (the keeper is always AI).
pub fn side_gk_difficulty(state: &MatchState, side: TeamSide) -> CpuDifficulty {
    side_ai_level(state, side)
}

/// Builds the decision profile for `side`'s keeper.
pub fn goalkeeper_profile(state: &MatchState, side: TeamSide) -> GkProfile {
    let a = state.players[side.index()][0].attributes;
    let gk = a.goalkeeping as i64;
    let pos = a.positioning as i64;
    let pace = a.pace as i64;
    let difficulty = side_gk_difficulty(state, side);
    let style = goalkeeper_style(&a);
    let box_mm = state.format.penalty_box_depth_mm;
    let ga_mm = box_mm / 3;

    // Line / commanding keepers sweep inside the box; a sweeper keeper reaches up to half a box beyond it.
    let line_f = ((pos + pace - 100) * 1_000 / 90).clamp(250, 800);
    let sweep_radius_mm = match style {
        GkStyle::Sweeper => box_mm + (((pos + pace - 140).clamp(0, 100)) * box_mm) / 200,
        GkStyle::Commanding => ga_mm + ((box_mm - ga_mm) * line_f * 1_100) / 1_000_000,
        GkStyle::Line => ga_mm + ((box_mm - ga_mm) * line_f) / 1_000,
    };

    let mut cmd_f = (900 + (gk + pos - 150) * 8).clamp(750, 1_350);
    if style == GkStyle::Commanding {
        cmd_f = cmd_f * 1_150 / 1_000;
    }
    let command_radius_mm = (ga_mm * cmd_f) / 1_000;

    let lp = level_profile(difficulty);
    let (claim_base, sweep_base, react_adjust_ticks, judgement_err_ticks) =
        (lp.gk_claim_base, lp.gk_sweep_base, lp.gk_react_extra_ticks, lp.gk_judgement_err_ticks);
    let claim_margin_ticks = (claim_base - (gk - 75) / 10
        - i64::from(style == GkStyle::Commanding))
    .max(2);
    let sweep_margin_ticks =
        (sweep_base - (pos - 75) / 10 - if style == GkStyle::Sweeper { 2 } else { 0 }).max(4);

    GkProfile {
        style,
        difficulty,
        sweep_radius_mm,
        command_radius_mm,
        claim_margin_ticks,
        sweep_margin_ticks,
        react_adjust_ticks,
        judgement_err_ticks,
    }
}

/// The keeper treats an opposing carrier within this distance of the goal centre as a shooting
/// threat (mm), and reacts to a shot struck within `GK_SHOT_REACT_DIST_MM` of his line. Absolute
/// football distances, the same in every format (were 20 m and 26.5 m in 5v5).
pub const GK_SHOOTING_RANGE_MM: i64 = 25_000;
pub const GK_SHOT_REACT_DIST_MM: i64 = 31_000;
/// How far outside the frame (mm, past a post or over the bar, at the goal line) a shot's flight
/// may be heading and still have the keeper go for it; wider or higher than this he leaves it.
/// In open event data a keeper stops a shot that was going to miss on 11 of 1,880 off-target
/// shots (0.6%). At Professional over 24 matches the sim's keeper was credited with a save on 41
/// of 316 such shots in 5v5 and 19 of 115 in 11v11 without this rule, and on 22 of 320 and 11 of
/// 107 with it (`docs/shot-volume-and-accuracy.md`). Half a metre is the near miss he cannot
/// tell from a shot on target [estimate].
pub const GK_LEAVE_MARGIN_MM: i64 = 500;

/// Keeper distances from his own goal line (mm). The goal frame is the same 7.32 x 2.44 m in every
/// format, so these are absolute (the former 5v5 values were 1380-3800 / 22 m / 880 / 1250 /
/// 1450 / 900 / 3800 mm).
/// Set position (`reports/FIFA 10-12 keeper positioning.md`, measured in
/// `docs/keeper-positioning.md`): the keeper stands on the bisector of the angle the ball makes
/// with the posts, off his line by a fraction of the ball's distance
/// ([`GK_SET_DEPTH_PERMILLE`]), never shallower than [`GK_MIN_SET_DEPTH_MM`] and, while the ball
/// is within shooting range, never deeper than [`GK_SET_DEPTH_NEAR_MAX_MM`] (the top of the
/// 1.5-2.75 m coaching sources give for a set keeper; EA pulled FIFA 11's keeper back after
/// FIFA 10's came out "so soon and so far" that chips beat him). Beyond shooting range he steps
/// up at the same rate, to [`GK_SET_GOAL_AREA_MARGIN_MM`] inside the edge of his goal area at
/// most. The rule is the same for every keeper and every format: only the goal-area depth comes
/// from the pitch.
pub const GK_MIN_SET_DEPTH_MM: i64 = 1_000;
pub const GK_SET_DEPTH_NEAR_MAX_MM: i64 = 2_750;
/// The deepest set position stays this far inside the goal area (momentum overshoot included).
pub const GK_SET_GOAL_AREA_MARGIN_MM: i64 = 600;
/// Set depth per metre of ball distance, in thousandths: 0.38, the measured position of
/// professional keepers in an "aggressive set". It reaches the 2.75 m cap with the ball 7.2 m
/// out, so the fraction only decides how he stands against a ball closer than that. One sixth
/// (the coached figure for ordinary shots) was tried first and kept out 35% of on-target shots
/// from 6-11 m against 46% before the change, in both formats; 0.38 keeps out 42-45%.
pub const GK_SET_DEPTH_PERMILLE: i64 = 380;
/// One-on-one (an uncovered carrier inside the penalty area): the cap on the same fraction
/// rises from [`GK_SET_DEPTH_NEAR_MAX_MM`] to the edge of his goal area, and he stops advancing
/// once that would bring him within [`GK_ONE_V_ONE_HOLD_GAP_MM`] of the ball.
pub const GK_ONE_V_ONE_PERMILLE: i64 = 380;
pub const GK_ONE_V_ONE_HOLD_GAP_MM: i64 = 6_000;
/// Ready stance for a high ball the keeper will not claim.
const GK_CROSS_HOLD_DEPTH_MM: i64 = 1_450;
/// Dead-ball stance at an opposing corner (also where `sim.rs` places him).
pub const GK_CORNER_STANCE_DEPTH_MM: i64 = 1_650;
/// Dead-ball stance at an opposing free kick near the box.
const GK_FREE_KICK_STANCE_DEPTH_MM: i64 = 1_000;
/// Holding the ball: step to this depth toward the outlet angle.
const GK_POSSESSION_DEPTH_MM: i64 = 4_600;

/// Own-goal relative geometry: `depth` is distance from the own goal line into the pitch.
#[derive(Clone, Copy)]
struct GkGeo {
    goal_x: Fp,
    into: Fp,
    goal_hw: Fp,
    box_depth: Fp,
    box_hw: Fp,
    ga_depth: Fp,
    ga_hw: Fp,
}

impl GkGeo {
    fn new(state: &MatchState, side: TeamSide) -> Self {
        let attack_sign = side.attack_sign(state.second_half_swapped());
        let half_len = state.format.half_length();
        let box_depth = state.format.penalty_box_depth();
        let ga_depth = Fp::from_milli(state.format.goal_area_depth_mm());
        let goal_hw = state.format.goal_half_width();
        Self {
            goal_x: Fp::from_milli(-attack_sign * half_len.to_milli()),
            into: Fp::from_int(attack_sign as i32),
            goal_hw,
            box_depth,
            box_hw: state.format.penalty_box_half_width(),
            ga_depth,
            ga_hw: goal_hw + ga_depth,
        }
    }

    #[inline]
    fn depth(&self, pt: Vec2) -> Fp {
        (pt.x - self.goal_x).mul(self.into)
    }

    #[inline]
    fn point(&self, depth: Fp, y: Fp) -> Vec2 {
        Vec2::new(self.goal_x + self.into.mul(depth), y)
    }

    #[inline]
    fn goal_center(&self) -> Vec2 {
        Vec2::new(self.goal_x, Fp::ZERO)
    }

    #[inline]
    fn in_box(&self, pt: Vec2) -> bool {
        let d = self.depth(pt);
        d >= Fp::from_milli(-300) && d <= self.box_depth && pt.y.abs() <= self.box_hw
    }

    #[inline]
    fn in_goal_area(&self, pt: Vec2) -> bool {
        let d = self.depth(pt);
        d <= self.ga_depth && pt.y.abs() <= self.ga_hw
    }

    /// Post-to-post angle-bisector anchor on the goal line for a ball at `ball_xy`.
    fn bisect_anchor(&self, ball_xy: Vec2) -> Vec2 {
        let post_neg = Vec2::new(self.goal_x, -self.goal_hw);
        let post_pos = Vec2::new(self.goal_x, self.goal_hw);
        let d_neg = ball_xy.dist(post_neg);
        let d_pos = ball_xy.dist(post_pos);
        let d_sum = (d_neg + d_pos).max(Fp::ONE);
        let y = self
            .goal_hw
            .mul(d_neg - d_pos)
            .div(d_sum)
            .clamp(-(self.goal_hw - Fp::from_milli(250)), self.goal_hw - Fp::from_milli(250));
        Vec2::new(self.goal_x, y)
    }
}

/// Deterministic judgement noise in `[-max, max]` ticks, re-drawn every half second.
fn gk_judgement_noise(state: &MatchState, side: TeamSide, max: i64) -> i64 {
    if max <= 0 {
        return 0;
    }
    let mut z = ((state.tick / 30) as u64) ^ ((side.index() as u64 + 1) << 40) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % (2 * max as u64 + 1)) as i64 - max
}

/// Race read for a loose ball: where / when the keeper meets it versus the best attacker and defender.
#[derive(Clone, Copy, Debug)]
struct LooseRead {
    gk_pt: Vec2,
    gk_t: i64,
    opp_t: i64,
    mate_t: i64,
}

const NO_REACH_TICKS: i64 = 200;

/// Where the sampled trajectory ends when the ball has come to rest inside the read horizon. A ball
/// at rest stays where it is, so a race for it does not end at the last waypoint.
fn trajectory_rest_point(waypoints: &[Vec3; 21]) -> Option<Vec2> {
    let last = waypoints[20];
    (last == waypoints[19] && last.z <= Fp::from_milli(10)).then(|| last.xy())
}

/// First waypoint tick `p` can reach with the ball no higher than `reach_z`; for a ball that comes
/// to rest, his running time to the rest point when that is past the horizon.
fn first_reach_ticks(p: &PlayerState, waypoints: &[Vec3; 21], reach_z: Fp) -> i64 {
    for (i, pt3) in waypoints.iter().enumerate() {
        let t = (i as u32 + 1) * 4;
        if pt3.z <= reach_z && estimate_ticks_to_point(p, pt3.xy()) <= t {
            return t as i64;
        }
    }
    trajectory_rest_point(waypoints).map_or(NO_REACH_TICKS, |rest| {
        i64::from(estimate_ticks_to_point(p, rest)).min(NO_REACH_TICKS)
    })
}

/// Reads the loose-ball race. The keeper's point is the first waypoint he reaches (with `err` ticks of
/// judgement error) that satisfies `region` at a height he can play (`2.9m` with hands in the box, else `1.2m`).
fn read_loose_ball(
    state: &MatchState,
    side: TeamSide,
    geo: &GkGeo,
    waypoints: &[Vec3; 21],
    err: i64,
    opp_reach_z: Fp,
    region: impl Fn(Vec2) -> bool,
) -> Option<LooseRead> {
    let gk = &state.players[side.index()][0];
    let mut found: Option<(Vec2, i64)> = None;
    for (i, pt3) in waypoints.iter().enumerate() {
        let t = ((i as i64) + 1) * 4;
        let pt = pt3.xy();
        if !region(pt) {
            continue;
        }
        let reach_z = if geo.in_box(pt) {
            Fp::from_milli(2_900)
        } else {
            Fp::from_milli(1_200)
        };
        if pt3.z > reach_z {
            continue;
        }
        let need = estimate_ticks_to_point(gk, pt) as i64 + err;
        if need <= t {
            found = Some((pt, t));
            break;
        }
    }
    if found.is_none() {
        if let Some(rest) = trajectory_rest_point(waypoints).filter(|r| region(*r)) {
            found = Some((rest, i64::from(estimate_ticks_to_point(gk, rest)) + err));
        }
    }
    let (gk_pt, gk_t) = found?;
    let mut opp_t = NO_REACH_TICKS;
    for op in state.players[side.opponent().index()].iter().skip(1) {
        if !op.sent_off {
            opp_t = opp_t.min(first_reach_ticks(op, waypoints, opp_reach_z));
        }
    }
    let mut mate_t = NO_REACH_TICKS;
    for mate in state.players[side.index()].iter().skip(1) {
        if !mate.sent_off {
            mate_t = mate_t.min(first_reach_ticks(mate, waypoints, Fp::from_milli(2_300)));
        }
    }
    Some(LooseRead {
        gk_pt,
        gk_t,
        opp_t,
        mate_t,
    })
}

#[inline]
fn gk_intent(move_dir: Vec2, sprint: bool, jockey: bool) -> AiMoveIntent {
    AiMoveIntent {
        move_dir,
        sprint,
        jockey,
        trigger_dive: None,
    }
}

/// Steers to `target`, sprinting only beyond `sprint_beyond` and setting the feet within `jockey_within`.
fn gk_move_to(p: &PlayerState, target: Vec2, sprint_beyond: Fp, jockey_within: Fp) -> AiMoveIntent {
    let delta = target - p.pos;
    let dist = delta.len();
    if dist < Fp::from_milli(160) {
        return gk_intent(Vec2::ZERO, false, true);
    }
    gk_intent(delta.normalize_or_zero(), dist > sprint_beyond, dist < jockey_within)
}

/// Stage 2 shot-stopping: reflex-latency gated (`goalkeeping` + difficulty + line-of-sight screen) lateral
/// shuffle or dive. Returns `None` when no shot is incoming or it is not on a guardable line.
fn gk_shot_save(
    state: &MatchState,
    side: TeamSide,
    geo: &GkGeo,
    profile: &GkProfile,
) -> Option<AiMoveIntent> {
    let p = &state.players[side.index()][0];
    let ball_xy = state.ball.pos.xy();
    let ball_vel_xy = state.ball.vel.xy();
    let vel_toward_goal = -ball_vel_xy.x.mul(geo.into);
    let dist_ball_to_goal_x = geo.depth(ball_xy).abs();
    // The keeper reacts to a shot struck within 31 m of his line: the same strike, the same goal.
    let max_shot_react_dist = Fp::from_milli(GK_SHOT_REACT_DIST_MM);
    let live_shot = state.ball.shot_launched_tick > 0;
    // A fast ball on frame (deflection / header) counts as a shot even without a struck-shot flag.
    let on_frame_fast = vel_toward_goal > Fp::from_milli(9_000) && {
        let t = dist_ball_to_goal_x.div(vel_toward_goal.max(Fp::ONE));
        (ball_xy.y + ball_vel_xy.y.mul(t)).abs() <= geo.goal_hw + Fp::from_milli(1_000)
    };
    if state.ball.owner.is_some()
        || !matches!(p.action, PlayerActionState::Normal)
        || vel_toward_goal <= Fp::from_milli(5_200)
        || dist_ball_to_goal_x >= max_shot_react_dist
        || dist_ball_to_goal_x <= Fp::from_milli(220)
        || !(live_shot || on_frame_fast)
    {
        return None;
    }

    let gk_skill = p.attributes.goalkeeping as i64;
    // Human GK reflex latency ([`gk_reaction_ticks`], then the level adds 0-2 ticks: `LevelProfile`)
    // + FIFA 23 Line-of-Sight screen penalty (+50ms). No level beats the human floor.
    let base_react = (gk_reaction_ticks(gk_skill) + profile.react_adjust_ticks.max(0)) as u32;
    let mut screened = false;
    if live_shot {
        let ray = p.pos - state.ball.shot_origin;
        let ray_len = ray.len();
        if ray_len > Fp::from_milli(1_500) {
            let ray_dir = ray.normalize_or_zero();
            'outer: for (t_i, team_arr) in state.players.iter().enumerate() {
                for (p_i, other) in team_arr.iter().enumerate() {
                    if other.sent_off || (t_i == side.index() && p_i == 0) {
                        continue;
                    }
                    let rel = other.pos - state.ball.shot_origin;
                    let along = rel.dot(ray_dir);
                    if along > Fp::from_milli(700) && along < ray_len - Fp::from_milli(700) {
                        let perp = (rel - ray_dir.scale(along)).len();
                        if perp <= Fp::from_milli(850) {
                            screened = true;
                            break 'outer;
                        }
                    }
                }
            }
        }
    }
    let react_ticks = base_react + if screened { 3 } else { 0 };
    if live_shot && state.tick.saturating_sub(state.ball.shot_launched_tick) < react_ticks {
        // Still inside the reflex latency window: hold a balanced set stance.
        return Some(gk_intent(Vec2::ZERO, false, true));
    }

    // A shot that will miss is left. The keeper reads the ball's flight to his goal line and, when
    // it will pass more than [`GK_LEAVE_MARGIN_MM`] outside a post or over the bar, he stays set
    // and watches it go: he does not dive at it or tip it. A ball that stops short of the line
    // is still his to deal with.
    if let Some((cross_y, cross_z)) = crate::sim::predict_goal_line_crossing(
        state.ball.pos,
        state.ball.vel,
        state.ball.spin_side,
        state.ball.spin_top,
        geo.goal_x,
    ) {
        let margin = Fp::from_milli(GK_LEAVE_MARGIN_MM);
        if cross_y.abs() > geo.goal_hw + margin || cross_z > state.format.goal_height() + margin {
            return Some(gk_intent(Vec2::ZERO, false, true));
        }
    }

    // Arrival tick and point at the hands' plane (the glove reaches out in front of the body),
    // integrated with the free-ball model (drag, spin, gravity), which is where a scheduled dive
    // must meet the ball.
    let hands_x = p.pos.x + geo.into.mul(Fp::from_milli(DIVE_HAND_LEAD_MM));
    let (pred_ticks, proj_3d) = {
        let mut pos = state.ball.pos;
        let mut vel = state.ball.vel;
        let mut spin_side = state.ball.spin_side;
        let mut spin_top = state.ball.spin_top;
        let mut t = 0_u32;
        while t < 60 && (pos.x - hands_x).mul(geo.into) > Fp::ZERO {
            step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
            t += 1;
        }
        (t.max(1), pos)
    };
    let projected_y = proj_3d.y;
    let projected_z = proj_3d.z.max(Fp::ZERO);
    let max_guard_y = geo.goal_hw + Fp::from_milli(950);
    if projected_y.abs() > max_guard_y {
        return None;
    }

    let lateral_gap = projected_y - p.pos.y;
    let dive_reach = Fp::from_milli(1_850 + gk_skill * 12);
    if lateral_gap.abs() > Fp::from_milli(480) && lateral_gap.abs() <= dive_reach {
        let gap_mm = lateral_gap.abs().to_milli();
        // `pred_ticks` counts from the state this decision reads; the launch tick is the next one.
        let arrival_from_launch = pred_ticks.saturating_sub(1).max(1);
        match schedule_dive(gap_mm, projected_z.to_milli(), arrival_from_launch, gk_skill) {
            DivePlan::Commit {
                kind,
                start_offset,
                burst_mm_s,
            } => {
                let dive_dir = Vec2::new(
                    geo.into.mul(Fp::from_milli(180)),
                    Fp::from_int(lateral_gap.signum_int()),
                )
                .normalize_or_zero();
                return Some(AiMoveIntent {
                    move_dir: dive_dir,
                    sprint: true,
                    jockey: false,
                    trigger_dive: Some(DiveTrigger {
                        dir: dive_dir,
                        kind,
                        start_offset,
                        burst_mm_s,
                        takeoff_vz_mm_s: dive_height_vz_mm_s(projected_z.to_milli()),
                    }),
                });
            }
            // Too early for any kind: stay set and track the intercept until the deadline.
            // No kind fits (too late, or beyond the time-limited reach): no futile dive, the
            // keeper shuffles toward the intercept and watches (FIFA "desperation" class).
            DivePlan::Wait | DivePlan::NoDive => {}
        }
    }
    if lateral_gap.abs() <= dive_reach + Fp::from_milli(650) {
        let intercept = Vec2::new(p.pos.x, projected_y.clamp(-geo.goal_hw, geo.goal_hw));
        return Some(gk_intent(
            (intercept - p.pos).normalize_or_zero(),
            lateral_gap.abs() > Fp::from_milli(900),
            true,
        ));
    }
    None
}

/// A committed dive handed from the keeper AI to the sim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiveTrigger {
    /// Unit dive direction (lateral, slightly into the pitch).
    pub dir: Vec2,
    /// `DIVE_KIND_*`.
    pub kind: u8,
    /// Ticks of launch skipped (compression, `<= DIVE_LAUNCH_COMPRESS_MAX_TICKS[kind]`).
    pub start_offset: u8,
    /// Warped lateral speed so the glove meets the intercept at the contact tick.
    pub burst_mm_s: u16,
    /// Take-off vertical speed the intercept height asks for (0: the kind's own flight).
    pub takeoff_vz_mm_s: u16,
}

/// Outcome of the backward dive scheduler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivePlan {
    /// Launch now; hand contact lands within `DIVE_CONTACT_TOLERANCE_TICKS` of arrival.
    Commit {
        kind: u8,
        start_offset: u8,
        burst_mm_s: u16,
    },
    /// The ball arrives later than the slowest fitting kind's contact tick: hold and re-plan.
    Wait,
    /// No kind can reach the intercept in time: take a non-dive behaviour.
    NoDive,
}

/// Geometric dive class of the intercept (report "Dive lifecycle constants for Agent P"): height
/// band low `< 0.6 m`, mid `0.6-1.5 m`, high `> 1.5 m`; lateral offset collapse `<= 1.0 m`, mid
/// `1.0-2.0 m`, full extension `> 2.0 m`; the larger class wins.
pub fn select_dive_kind(lateral_gap_mm: i64, ball_z_mm: i64) -> u8 {
    use crate::state::{DIVE_KIND_FULL, DIVE_KIND_LOW, DIVE_KIND_MID};
    let gap = lateral_gap_mm.abs();
    let by_height = if ball_z_mm > DIVE_HIGH_MIN_Z_MM {
        DIVE_KIND_FULL
    } else if ball_z_mm >= DIVE_MID_MIN_Z_MM {
        DIVE_KIND_MID
    } else {
        DIVE_KIND_LOW
    };
    let by_reach = if gap > DIVE_FULL_MIN_GAP_MM {
        DIVE_KIND_FULL
    } else if gap > DIVE_LOW_MAX_GAP_MM {
        DIVE_KIND_MID
    } else {
        DIVE_KIND_LOW
    };
    by_height.max(by_reach)
}

/// Distance (mm) in front of the keeper's centre at which the hands meet a shot.
pub const DIVE_HAND_LEAD_MM: i64 = 700;
/// Minimum shot reaction hold (ticks) before any save movement: 0.18 s, one standard deviation
/// below the measured mean (Ibrahim et al. 2019, elite keepers: 211 +- 25 ms from stimulus to
/// dive onset, with no effect of posture or height).
pub const DIVE_REACTION_FLOOR_TICKS: i64 = 11;

/// A keeper's shot reaction (ticks) for his `goalkeeping`: the measured mean of 211 ms (13 ticks)
/// at 70, a tick faster per 15 points above it down to the floor ([`DIVE_REACTION_FLOOR_TICKS`],
/// reached at 100) and a tick slower per 15 below it, at most 15 (0.25 s). FIFA 11: "reflex
/// attributes decides the keeper's reaction times". It was 10 ticks (0.17 s) for every keeper
/// rated 60 or more, faster than any measured keeper's mean (`docs/goalkeeper-reach.md`).
#[inline]
pub fn gk_reaction_ticks(goalkeeping: i64) -> i64 {
    (13 - (goalkeeping - 70) / 15).clamp(DIVE_REACTION_FLOOR_TICKS, 15)
}

/// Typical close-range shot speed (mm/s): the median speed of shots struck within 9 m of the
/// keeper in CPU-vs-CPU matches at Legendary (21.4-21.6 m/s, both formats).
pub const GK_SPREAD_SHOT_SPEED_MM_S: i64 = 21_500;

/// Shooter distance (mm) inside which the keeper answers a shot with a spread instead of staying
/// set to dive: the distance a typical close-range shot ([`GK_SPREAD_SHOT_SPEED_MM_S`]) travels
/// in his reaction time ([`gk_reaction_ticks`]), so a shot from closer reaches him before he could
/// move. FIFA Training Centre: against a strike from within 1-6 m "the goalkeeper must initiate an
/// X-block technique before the attacking player strikes the ball at goal to have any chance of
/// making contact with the ball"; England Football uses the spread "three to eight yards away from
/// the ball". About 4.7 m at Goalkeeping 70-84 (13 ticks), 3.9 m at 100. Beyond it the dive
/// covers more: in this model a keeper rated 82 who dives reaches a 21.5 m/s low shot 1.3 m to his
/// side when it is struck 5 m away, 1.6 m at 7 m, against the spread's 0.9 m
/// (`docs/goalkeeper-reach.md`).
#[inline]
pub fn gk_spread_range_mm(goalkeeping: i64) -> i64 {
    GK_SPREAD_SHOT_SPEED_MM_S * gk_reaction_ticks(goalkeeping) / 60
}
/// Ball-centre reach (mm) of a set spread to each side of the keeper: legs split, "as low to the
/// floor as possible", arms spread "as wide as they can" (England Football). Arm span is about
/// standing height (elite keepers about 1.9 m), so the hands sit about 0.85 m out with the arms
/// angled down, plus the ball's 0.11 m radius (estimate from body size).
pub const GK_SPREAD_REACH_MM: i64 = 950;
/// Highest ball (mm) the spread blocks: the keeper is low, hands at most about shoulder height
/// while crouched, so a lifted shot or a chip goes over it (estimate from body size; the keeper
/// still blocks with the ordinary standing reach above it once he has reacted).
pub const GK_SPREAD_MAX_Z_MM: i64 = 1_500;

fn strike_wind_up(state: &MatchState, shooter: &PlayerState) -> bool {
    match shooter.action {
        PlayerActionState::Charging { button, .. } => button & BTN_SHOOT != 0,
        PlayerActionState::Striking { .. } => state.continuous_strike,
        _ => false,
    }
}

/// This tick's strike cue for `side`'s keeper: the tick an opponent carrier within
/// [`gk_spread_range_mm`] of him, with the keeper goal-side and on his feet, started winding up a
/// shot (his power-bar charge), held while the shot that follows is live; 0 otherwise. The keeper
/// reads the shooter's "trigger movement" (Premier League / Goalkeeper.com on Raya's spread: once
/// the striker "put his head down to strike the ball", the keeper "stepped forward" into the
/// spread). FIFA 11's keeper controls showed a human keeper "a red dot under players to signify
/// when they were about to shoot" (EA, GDC Europe 2011): the game gives the keeper this cue.
pub fn gk_strike_cue_tick(state: &MatchState, side: TeamSide, prev_cue: u32) -> u32 {
    let keeper = &state.players[side.index()][0];
    let Some((o_side, o_idx)) = state.ball.owner else {
        // Struck: the cue holds while the shot is still coming at him, in front of him and
        // travelling towards his goal. Blocked (a touch clears `shot_launched_tick`), past him or
        // going away, the save is over.
        let live_shot = state.ball.shot_launched_tick > 0
            && state.ball.last_touch_team == Some(side.opponent());
        let geo = GkGeo::new(state, side);
        let ball_xy = Vec2::new(state.ball.pos.x, state.ball.pos.y);
        let coming = geo.depth(ball_xy) > geo.depth(keeper.pos)
            && state.ball.vel.x.mul(geo.into) < Fp::ZERO;
        return if live_shot && coming { prev_cue } else { 0 };
    };
    if o_side == side {
        return 0;
    }
    let shooter = &state.players[o_side.index()][o_idx];
    let winding_up = strike_wind_up(state, shooter);
    let on_feet = matches!(keeper.action, PlayerActionState::Normal);
    let geo = GkGeo::new(state, side);
    let goal = geo.goal_center();
    let goal_side = keeper.pos.dist(goal) < shooter.pos.dist(goal);
    let range = gk_spread_range_mm(keeper.attributes.goalkeeping as i64);
    let in_range = keeper.pos.dist(shooter.pos) <= Fp::from_milli(range);
    if winding_up && on_feet && goal_side && in_range {
        if prev_cue != 0 {
            prev_cue
        } else {
            state.tick.max(1)
        }
    } else {
        0
    }
}

/// An opposing carrier within the shot-reaction distance ([`GK_SHOT_REACT_DIST_MM`]) of `side`'s
/// goal line is winding up a shot (his power-bar charge). The keeper reads the same "trigger
/// movement" as for the spread ([`gk_strike_cue_tick`]) and sets his feet: he stops, facing the
/// ball, wherever he is, and stays stopped until the strike (his reaction to it follows) or until
/// the wind-up ends without one. A keeper moving at the strike saves less: 2018 World Cup, shots
/// from inside 16.5 m, 72.9 % saved from a set position against 58.2 % otherwise.
pub fn gk_shot_wind_up(state: &MatchState, side: TeamSide) -> bool {
    let Some((o_side, o_idx)) = state.ball.owner else {
        return false;
    };
    if o_side == side {
        return false;
    }
    let shooter = &state.players[o_side.index()][o_idx];
    let geo = GkGeo::new(state, side);
    strike_wind_up(state, shooter) && geo.depth(state.ball.pos.xy()) < Fp::from_milli(GK_SHOT_REACT_DIST_MM)
}

/// `side`'s keeper is in a set spread: a strike cue was read and his reaction to it
/// ([`gk_reaction_ticks`], the same delay as for a struck ball) has passed, and he is on his feet.
pub fn gk_spread_set(state: &MatchState, side: TeamSide) -> bool {
    let b = &state.gk_brain[side.index()];
    let k = &state.players[side.index()][0];
    b.strike_cue_tick != 0
        && matches!(k.action, PlayerActionState::Normal)
        && state.tick >= b.strike_cue_tick + gk_reaction_ticks(k.attributes.goalkeeping as i64) as u32
}

/// `side`'s keeper is in the spread shape: set ([`gk_spread_set`]) or still down after it
/// (`GoalkeeperBrain::spread_down_until`). Down he is the same low, wide shape, so he blocks with
/// the same reach ([`GK_SPREAD_REACH_MM`]) and the renderer draws the same pose. Only in open play
/// and through a goal celebration (where he stays down, `Sim::step_celebration_drift`): a restart
/// ends it, and the set-piece arrangement moves him on his feet.
pub fn gk_in_spread(state: &MatchState, side: TeamSide) -> bool {
    let k = &state.players[side.index()][0];
    matches!(state.phase, MatchPhase::OpenPlay | MatchPhase::GoalScored { .. })
        && matches!(k.action, PlayerActionState::Normal)
        && (gk_spread_set(state, side) || state.gk_brain[side.index()].spread_down_until > state.tick)
}
/// Height band edges (mm) for [`select_dive_kind`].
pub const DIVE_MID_MIN_Z_MM: i64 = 600;
pub const DIVE_HIGH_MIN_Z_MM: i64 = 1_500;
/// Lateral offset edges (mm) for [`select_dive_kind`].
pub const DIVE_LOW_MAX_GAP_MM: i64 = 1_000;
pub const DIVE_FULL_MIN_GAP_MM: i64 = 2_000;
/// A ball arriving within this many ticks (after the reaction hold) gets the reflex parry.
pub const DIVE_REFLEX_MAX_ARRIVAL_TICKS: u32 = 20;
/// Lateral glove offset (mm) from the body centre at full stretch: the warp moves the body so the
/// glove (not the body) meets the intercept.
pub const DIVE_GLOVE_LATERAL_MM: i64 = 1_000;
/// Reflex parry launch compression (ticks) for a late reaction: up to its whole push-off
/// (`DIVE_LAUNCH_END_TICKS[4]`), so a ball arriving 1-13 ticks after the reaction hold still gets
/// a hands-only parry (keepers start moving 50-350 ms before contact; PES 2017 "instant reaction
/// to shot to the side they are not expecting"). Other kinds keep the ~15 % bound.
pub const DIVE_REFLEX_LATE_COMPRESS_MAX_TICKS: u8 = 12;
/// Glove capsule radius (mm) at zero goalkeeping, as in `resolve_ball_contacts` (+1 mm per point,
/// [`dive_glove_radius_mm`]): the hand and the ball's own radius (0.11 m) around the arm line, so a
/// keeper fully stretched touches a ball about 1.3-1.4 m from his centre of mass (glove point
/// [`DIVE_GLOVE_LATERAL_MM`] plus this radius), a keeper's fingertip reach. It was 440 + 2 mm per
/// point (0.6 m at 82), which let a fully stretched keeper touch a ball 1.65 m from his centre
/// (`docs/goalkeeper-reach.md`).
pub const DIVE_GLOVE_RADIUS_BASE_MM: i64 = 250;

/// Glove capsule radius (mm) for a keeper's `goalkeeping`.
#[inline]
pub const fn dive_glove_radius_mm(goalkeeping: i64) -> i64 {
    DIVE_GLOVE_RADIUS_BASE_MM + goalkeeping
}

/// Push-off ticks (0.4 s): the keeper's centre of mass reaches its peak lateral speed at take-off,
/// after the contralateral and ipsilateral pushes (Ibrahim et al. 2019: contact times 480 and
/// 400 ms, overlapping).
pub const DIVE_PUSH_OFF_TICKS: i64 = 24;

/// Peak lateral speed (mm/s) of the keeper's centre of mass at take-off for his `goalkeeping`:
/// 3.2 m/s at 50 rising to 4.0 m/s at 100 (Ibrahim et al. 2019, elite Ajax keepers: the
/// contralateral leg gives 2.7 m/s horizontal, the ipsilateral 1.2 m/s). FIFA 11: "Keepers with
/// better diving attributes will be able to reach farther for shots."
#[inline]
pub fn dive_peak_speed_mm_s(goalkeeping: i64) -> i64 {
    (3_200 + (goalkeeping - 50) * 16).clamp(2_600, 4_000)
}

/// Farthest the keeper's centre of mass can move sideways (mm) in `ticks` from the start of a
/// dive: speed rises linearly over the push-off ([`DIVE_PUSH_OFF_TICKS`]) to the peak, then holds
/// through the flight. So 0.25 s gives about 0.3 m, 0.5 s about 1.1 m and 0.75 s about 2.0 m at
/// goalkeeping 80: a keeper on the bisector cannot reach a fast shot placed near the post, as in
/// FIFA ("hit the far corners out of the keepers reach") and real football (Kerwin and Bray: 28 %
/// of the goal cannot be protected against a 21 m/s shot from 11 m). See
/// `docs/goalkeeper-reach.md`.
#[inline]
pub fn dive_max_travel_mm(goalkeeping: i64, ticks: i64) -> i64 {
    let v = dive_peak_speed_mm_s(goalkeeping);
    let t = ticks.max(0);
    if t <= DIVE_PUSH_OFF_TICKS {
        v * t * t / (2 * DIVE_PUSH_OFF_TICKS * 60)
    } else {
        v * (t - DIVE_PUSH_OFF_TICKS / 2) / 60
    }
}
/// Minimum warped lateral speed (mm/s): even a collapse onto the ball moves the body into the fall.
pub const DIVE_MIN_BURST_MM_S: i64 = 600;

/// Take-off vertical speed (mm/s) a high intercept asks for (the pre-round-5 mapping: 2.15 m/s
/// at 0.88 m rising 1.2 mm/s per mm to 4 m/s); 0 below 0.88 m (the kind's own flight).
pub fn dive_height_vz_mm_s(ball_z_mm: i64) -> u16 {
    if ball_z_mm > 880 {
        let z_excess = (ball_z_mm - 880).clamp(0, 1_600);
        (2_150 + (z_excess * 12) / 10).clamp(2_150, 4_000) as u16
    } else {
        0
    }
}

/// Legacy peak take-off burst (mm/s) for a keeper's `goalkeeping` (snapshots saved before
/// `burst_mm_s` existed); the scheduler bounds the warp with [`dive_max_travel_mm`].
pub fn dive_max_burst_mm_s(goalkeeping: i64) -> i64 {
    3_550 + goalkeeping * 8 + 600
}

/// Backward dive scheduling from the arrival tick (`arrival_ticks` = ticks until the ball reaches
/// the keeper's plane, counted from now, after the reaction hold): launch so that
/// `contact_tick(kind) - start_offset` equals the arrival within the contact tolerance, choosing
/// the slowest kind (at most the geometric class) that still fits; the reflex parry for a ball
/// arriving within [`DIVE_REFLEX_MAX_ARRIVAL_TICKS`]; [`DivePlan::NoDive`] when nothing fits or
/// the glove cannot reach the intercept in the time left.
pub fn schedule_dive(lateral_gap_mm: i64, ball_z_mm: i64, arrival_ticks: u32, goalkeeping: i64) -> DivePlan {
    use crate::state::{
        DIVE_CONTACT_TICKS, DIVE_CONTACT_TOLERANCE_TICKS, DIVE_KIND_FULL, DIVE_KIND_LOW,
        DIVE_KIND_MID, DIVE_KIND_REFLEX, DIVE_LAUNCH_COMPRESS_MAX_TICKS,
    };
    let ta = arrival_ticks as i64;
    let tol = i64::from(DIVE_CONTACT_TOLERANCE_TICKS);
    let geometric = select_dive_kind(lateral_gap_mm, ball_z_mm);
    let candidates: &[u8] = if arrival_ticks <= DIVE_REFLEX_MAX_ARRIVAL_TICKS {
        &[DIVE_KIND_REFLEX]
    } else {
        match geometric {
            DIVE_KIND_FULL => &[DIVE_KIND_FULL, DIVE_KIND_MID, DIVE_KIND_LOW],
            DIVE_KIND_MID => &[DIVE_KIND_MID, DIVE_KIND_LOW],
            _ => &[DIVE_KIND_LOW],
        }
    };
    let travel_mm = (lateral_gap_mm.abs() - DIVE_GLOVE_LATERAL_MM).max(0);
    for &kind in candidates {
        let contact = i64::from(DIVE_CONTACT_TICKS[kind as usize]);
        let compress = if kind == DIVE_KIND_REFLEX {
            // Late reaction: the reflex parry may start anywhere in its push-off (hands only).
            i64::from(DIVE_REFLEX_LATE_COMPRESS_MAX_TICKS)
        } else {
            i64::from(DIVE_LAUNCH_COMPRESS_MAX_TICKS[kind as usize])
        };
        if ta > contact + tol {
            // Too early for the slowest fitting kind: wait for its deadline.
            return DivePlan::Wait;
        }
        if ta < contact - compress - tol {
            continue;
        }
        let start_offset = (contact - ta).clamp(0, compress);
        // The body already moves on the launch tick: contact - offset + 1 ticks of travel.
        let to_contact = (contact - start_offset + 1).max(1);
        let need = (travel_mm * 60) / to_contact;
        // Out of reach if even the edge of the glove capsule (as in the contact check) cannot get
        // there in the time left: the body accelerates through the push-off
        // ([`dive_max_travel_mm`]), it does not leave at full speed.
        let max_travel = dive_max_travel_mm(goalkeeping, to_contact);
        let edge_travel = (travel_mm - dive_glove_radius_mm(goalkeeping)).max(0);
        if edge_travel > max_travel {
            return DivePlan::NoDive;
        }
        // The warp's average speed, at most what the push-off allows over this dive.
        let max_avg = ((max_travel * 60) / to_contact).max(DIVE_MIN_BURST_MM_S);
        return DivePlan::Commit {
            kind,
            start_offset: start_offset as u8,
            burst_mm_s: need.clamp(DIVE_MIN_BURST_MM_S, max_avg) as u16,
        };
    }
    // Between the slowest fast kind's window and the reflex band: the reflex window opens soon.
    let reflex_contact = i64::from(DIVE_CONTACT_TICKS[DIVE_KIND_REFLEX as usize]);
    if ta > reflex_contact + tol {
        DivePlan::Wait
    } else {
        DivePlan::NoDive
    }
}

/// Set depth (mm off the goal line, along the bisector) for a ball `d_mm` from the goal line
/// point the keeper guards, on a pitch whose goal area is `goal_area_depth_mm` deep.
pub fn gk_set_depth_mm(goal_area_depth_mm: i64, d_mm: i64) -> i64 {
    let near = (d_mm * GK_SET_DEPTH_PERMILLE / 1_000).clamp(GK_MIN_SET_DEPTH_MM, GK_SET_DEPTH_NEAR_MAX_MM);
    let far = ((d_mm - GK_SHOOTING_RANGE_MM) * GK_SET_DEPTH_PERMILLE / 1_000)
        .clamp(0, (goal_area_depth_mm - GK_SET_GOAL_AREA_MARGIN_MM - GK_SET_DEPTH_NEAR_MAX_MM).max(0));
    (near + far).min(d_mm - 1_000).max(GK_MIN_SET_DEPTH_MM)
}

/// Scenario 1 (Set / ready): on the angle bisector, [`gk_set_depth_mm`] off the line.
fn gk_set_target(geo: &GkGeo, ball_xy: Vec2) -> Vec2 {
    let anchor = geo.bisect_anchor(ball_xy);
    let to_ball = ball_xy - anchor;
    let dist_ab = to_ball.len().max(Fp::ONE);
    let dir_ab = to_ball.normalize_or_zero();
    let r_mm = gk_set_depth_mm(geo.ga_depth.to_milli(), dist_ab.to_milli());
    let raw = anchor + dir_ab.scale(Fp::from_milli(r_mm));
    let max_y = (geo.goal_hw - Fp::from_milli(220)).max(Fp::from_milli(850));
    let depth = geo.depth(raw).max(Fp::from_milli(GK_MIN_SET_DEPTH_MM));
    geo.point(depth, raw.y.clamp(-max_y, max_y))
}

// Read a dribbler moving across the goal without anticipating an unsighted
// shot or abandoning the near post on a sudden change of direction.
fn set_ball_reference(state: &MatchState, side: TeamSide, ball: Vec2) -> Vec2 {
    if state.directed_five {
        if let Some((team, idx)) = state.ball.owner {
            if team != side {
                let skill = i64::from(state.players[side.index()][0].attributes.goalkeeping);
                let drift = state.players[team.index()][idx].vel.y.mul(Fp::from_milli(50 + skill));
                let cap = Fp::from_milli(550);
                return Vec2::new(ball.x, ball.y + drift.clamp(-cap, cap));
            }
        }
    }
    ball
}

/// Scenario 7b (Support): own outfielder in possession -> the set depth for the ball, shaded central so the
/// keeper is a square back-pass outlet (same depth as Set: no in/out step on every turnover).
fn gk_support_target(geo: &GkGeo, ball_xy: Vec2) -> Vec2 {
    let set = gk_set_target(geo, ball_xy);
    geo.point(geo.depth(set), set.y.mul(Fp::from_milli(500)))
}

/// Scenario 3b (Cross hold): near-post / central ready stance for a high ball the keeper will not claim.
fn gk_cross_hold_target(state: &MatchState, side: TeamSide, geo: &GkGeo, landing: Vec2) -> Vec2 {
    let corner_live = state.restart_touch_state.is_some_and(|rt| {
        rt.kind == Some(RestartKind::CornerKick) && rt.taker_side == side.opponent()
    });
    let depth = Fp::from_milli(GK_CROSS_HOLD_DEPTH_MM);
    let max_y = geo.goal_hw - Fp::from_milli(600);
    let y = if corner_live {
        Fp::from_milli(if landing.y >= Fp::ZERO { 420 } else { -420 })
    } else {
        landing.y.mul(Fp::from_milli(350)).clamp(-max_y, max_y)
    };
    geo.point(depth, y)
}

/// Dead-ball stance (corner / free kick wall-side / penalty). Only reached when the simulation steps the
/// keeper outside open play; live deliveries are handled by the Cross / Shot scenarios.
pub fn goalkeeper_set_piece_stance(state: &MatchState, side: TeamSide) -> Option<Vec2> {
    let MatchPhase::SetPiece {
        kind, team, spot, ..
    } = state.phase
    else {
        return None;
    };
    if team == side {
        return None;
    }
    let geo = GkGeo::new(state, side);
    match kind {
        RestartKind::CornerKick => Some(geo.point(
            Fp::from_milli(GK_CORNER_STANCE_DEPTH_MM),
            Fp::from_milli(if spot.y >= Fp::ZERO { 420 } else { -420 }),
        )),
        RestartKind::PenaltyKick => Some(geo.point(Fp::from_milli(100), Fp::ZERO)),
        RestartKind::FreeKick if geo.depth(spot) <= geo.box_depth + Fp::from_milli(14_000) => {
            // The wall covers the near post: keeper shades toward the far post.
            let anchor = geo.bisect_anchor(spot);
            let far_shift = Fp::from_milli(if spot.y >= Fp::ZERO { -450 } else { 450 });
            let max_y = geo.goal_hw - Fp::from_milli(400);
            Some(geo.point(
                Fp::from_milli(GK_FREE_KICK_STANCE_DEPTH_MM),
                (anchor.y + far_shift).clamp(-max_y, max_y),
            ))
        }
        _ => None,
    }
}

/// Scenario 5 (1v1) check: opposing carrier through on goal with no goal-side covering defender.
/// `staying` loosens the thresholds (hysteresis) once the keeper is already in the 1v1.
fn gk_one_v_one_carrier(state: &MatchState, side: TeamSide, geo: &GkGeo, staying: bool) -> Option<Vec2> {
    let (o_side, o_idx) = state.ball.owner?;
    if o_side != side.opponent() {
        return None;
    }
    let carrier = &state.players[o_side.index()][o_idx];
    let c = state.ball.pos.xy();
    let c_depth = geo.depth(c);
    // The 1v1 reading zone is the penalty area, the area he may handle in (it was 3.5 m deeper:
    // he left for carriers who were not yet in it).
    let extra = if staying { Fp::from_milli(3_000) } else { Fp::ZERO };
    if c_depth > geo.box_depth + extra
        || c_depth < Fp::from_milli(600)
        || c.y.abs() > geo.box_hw + if staying { Fp::from_milli(2_000) } else { Fp::ZERO }
    {
        return None;
    }
    let goal = geo.goal_center();
    let to_goal = goal - c;
    let carrier_attacking = carrier.vel.dot(to_goal.normalize_or_zero()) > Fp::from_milli(1_500);
    if !(carrier_attacking || c_depth <= geo.box_depth) {
        return None;
    }
    let cover_w = Fp::from_milli(if staying { 1_400 } else { 2_200 });
    let tight_r = Fp::from_milli(if staying { 1_000 } else { 1_600 });
    let seg_len = to_goal.len().max(Fp::ONE);
    let seg_dir = to_goal.normalize_or_zero();
    for mate in state.players[side.index()].iter().skip(1) {
        if mate.sent_off || (state.five_outlets_and_cover && !available_for_shape(mate)) {
            continue;
        }
        let m_depth = geo.depth(mate.pos);
        let rel = mate.pos - c;
        let along = rel.dot(seg_dir);
        let perp = (rel - seg_dir.scale(along)).len();
        let goal_side = m_depth < c_depth - Fp::from_milli(200);
        if goal_side && along > Fp::ZERO && along < seg_len && perp <= cover_w {
            return None;
        }
        if mate.pos.dist(c) <= tight_r && m_depth < c_depth + Fp::from_milli(300) {
            return None;
        }
    }
    Some(c)
}

/// Scenario 5 (1v1) movement: advance on the bisector to [`GK_ONE_V_ONE_PERMILLE`] of the
/// carrier's distance, the edge of the goal area at most, and no closer to the ball than
/// [`GK_ONE_V_ONE_HOLD_GAP_MM`]; never shallower than the set depth. He only ever advances: once
/// the carrier's approach puts that point behind him he holds his depth and stays on the
/// bisector (he gives ground only to stay a metre short of the ball). Never dives; the ball at
/// the carrier's feet is won only through the loose-ball race (Collect).
fn gk_one_v_one_intent(p: &PlayerState, geo: &GkGeo, c: Vec2) -> (AiMoveIntent, Vec2) {
    let anchor = geo.bisect_anchor(c);
    let to_ball = c - anchor;
    let dir = to_ball.normalize_or_zero();
    let d_mm = to_ball.len().max(Fp::ONE).to_milli();
    let set_mm = gk_set_depth_mm(geo.ga_depth.to_milli(), d_mm);
    let want_mm = (d_mm * GK_ONE_V_ONE_PERMILLE / 1_000)
        .min(geo.ga_depth.to_milli())
        .min(d_mm - GK_ONE_V_ONE_HOLD_GAP_MM)
        .max(set_mm);
    let cur_mm = (p.pos - anchor).dot(dir).to_milli();
    let r_mm = want_mm.max(cur_mm.min(d_mm - 1_000));
    let target = anchor + dir.scale(Fp::from_milli(r_mm));
    let delta = target - p.pos;
    let d = delta.len();
    let d_carrier = p.pos.dist(c);
    let intent = gk_intent(
        if d > Fp::from_milli(150) {
            delta.normalize_or_zero()
        } else {
            Vec2::ZERO
        },
        d > Fp::from_milli(2_800) && d_carrier > Fp::from_milli(6_000),
        d < Fp::from_milli(2_200) || d_carrier < Fp::from_milli(4_500),
    );
    (intent, target)
}

/// Outcome of the scenario selection for one tick.
struct GkChoice {
    scenario: GkScenario,
    intent: AiMoveIntent,
    target: Vec2,
    /// `Some(n)` starts / refreshes a commitment window of `n` ticks.
    commit: Option<u16>,
}

/// Loose-ball scenarios (3 Cross, 4 Sweep, 6 Collect). `only` restricts the evaluation to one committed
/// scenario (continuation check with abort slack); `extra_margin` is the post-abort re-entry penalty.
fn gk_loose_ball_choice(
    state: &MatchState,
    side: TeamSide,
    geo: &GkGeo,
    profile: &GkProfile,
    prev: &GoalkeeperBrain,
    only: Option<GkScenario>,
    extra_margin: i64,
) -> Option<GkChoice> {
    if state.ball.owner.is_some() || !matches!(state.phase, MatchPhase::OpenPlay) {
        return None;
    }
    let p = &state.players[side.index()][0];
    let waypoints = sample_ball_3d_waypoints(state);
    let err = gk_judgement_noise(state, side, profile.judgement_err_ticks);
    let ball_xy = state.ball.pos.xy();
    let goal = geo.goal_center();
    let continuing = only.is_some();
    // Continuing a commitment only aborts once an attacker is clearly first (2-tick slack).
    let margin_for = |base: i64, sc: GkScenario| -> i64 {
        if continuing {
            -2
        } else if prev.scenario == sc {
            base - 2 + extra_margin
        } else {
            base + extra_margin
        }
    };
    // A committed claim whose ball has dropped may finish as a collect (and vice versa for a bounce).
    let allow = |sc: GkScenario| {
        only.is_none_or(|o| {
            o == sc
                || (o == GkScenario::CrossClaim && sc == GkScenario::Collect)
                || (o == GkScenario::Collect && sc == GkScenario::CrossClaim)
        })
    };

    let high = state.ball.pos.z > Fp::from_milli(1_200)
        || (state.ball.vel.z > Fp::from_milli(2_500) && state.ball.pos.z > Fp::from_milli(250));
    if high && only.is_none_or(|o| o != GkScenario::Sweep) {
        let cmd_r = Fp::from_milli(profile.command_radius_mm);
        let enters_box = waypoints
            .iter()
            .any(|w| geo.in_box(w.xy()) && w.z <= Fp::from_milli(2_900));
        if enters_box {
            if allow(GkScenario::CrossClaim) {
                if let Some(read) = read_loose_ball(
                    state,
                    side,
                    geo,
                    &waypoints,
                    err,
                    Fp::from_milli(2_500),
                    |pt| geo.in_box(pt) && pt.dist(goal) <= cmd_r,
                ) {
                    let outside_ga = !geo.in_goal_area(read.gk_pt);
                    let margin = margin_for(profile.claim_margin_ticks, GkScenario::CrossClaim)
                        + if outside_ga && !continuing { 6 } else { 0 };
                    // Inside the 6-yard box a contested ball (attacker level within 2 ticks) is attacked
                    // anyway: the contact code punches it clear when crowded.
                    let contested_six = !outside_ga && read.gk_t <= read.opp_t + 2;
                    if read.gk_t + margin <= read.opp_t || contested_six {
                        let intent = gk_intent((read.gk_pt - p.pos).normalize_or_zero(), true, false);
                        return Some(GkChoice {
                            scenario: GkScenario::CrossClaim,
                            intent,
                            target: read.gk_pt,
                            commit: (!continuing).then_some((read.gk_t + 8).clamp(12, 70) as u16),
                        });
                    }
                }
            }
            if only.is_none() {
                // Hold a near-post / central stance and get ready to react.
                let landing = waypoints
                    .iter()
                    .find(|w| geo.in_box(w.xy()) && w.z <= Fp::from_milli(2_900))
                    .map_or(ball_xy, |w| w.xy());
                let target = gk_cross_hold_target(state, side, geo, landing);
                return Some(GkChoice {
                    scenario: GkScenario::CrossHold,
                    intent: gk_move_to(p, target, Fp::from_milli(1_200), Fp::from_milli(1_000)),
                    target,
                    commit: None,
                });
            }
            return None;
        }
    }

    // Ground / dropping loose ball: collect inside the box, sweep behind the line.
    let sweep_r = Fp::from_milli(profile.sweep_radius_mm);
    let reach_r = sweep_r.max(geo.box_depth);
    let read = read_loose_ball(state, side, geo, &waypoints, err, Fp::from_milli(2_300), |pt| {
        geo.depth(pt) >= Fp::from_milli(-300)
            && pt.dist(goal) <= reach_r
            && pt.y.abs() <= geo.box_hw + Fp::from_milli(3_000)
    })?;
    // A defender clearly first (and ahead of the attacker) deals with it.
    let mate_handles = read.mate_t + 4 <= read.gk_t && read.mate_t + 2 <= read.opp_t;

    if geo.in_box(read.gk_pt) {
        if !allow(GkScenario::Collect) {
            return None;
        }
        let attacker_on_it = state.players[side.opponent().index()]
            .iter()
            .skip(1)
            .any(|op| {
                !op.sent_off
                    && (op.pos.dist(ball_xy) <= Fp::from_milli(1_500)
                        || op.pos.dist(read.gk_pt) <= Fp::from_milli(1_500))
            });
        let deep = !geo.in_goal_area(read.gk_pt);
        let margin = margin_for(profile.claim_margin_ticks, GkScenario::Collect)
            + if deep && !continuing { 3 } else { 0 };
        if (continuing || (!attacker_on_it && !mate_handles)) && read.gk_t + margin <= read.opp_t {
            return Some(GkChoice {
                scenario: GkScenario::Collect,
                intent: gk_intent((read.gk_pt - p.pos).normalize_or_zero(), true, false),
                target: read.gk_pt,
                commit: (!continuing).then_some((read.gk_t + 6).clamp(10, 60) as u16),
            });
        }
        return None;
    }

    if !allow(GkScenario::Sweep) || read.gk_pt.dist(goal) > sweep_r {
        return None;
    }
    // Behind the defensive line: deeper than every own outfielder, or no defender can beat the attacker.
    let mut line_depth = Fp::from_milli(200_000);
    for mate in state.players[side.index()].iter().skip(1) {
        if !mate.sent_off {
            line_depth = line_depth.min(geo.depth(mate.pos));
        }
    }
    let behind_line =
        geo.depth(read.gk_pt) < line_depth + Fp::from_milli(1_000) || read.mate_t >= read.opp_t;
    let margin = margin_for(profile.sweep_margin_ticks, GkScenario::Sweep);
    if (continuing || (behind_line && !mate_handles)) && read.gk_t + margin <= read.opp_t {
        return Some(GkChoice {
            scenario: GkScenario::Sweep,
            intent: gk_intent((read.gk_pt - p.pos).normalize_or_zero(), true, false),
            target: read.gk_pt,
            commit: (!continuing).then_some((read.gk_t + 6).clamp(12, 75) as u16),
        });
    }
    None
}

/// Human-held `BTN_GK_RUSH`: rush a loose ball / contain the carrier (EA FC *GK Rush to Contain*).
fn gk_human_rush(state: &MatchState, side: TeamSide, geo: &GkGeo) -> Option<AiMoveIntent> {
    if !matches!(state.phase, MatchPhase::OpenPlay) {
        return None;
    }
    let p = &state.players[side.index()][0];
    let ball_xy = state.ball.pos.xy();
    let dist_ball_to_goal_x = geo.depth(ball_xy).abs();
    if state.ball.owner.is_none() {
        if dist_ball_to_goal_x < geo.box_depth + Fp::from_milli(4_500) {
            return Some(gk_intent((ball_xy - p.pos).normalize_or_zero(), true, false));
        }
        return None;
    }
    let opp_owns_ball = state.ball.owner.map(|(s, _)| s) == Some(side.opponent());
    if !opp_owns_ball || dist_ball_to_goal_x >= geo.box_depth + Fp::from_milli(5_500) {
        return None;
    }
    let anchor = geo.bisect_anchor(ball_xy);
    let to_ball = ball_xy - anchor;
    let dist_ab = to_ball.len().max(Fp::ONE);
    let rush_r = (dist_ab - Fp::from_milli(1_450)).max(Fp::from_milli(1_100));
    let contain_pt = anchor + to_ball.normalize_or_zero().scale(rush_r);
    let delta = contain_pt - p.pos;
    Some(gk_intent(
        if delta.len() > Fp::from_milli(180) {
            delta.normalize_or_zero()
        } else {
            Vec2::ZERO
        },
        delta.len() > Fp::from_milli(1_150),
        delta.len() <= Fp::from_milli(1_800),
    ))
}

/// Deterministic goalkeeper scenario state machine. Returns this tick's movement / dive intent and the
/// updated brain (the caller stores it in `MatchState::gk_brain`). Scenario table: `docs/goalkeeper-ai.md`.
pub fn decide_goalkeeper(
    state: &MatchState,
    side: TeamSide,
    human_gk_rush: bool,
) -> (AiMoveIntent, GoalkeeperBrain) {
    let prev = state.gk_brain[side.index()];
    let choice = select_goalkeeper_scenario(state, side, human_gk_rush, &prev);
    let mut brain = prev;
    if choice.scenario != prev.scenario {
        brain.switches = brain.switches.saturating_add(1);
        brain.entered_tick = state.tick;
        brain.commit_ticks = 0;
    }
    let aborted = prev.scenario.is_committed()
        && prev.commit_ticks > 0
        && choice.scenario != prev.scenario
        && !choice.scenario.is_outward()
        && !matches!(choice.scenario, GkScenario::Shot | GkScenario::Possession);
    brain.scenario = choice.scenario;
    brain.target = choice.target;
    brain.last_decision_tick = state.tick;
    brain.commit_ticks = match choice.commit {
        Some(n) => n,
        None if choice.scenario == prev.scenario => prev.commit_ticks.saturating_sub(1),
        None => 0,
    };
    brain.reentry_block_ticks = if aborted {
        24
    } else {
        prev.reentry_block_ticks.saturating_sub(1)
    };
    // Spread (see `gk_strike_cue_tick`). Set, the keeper holds the shape until the shot is over:
    // he has committed, so he neither moves nor dives ("if the attacker takes an additional touch
    // away to either side, the goalkeeper is very limited in what they can do", FIFA Training
    // Centre). When it is over (blocked, past him, or no shot came), he is down for the shortest
    // get-up of a save (0.6 s) before he moves again.
    let reaction = gk_reaction_ticks(state.players[side.index()][0].attributes.goalkeeping as i64) as u32;
    let was_set = prev.strike_cue_tick != 0 && state.tick >= prev.strike_cue_tick + reaction;
    brain.strike_cue_tick = gk_strike_cue_tick(state, side, prev.strike_cue_tick);
    if was_set && brain.strike_cue_tick == 0 {
        brain.spread_down_until = state.tick + crate::state::GETUP_TOTAL_TICKS[crate::state::DIVE_KIND_REFLEX as usize] as u32;
    } else if state.tick >= prev.spread_down_until {
        brain.spread_down_until = 0;
    }
    let set_now = brain.strike_cue_tick != 0 && state.tick >= brain.strike_cue_tick + reaction;
    if brain.spread_down_until > state.tick || set_now {
        return (gk_intent(Vec2::ZERO, false, true), brain);
    }
    // Feet set for the strike in every positional state (the advance and the return included).
    if matches!(
        brain.scenario,
        GkScenario::Set | GkScenario::Support | GkScenario::Recover | GkScenario::OneVOne
    ) && gk_shot_wind_up(state, side)
    {
        return (gk_intent(Vec2::ZERO, false, true), brain);
    }
    (choice.intent, brain)
}

fn select_goalkeeper_scenario(
    state: &MatchState,
    side: TeamSide,
    human_gk_rush: bool,
    prev: &GoalkeeperBrain,
) -> GkChoice {
    let p = &state.players[side.index()][0];
    let geo = GkGeo::new(state, side);
    let profile = goalkeeper_profile(state, side);
    let ball_xy = state.ball.pos.xy();

    // 7. Possession: holding / controlling the ball -> step toward an open outlet angle.
    if state.ball.owner == Some((side, 0)) {
        let (_, _, safe_aim) = choose_safe_gk_distribution(state, side);
        let target = geo.point(
            Fp::from_milli(GK_POSSESSION_DEPTH_MM),
            safe_aim.y.mul(Fp::from_milli(1_600)).clamp(-geo.goal_hw, geo.goal_hw),
        );
        let delta = target - p.pos;
        let intent = if delta.len() > Fp::from_milli(320) {
            gk_intent(delta.normalize_or_zero(), false, false)
        } else {
            gk_intent(Vec2::ZERO, false, false)
        };
        return GkChoice {
            scenario: GkScenario::Possession,
            intent,
            target,
            commit: None,
        };
    }

    // 9. Dead-ball stance (outside open play).
    if !matches!(state.phase, MatchPhase::OpenPlay) {
        let target = goalkeeper_set_piece_stance(state, side).unwrap_or_else(|| gk_set_target(&geo, ball_xy));
        let d = target - p.pos;
        return GkChoice {
            scenario: GkScenario::SetPiece,
            intent: gk_intent(
                if d.len() > Fp::from_milli(150) {
                    d.normalize_or_zero()
                } else {
                    Vec2::ZERO
                },
                false,
                true,
            ),
            target,
            commit: None,
        };
    }

    // Human-held GK rush (held = rush out; release = recover through the normal scenarios).
    if human_gk_rush {
        if let Some(intent) = gk_human_rush(state, side, &geo) {
            return GkChoice {
                scenario: GkScenario::HumanRush,
                intent,
                target: ball_xy,
                commit: None,
            };
        }
    }

    // 2. Shot: highest priority over every positional scenario (including a committed 1v1).
    if let Some(intent) = gk_shot_save(state, side, &geo, &profile) {
        return GkChoice {
            scenario: GkScenario::Shot,
            intent,
            target: p.pos,
            commit: None,
        };
    }

    // Commitment: a committed scenario holds until its window ends or it is invalidated.
    let mut just_aborted = false;
    if prev.scenario.is_committed() && prev.commit_ticks > 0 {
        let kept = match prev.scenario {
            GkScenario::OneVOne => gk_one_v_one_carrier(state, side, &geo, true).map(|c| {
                let (intent, target) = gk_one_v_one_intent(p, &geo, c);
                GkChoice {
                    scenario: GkScenario::OneVOne,
                    intent,
                    target,
                    commit: None,
                }
            }),
            sc => gk_loose_ball_choice(state, side, &geo, &profile, prev, Some(sc), 0),
        };
        if let Some(mut choice) = kept {
            if choice.scenario != prev.scenario {
                // Hand-over between committed loose-ball scenarios keeps the remaining window.
                choice.commit = Some(prev.commit_ticks.saturating_sub(1).max(1));
            }
            return choice;
        }
        just_aborted = true;
    }

    let blocked = just_aborted || prev.reentry_block_ticks > 0;
    let extra_margin = if prev.reentry_block_ticks > 0 { 4 } else { 0 };

    // 3 / 4 / 6. Loose ball: cross claim or hold, collect in the box, sweep behind the line.
    if state.ball.owner.is_none() && !just_aborted {
        if let Some(choice) =
            gk_loose_ball_choice(state, side, &geo, &profile, prev, None, extra_margin)
        {
            return choice;
        }
    }

    // Live penalty (before the strike registers as a shot): stay on the line.
    let pen_live = state.restart_touch_state.is_some_and(|rt| {
        rt.kind == Some(RestartKind::PenaltyKick) && rt.taker_side == side.opponent()
    });
    if pen_live {
        let target = geo.point(Fp::from_milli(150), Fp::ZERO);
        return GkChoice {
            scenario: GkScenario::SetPiece,
            intent: gk_move_to(p, target, Fp::from_milli(1_500), Fp::from_milli(1_500)),
            target,
            commit: None,
        };
    }

    // 5. 1v1: attacker through on goal with no covering defender.
    if !blocked {
        if let Some(c) =
            gk_one_v_one_carrier(state, side, &geo, prev.scenario == GkScenario::OneVOne)
        {
            let (intent, target) = gk_one_v_one_intent(p, &geo, c);
            return GkChoice {
                scenario: GkScenario::OneVOne,
                intent,
                target,
                commit: (prev.scenario != GkScenario::OneVOne).then_some(24),
            };
        }
    }

    // 1 / 7b / 8. Set (or Support), with Recover when caught out of position.
    // Support persists through the team's own passes / loose balls it is first to (no Set<->Support churn).
    let own_outfield_ball = match state.ball.owner {
        Some((s, i)) => s == side && i != 0,
        None => {
            prev.scenario == GkScenario::Support
                && (state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == side)
                    || (state.ball.last_touch_team == Some(side)
                        && state.fastest_outfield_intercept_ticks(side)
                            <= state.fastest_outfield_intercept_ticks(side.opponent())))
        }
    };
    let (base_scenario, fresh_target) = if own_outfield_ball {
        (GkScenario::Support, gk_support_target(&geo, ball_xy))
    } else {
        (GkScenario::Set, gk_set_target(&geo, set_ball_reference(state, side, ball_xy)))
    };
    // Target deadband: keep the previous set point while the new one is within 0.7m in depth / 0.4m across.
    let positional = |sc: GkScenario| matches!(sc, GkScenario::Set | GkScenario::Support);
    // A 40 cm error exposes a large fraction of a small goal. Keep
    // the threshold above the 16 cm stopping distance to avoid shuffling.
    let tight = state.directed_five && !own_outfield_ball && geo.depth(ball_xy) < geo.box_depth + Fp::from_int(5);
    let target = if positional(prev.scenario)
        && (geo.depth(prev.target) - geo.depth(fresh_target)).abs() <= Fp::from_milli(700)
        && (prev.target.y - fresh_target.y).abs() <= Fp::from_milli(if tight { 200 } else { 400 })
    {
        prev.target
    } else {
        fresh_target
    };
    let dist = p.pos.dist(target);
    let recovering = dist > Fp::from_milli(2_500)
        || (prev.scenario == GkScenario::Recover && dist > Fp::from_milli(1_000));
    if recovering {
        return GkChoice {
            scenario: GkScenario::Recover,
            intent: gk_intent((target - p.pos).normalize_or_zero(), true, false),
            target,
            commit: None,
        };
    }
    // Feet set: never sprint outward in Set; jockey near the target. While an opponent has the
    // ball within shooting range he adjusts in the jockey gait only and never sprints.
    let shooting_range = Fp::from_milli(GK_SHOOTING_RANGE_MM);
    let threat = state.ball.owner.is_some_and(|(s, _)| s == side.opponent())
        && ball_xy.dist(geo.goal_center()) <= shooting_range;
    let outward = geo.depth(target) > geo.depth(p.pos) + Fp::from_milli(300);
    let delta = target - p.pos;
    let intent = if dist < Fp::from_milli(160) {
        gk_intent(Vec2::ZERO, false, true)
    } else {
        gk_intent(
            delta.normalize_or_zero(),
            dist > Fp::from_milli(1_550) && !outward && !threat,
            dist < Fp::from_milli(1_250) || threat,
        )
    };
    GkChoice {
        scenario: base_scenario,
        intent,
        target,
        commit: None,
    }
}

/// Two-phase agile time-to-ball estimator (Bastiaan Konings' momentum phase -> max sprint circle).
pub fn estimate_ticks_to_point(p: &crate::state::PlayerState, target: Vec2) -> u32 {
    // Phase 1: ~9 ticks (150ms) carrying current momentum vector while turning hips
    let momentum_end = p.pos + p.vel.scale(Fp::from_milli(140));
    let rem_dist = momentum_end.dist(target);
    if rem_dist <= Fp::from_milli(620) {
        return 4;
    }
    let pace_mm_s = 5_450 + (p.attributes.pace as i64) * 26;
    let stam_scale = 760 + (p.stamina_permille as i64) * 240 / 1_000;
    let sprint_mult = 1_000 + crate::avoidance::MAX_SPRINT_BONUS_PM;
    let max_speed_mm_s = (((pace_mm_s * stam_scale) / 1_000) * sprint_mult) / 1_000;
    let eff_dist_mm = (rem_dist.to_milli() - 520).max(0);
    let sprint_ticks = ((eff_dist_mm * 60) / max_speed_mm_s.max(3_500)) as u32;
    7 + sprint_ticks
}

/// Samples the free ball's 3D trajectory at `t = 4, 8, ..., 84` ticks (`21` waypoints) in a SINGLE
/// linear pass of `step_free_ball_kinematics` (early-stopping once settled on grass), avoiding
/// `O(T^2)` re-integration from `t = 0` across multi-player intercept evaluations.
pub fn sample_ball_3d_waypoints(state: &MatchState) -> [Vec3; 21] {
    if let Some((owner_side, owner_idx)) = state.ball.owner {
        let mut out = [state.ball.pos; 21];
        let p = &state.players[owner_side.index()][owner_idx];
        let half_len = state.format.half_length();
        let half_wid = state.format.half_width();
        // Carried-ball prediction stops at tick 18, the fifth sample.
        for (i, slot) in out[..5].iter_mut().enumerate() {
            let t = ((i as u32 + 1) * 4).min(18);
            let dt_total = Fp::from_ratio(t as i64, 60);
            let xy = (state.ball.pos.xy() + p.vel.scale(dt_total)).clamp_box(half_len, half_wid);
            *slot = Vec3::new(xy.x, xy.y, state.ball.pos.z);
        }
        let final_point = out[4];
        out[5..].fill(final_point);
        return out;
    }

    // Both teams and the keeper often request the same 84 steps many
    // times within a tick. Use all inputs, not a tick ID: a kick, rollback
    // or another match on this thread may change them at the same tick.
    let flight = Flight {
        pos: state.ball.pos,
        vel: state.ball.vel,
        spin_side: state.ball.spin_side,
        spin_top: state.ball.spin_top,
        half_len: state.format.half_length(),
        half_wid: state.format.half_width(),
    };
    flight.waypoints()
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Flight {
    pos: Vec3,
    vel: Vec3,
    spin_side: Fp,
    spin_top: Fp,
    half_len: Fp,
    half_wid: Fp,
}

impl Flight {
    fn waypoints(self) -> [Vec3; 21] {
        thread_local! {
            static LAST: std::cell::Cell<Option<(Flight, [Vec3; 21])>> = const { std::cell::Cell::new(None) };
        }
        LAST.with(|last| {
            if let Some((flight, points)) = last.get() {
                if flight == self {
                    return points;
                }
            }
            let points = integrate_flight(self);
            last.set(Some((self, points)));
            points
        })
    }
}

fn integrate_flight(flight: Flight) -> [Vec3; 21] {
    let Flight { mut pos, mut vel, mut spin_side, mut spin_top, half_len, half_wid } = flight;
    let mut out = [pos; 21];
    let mut settled = pos.z <= Fp::from_milli(10) && vel.xy().len_sq() < Fp::from_milli(25) && vel.z.abs() <= Fp::from_milli(50);

    for slot in &mut out {
        if !settled {
            for _ in 0..4 {
                step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
                let clamped_xy = pos.xy().clamp_box(half_len, half_wid);
                pos.x = clamped_xy.x;
                pos.y = clamped_xy.y;
                if pos.z <= Fp::from_milli(10) && vel.xy().len_sq() < Fp::from_milli(25) && vel.z.abs() <= Fp::from_milli(50) {
                    settled = true;
                    break;
                }
            }
        }
        *slot = pos;
    }
    out
}

#[inline]
pub fn best_intercept_from_waypoints(
    p: &PlayerState,
    waypoints: &[Vec3; 21],
    is_gk: bool,
) -> (Vec2, u32) {
    let mut fallback = (waypoints[0].xy(), 96_u32);
    for (i, pt3) in waypoints.iter().enumerate() {
        let t = (i as u32 + 1) * 4;
        let pt = pt3.xy();
        let need = estimate_ticks_to_point(p, pt);
        fallback = (pt, need);
        if need <= t && (is_gk || pt3.z <= Fp::from_milli(2_250)) {
            return (pt, t);
        }
    }
    fallback
}

/// Computes the earliest reachable future ball intercept `(point, ticks)` for `players[side][idx]`.
pub fn best_ball_intercept_for_player(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
) -> (Vec2, u32) {
    let p = &state.players[side.index()][idx];
    if state.ball.owner.is_some() {
        let pt = predict_ball_xy_at_ticks(state, 8);
        let t = estimate_ticks_to_point(p, pt);
        return (pt, t);
    }
    let waypoints = sample_ball_3d_waypoints(state);
    best_intercept_from_waypoints(p, &waypoints, idx == 0)
}

/// Ticks for `p` to meet a ball an opponent is carrying, on the carrier's present heading: the
/// earliest look-ahead at which he reaches the ball's predicted place in time. A pursuit, so the
/// defender in the carrier's path is quick and the one he has just beaten, chasing from behind, is
/// slow: the cover steps out when the first defender is beaten (FIFA Training Centre futsal
/// manual, diamond defence: "If player 2 is beaten in the 1v1, player 4 will be ready to defend").
/// With a standing carrier this is the plain time to the ball.
pub fn carried_ball_intercept_ticks(state: &MatchState, p: &crate::state::PlayerState) -> u32 {
    const STEP: u32 = 6;
    const HORIZON: u32 = 90;
    let mut t = STEP;
    loop {
        let need = estimate_ticks_to_point(p, predict_ball_xy_at_ticks(state, t));
        if need <= t || t >= HORIZON {
            return need.max(t.min(need + STEP));
        }
        t += STEP;
    }
}

/// A declined chance is shot after all when no pass recycles it and an opponent is this close.
const DECLINED_SHOT_PRESS_MM: i64 = 2_500;
/// Use it or lose it: a pressed carrier with no pass shoots a below-gate chance at least this good
/// (about 0.06 xG) from within this distance of goal.
const PRESSED_SHOT_MIN_Q: i64 = 60;
const PRESSED_SHOT_MAX_MM: i64 = 15_000;

/// Long shots (below the chance gate) from the edge of the box: range, the free space and facing
/// they need, and the chance per half-second window,
/// `(Shooting - LONG_SHOT_BASE_SHOOTING) x LONG_SHOT_PM_PER_POINT` permille up to `LONG_SHOT_MAX_PM`
/// (Shooting 75: 40, 85: 60).
const LONG_SHOT_MIN_MM: i64 = 16_000;
const LONG_SHOT_MAX_MM: i64 = 22_000;
const LONG_SHOT_FREE_MM: i64 = 2_500;
const LONG_SHOT_FACING_MILLI: i64 = 700;
const LONG_SHOT_BASE_SHOOTING: i64 = 55;
const LONG_SHOT_PM_PER_POINT: i64 = 2;
const LONG_SHOT_MAX_PM: i64 = 100;

/// Ball speed the interception race assumes for a ground pass (17.8 m/s along the lane). The kick
/// plays an ordinary pass slower than this (8-14 m/s averaged over its length; real build-up passes
/// ~10 m/s), but the level margins (`pass_safety_ticks`) were calibrated by measurement with this
/// speed. Racing the kick's real ball with the same margins halved 5v5 World Class passing (381 ->
/// 184 a match), lowered completion (85% -> 79%) and nearly doubled the shots, so the real speed
/// needs the margins recalibrated with it (`docs/passing-and-shooting.md`).
const PASS_AVG_MM_S: i64 = 15_400;
/// Horizontal speed of a lofted pass for its flight time (mm/s, estimate from the lob's launch).
const LOB_FLIGHT_MM_S: i64 = 13_000;
/// A lofted switch's landing point must be this many ticks beyond every opponent's reach.
const LOB_FREE_TICKS: u32 = 12;

/// Ticks early a receiver aims to reach the point where he takes an uncontested pass, so he can
/// slow down and take it nearly standing (0.2 s).
const RECEIVE_SETTLE_TICKS: u32 = 12;
/// An opponent who can reach the ball's path within this many ticks of the ball contests the pass.
const RECEIVE_CONTEST_TICKS: u32 = 8;
/// Inside this distance of his receive point an uncontested receiver slows in proportion.
const RECEIVE_SLOW_MM: i64 = 2_500;
/// Beyond this distance he may sprint to get there.
const RECEIVE_SPRINT_MM: i64 = 6_000;
/// A receiver this close to the ball's line is on it and waits for the ball there.
const RECEIVE_ON_LINE_MM: i64 = 500;
/// A receiver running at least this fast (a jog) ...
const STRIDE_MIN_SPEED_MM_S: i64 = 3_000;
/// ... within 60 degrees of the ball's line of travel takes the pass in his stride.
const STRIDE_ALIGN_MILLI: i64 = 500;
/// Lowest stick (permille) of a receiver timing his run onto the ball: he slows to meet a ball
/// that is still behind him, but keeps moving.
const STRIDE_MIN_THROTTLE_PM: i64 = 350;
/// A ball played into space: the earliest point of its path the receiver reaches is more than this
/// far ahead of him (mm), the way the ball travels (`Receive::RunOn`).
const RUN_ON_MIN_MM: i64 = 1_500;

/// How the intended receiver takes a pass ([`receive_point`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receive {
    /// Uncontested, standing or checking back: step onto the ball's line and settle there.
    Settle,
    /// Uncontested and already running with the ball's line: meet it in his stride, at the
    /// receive point when the ball gets there, `ticks` from now.
    Stride { ticks: u32 },
    /// Uncontested, running with the ball's line, the ball ahead of him (a through ball into
    /// space): run on to it and take it moving at the earliest point he reaches, `ticks` from now.
    RunOn { ticks: u32 },
    /// An opponent can reach the ball: attack it at the earliest reachable point.
    Contested,
}

/// Where the intended receiver of our pass in flight takes it, and whether it is contested.
/// A receiver meets the ball and then settles to take it (FIFA 10's "Improved Trapping
/// Intelligence: players now have a better awareness of where the easiest ... ball reception"; a
/// first touch is cushioned by the receiver, not by a sprint into the ball): uncontested, he goes
/// to the earliest point of the ball's path he reaches `RECEIVE_SETTLE_TICKS` early. If an
/// opponent can reach the ball's path, up to that point, about as soon as the ball does, the pass
/// is contested and he attacks the ball at its earliest reachable point instead. Before this rule
/// every receiver sprinted onto the ball (6-9 m/s at the touch), so the ball met him at 15-26 m/s
/// and often popped off him (`docs/passing-and-shooting.md`). The same rule for every receiver,
/// CPU, auto-pilot or AI teammate.
///
/// A receiver already running with the ball's line (a through ball into his run, a pass into
/// space ahead of him) takes it in his stride instead: FIFA 11 receivers "take the ball into their
/// stride" by skill and the angle and speed of the pass, and EA's tip is "Never Sprint 'Into' The
/// Ball ... Sprinting onto the ball is fine" (`research_notes/.../passing_receiving_first_touch.md`).
/// He runs on to the first point of the ball's path ahead of him where the ball catches him at his
/// current pace, timing his run to get there as it does ([`receive_move`]); the ball then meets him
/// at the difference of their speeds. A ball whose earliest reachable point is well ahead of him
/// (played into space) he runs on to and takes moving, at that point (`Receive::RunOn`; beyond the
/// forecast, the end of it), standing start or not.
pub fn receive_point(state: &MatchState, side: TeamSide, idx: usize) -> (Vec2, Receive) {
    let p = &state.players[side.index()][idx];
    let waypoints = sample_ball_3d_waypoints(state);
    let low = Fp::from_milli(2_250);
    let ball_dir = state.ball.vel.xy().normalize_or_zero();
    let run_dir = p.vel.normalize_or_zero();
    let striding = p.vel.len() >= Fp::from_milli(STRIDE_MIN_SPEED_MM_S)
        && run_dir.dot(ball_dir) >= Fp::from_milli(STRIDE_ALIGN_MILLI);
    if striding {
        // The meeting point: the first point of the ball's path, ahead of him, that the ball
        // reaches no later than he would running on at his current pace.
        let speed = p.vel.len();
        let sprinting = state.stride_passes && speed > Fp::from_milli(5_450 + i64::from(p.attributes.pace) * 26);
        let meet = waypoints.iter().enumerate().find_map(|(i, pt3)| {
            let pt = pt3.xy();
            let t = (i as u32 + 1) * 4;
            // At sprint speed a four-tick sample can skip the narrow
            // interval between the ball reaching the runner and passing him.
            // Use the same foot reach as estimate_ticks_to_point.
            if sprinting && pt3.z <= low {
                let stride = p.pos + p.vel.scale(Fp::from_ratio(i64::from(t), 60));
                if pt.dist(stride) <= Fp::from_milli(520) {
                    return Some((i, pt));
                }
            }
            let ahead = (pt - p.pos).dot(run_dir);
            (pt3.z <= low && ahead >= speed.mul(Fp::from_ratio(i64::from(t), 60)) && estimate_ticks_to_point(p, pt) <= t)
                .then_some((i, pt))
        });
        if let Some((j, pt)) = meet {
            if !path_contested(state, side, &waypoints, j) {
                return (pt, Receive::Stride { ticks: (j as u32 + 1) * 4 });
            }
            return (best_intercept_from_waypoints(p, &waypoints, idx == 0).0, Receive::Contested);
        }
    }
    // A ball played into space for him (a through ball, a pass into his path): the earliest point of
    // its path he reaches is ahead of him the way the ball travels. He runs on to it
    // ("Sprinting onto the ball is fine") and takes it moving at that point, or, if it outruns the
    // forecast, keeps running on to the end of it. A runner already running with the ball does the
    // same.
    let earliest = waypoints
        .iter()
        .enumerate()
        .find(|(i, pt3)| pt3.z <= low && estimate_ticks_to_point(p, pt3.xy()) <= (*i as u32 + 1) * 4);
    let into_space = earliest.is_some_and(|(_, pt3)| {
        let to = pt3.xy() - p.pos;
        to.len() > Fp::from_milli(RUN_ON_MIN_MM) && to.dot(ball_dir) >= to.len().mul(Fp::from_milli(STRIDE_ALIGN_MILLI))
    });
    if striding || into_space {
        let run_on = earliest.or_else(|| waypoints.iter().enumerate().rev().find(|(_, pt3)| pt3.z <= low));
        if let Some((j, pt3)) = run_on {
            if !path_contested(state, side, &waypoints, j) {
                return (pt3.xy(), Receive::RunOn { ticks: (j as u32 + 1) * 4 });
            }
            return (best_intercept_from_waypoints(p, &waypoints, idx == 0).0, Receive::Contested);
        }
    }
    // The receive point: of the points of the ball's line he reaches `RECEIVE_SETTLE_TICKS` early,
    // the one closest to him, so he steps onto the line and waits there. The line is the ball's
    // path between its 4-tick samples, not the samples themselves: the samples shift up to 0.3 m
    // every tick, and a receiver chasing the nearest one drifted down the line away from the ball
    // and then ran back head-on into it. A receiver already on the line (within
    // `RECEIVE_ON_LINE_MM`) stays there: the ball is coming to him.
    let mut best: Option<(usize, Vec2, Fp)> = None;
    let mut prev = (state.ball.pos, 0_u32);
    for (i, pt3) in waypoints.iter().enumerate() {
        let t = (i as u32 + 1) * 4;
        let (a3, ta) = prev;
        prev = (*pt3, t);
        if pt3.z > low || a3.z > low {
            continue;
        }
        let (a, b) = (a3.xy(), pt3.xy());
        let q = closest_on_segment(a, b, p.pos);
        let seg = a.dist(b);
        let tq = if seg > Fp::from_milli(5) {
            ta + ((i64::from(t - ta) * a.dist(q).to_milli()) / seg.to_milli().max(1)).clamp(0, i64::from(t - ta)) as u32
        } else {
            t
        };
        let d = p.pos.dist(q);
        if (d <= Fp::from_milli(RECEIVE_ON_LINE_MM) || estimate_ticks_to_point(p, q) + RECEIVE_SETTLE_TICKS <= tq)
            && best.is_none_or(|(_, _, bd)| d < bd)
        {
            best = Some((i, q, d));
        }
    }
    let Some((j, settle_pt, _)) = best else {
        return (best_intercept_from_waypoints(p, &waypoints, idx == 0).0, Receive::Contested);
    };
    if path_contested(state, side, &waypoints, j) {
        return (best_intercept_from_waypoints(p, &waypoints, idx == 0).0, Receive::Contested);
    }
    (settle_pt, Receive::Settle)
}

/// Contested: an opponent reaches the ball's path before the ball does, up to waypoint `j`, or
/// reaches waypoint `j` within `RECEIVE_CONTEST_TICKS` of the ball.
fn path_contested(state: &MatchState, side: TeamSide, waypoints: &[Vec3; 21], j: usize) -> bool {
    let low = Fp::from_milli(2_250);
    waypoints.iter().enumerate().take(j + 1).any(|(i, pt3)| {
        if pt3.z > low {
            return false;
        }
        let t = (i as u32 + 1) * 4;
        let margin = if i == j { RECEIVE_CONTEST_TICKS } else { 0 };
        let pt = pt3.xy();
        state.players[side.opponent().index()]
            .iter()
            .any(|o| !o.sent_off && estimate_ticks_to_point(o, pt) <= t + margin)
    })
}

/// Stick and sprint for an uncontested receiver going to `pt`: proportional speed inside
/// `RECEIVE_SLOW_MM`, standing within 0.25 m, sprint only beyond `RECEIVE_SPRINT_MM`. A receiver
/// taking the ball in stride runs at the pace that gets him to the receive point as the ball
/// arrives, never faster than he is running now (a sprinter keeps sprinting), never below
/// `STRIDE_MIN_THROTTLE_PM` of his running pace (`estimate_ticks_to_point`'s 5.45 m/s + 26 mm/s
/// per Pace point). A receiver running on to a ball ahead of him (`Receive::RunOn`) never slows
/// below his current pace and sprints when the earliest point needs it.
pub fn receive_move(p: &PlayerState, pt: Vec2, how: Receive) -> (Vec2, bool) {
    let delta = pt - p.pos;
    let d = delta.len();
    if let Receive::Stride { ticks } = how {
        // Never faster than he is running now: speeding up only moves the point where the ball
        // catches him further away.
        let run_pace_mm_s = 5_450 + i64::from(p.attributes.pace) * 26;
        let cur_mm_s = p.vel.len().to_milli();
        let need_mm_s = (d.to_milli() * 60 / i64::from(ticks.max(1))).min(cur_mm_s);
        let throttle_pm = (need_mm_s * 1_000 / run_pace_mm_s).clamp(STRIDE_MIN_THROTTLE_PM, 1_000);
        return (delta.normalize_or_zero().scale(Fp::from_milli(throttle_pm)), need_mm_s > run_pace_mm_s);
    }
    if let Receive::RunOn { ticks } = how {
        // Chasing a ball that runs away from him: at least his current pace, faster (sprinting if
        // he must) when the earliest point needs it.
        let run_pace_mm_s = 5_450 + i64::from(p.attributes.pace) * 26;
        let need_mm_s = (d.to_milli() * 60 / i64::from(ticks.max(1))).max(p.vel.len().to_milli());
        let throttle_pm = (need_mm_s * 1_000 / run_pace_mm_s).clamp(STRIDE_MIN_THROTTLE_PM, 1_000);
        return (delta.normalize_or_zero().scale(Fp::from_milli(throttle_pm)), need_mm_s > run_pace_mm_s);
    }
    if d <= Fp::from_milli(250) {
        return (Vec2::ZERO, false);
    }
    let throttle = d.div(Fp::from_milli(RECEIVE_SLOW_MM)).clamp(Fp::from_milli(200), Fp::ONE);
    (delta.normalize_or_zero().scale(throttle), d > Fp::from_milli(RECEIVE_SPRINT_MM))
}

#[inline]
fn role_band(role: PlayerRole) -> i64 {
    match role {
        PlayerRole::Goalkeeper => 0,
        PlayerRole::Defender => 1,
        PlayerRole::Midfielder => 2,
        PlayerRole::Forward => 3,
    }
}

/// Incumbent dwell of a support decision (pocket / candidate, support triangle): 18 ticks (0.3 s)
/// [community utility-AI practice; estimate].
const INCUMBENT_DWELL_TICKS: u32 = 18;
/// Incumbent score bonus of a support decision: a challenger must beat the incumbent by 1.15x
/// [community utility-AI inertia; estimate].
const INCUMBENT_BONUS_PM: i64 = 1_150;
/// A support-triangle challenger must be 2 m closer to the 9.5 m check distance [estimate].
const TRI_SWITCH_MARGIN_MM: i64 = 2_000;

/// Identifies one close teammate (`support_triangle_idx`) to check toward the ball carrier at an
/// open passing angle. Committed with hysteresis (round 4): the incumbent keeps the role for at
/// least [`INCUMBENT_DWELL_TICKS`] and then until a challenger is [`TRI_SWITCH_MARGIN_MM`] closer to
/// the 9.5 m target; evaluated once per tick per team (stamped like the team plan) so every
/// player processed this tick sees the same pick.
fn designated_support_triangle_idx(state: &MatchState, side: TeamSide) -> Option<usize> {
    let s_idx = side.index();
    let ball_xy = state.ball.pos.xy();
    let stamp = state.tick.wrapping_add(1);
    if let Ok(mems) = state.ai_memory.try_borrow() {
        let m = &mems[s_idx];
        if m.tri_eval == stamp {
            return (m.tri_idx != 0).then_some(m.tri_idx as usize);
        }
    }
    let carrier_idx = match state.ball.owner {
        Some((o_side, o_idx)) if o_side == side => Some(o_idx),
        _ => None,
    };
    let players = &state.players[s_idx];
    let cost_of = |idx: usize| -> Option<i64> {
        let p = players.get(idx)?;
        if idx == 0 || Some(idx) == carrier_idx || p.sent_off {
            return None;
        }
        let d_mm = p.pos.dist(ball_xy).to_milli();
        let role_bonus = if p.role == PlayerRole::Midfielder { -2_500 } else { 0 };
        Some((d_mm - 9_500).abs() + role_bonus)
    };
    let mut best: Option<(i64, usize)> = None;
    for idx in 1..players.len() {
        if let Some(cost) = cost_of(idx) {
            if best.is_none_or(|(bc, _)| cost < bc) {
                best = Some((cost, idx));
            }
        }
    }
    let Ok(mut mems) = state.ai_memory.try_borrow_mut() else {
        return best.map(|(_, i)| i);
    };
    let m = &mut mems[s_idx];
    let inc = m.tri_idx as usize;
    let pick = match (cost_of(inc), best) {
        (Some(ic), Some((bc, bi))) => {
            let held = stamp.wrapping_sub(m.tri_since);
            if bi != inc && held >= INCUMBENT_DWELL_TICKS && bc + TRI_SWITCH_MARGIN_MM < ic {
                Some(bi)
            } else {
                Some(inc)
            }
        }
        (_, b) => b.map(|(_, i)| i),
    };
    let pick_u8 = pick.map_or(0, |i| i as u8);
    if pick_u8 != m.tri_idx {
        m.tri_idx = pick_u8;
        m.tri_since = stamp;
    }
    m.tri_eval = stamp;
    pick
}

/// `passer_ready` Schmitt trigger (round 4): the carrier counts as facing forward when
/// `facing.x * attack_sign` rises above `-0.10` and stops when it falls below `-0.30`, with at
/// least 12 ticks between toggles, so the run push and the runners' move class do not toggle while
/// the carrier turns [estimate]. A new carrier starts from the old single threshold (`-0.15`).
/// With no carrier of ours (pass in flight, loose ball) it is `true`, as before. Evaluated once
/// per tick per team (stamped).
const PASSER_READY_ON_PM: i64 = -100;
const PASSER_READY_OFF_PM: i64 = -300;
const PASSER_READY_HOLD_TICKS: u32 = 12;
fn passer_ready_schmitt(state: &MatchState, side: TeamSide) -> bool {
    let Some((_, ci)) = state.ball.owner.filter(|&(os, _)| os == side) else {
        return true;
    };
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let carrier = &state.players[side.index()][ci];
    let f = Vec2::from_bam(carrier.facing_bam, Fp::ONE).x.mul(Fp::from_int(attack_sign as i32));
    let stamp = state.tick.wrapping_add(1);
    let Ok(mut mems) = state.ai_memory.try_borrow_mut() else {
        return f > Fp::from_milli(-150);
    };
    let m = &mut mems[side.index()];
    if m.pr_eval == stamp {
        return m.pr_on;
    }
    if m.pr_carrier != ci as u8 || m.pr_eval.wrapping_add(1) != stamp {
        m.pr_on = f > Fp::from_milli(-150);
        m.pr_since = stamp;
        m.pr_carrier = ci as u8;
    } else if stamp.wrapping_sub(m.pr_since) >= PASSER_READY_HOLD_TICKS {
        if m.pr_on && f < Fp::from_milli(PASSER_READY_OFF_PM) {
            m.pr_on = false;
            m.pr_since = stamp;
        } else if !m.pr_on && f > Fp::from_milli(PASSER_READY_ON_PM) {
            m.pr_on = true;
            m.pr_since = stamp;
        }
    }
    m.pr_eval = stamp;
    m.pr_on
}

/// Computes tactical movement for a non-controlled outfield player `players[side][idx]`.
pub fn compute_outfield_ai_intent(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
) -> AiMoveIntent {
    let p = &state.players[side.index()][idx];
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let half_len = state.format.half_length();
    let ball_xy = state.ball.pos.xy();

    // 1. Active Pass Receiver Meeting: attack the incoming pass trajectory decisively!
    if let Some(ref pass) = state.ball.pass_in_flight {
        if pass.team == side && pass.intended_receiver_idx == idx {
            let (recv_pt, how) = receive_point(state, side, idx);
            if how != Receive::Contested {
                note_intent_target(state, side, idx, recv_pt, false); // target memory (no snap on return)
                let (move_dir, sprint) = receive_move(p, recv_pt, how);
                return AiMoveIntent {
                    move_dir,
                    sprint,
                    jockey: move_dir == Vec2::ZERO,
                    trigger_dive: None,
                };
            }
            // Contested already returned the earliest intercept from this forecast.
            let intercept_pt = recv_pt;
            let delta_meet = intercept_pt - p.pos;
            let mut contested_close = false;
            for opp in &state.players[side.opponent().index()] {
                if !opp.sent_off && opp.pos.dist(intercept_pt) <= Fp::from_milli(4_200) {
                    contested_close = true;
                    break;
                }
            }
            note_intent_target(state, side, idx, intercept_pt, false); // target memory (no snap on return)
            if delta_meet.len() <= Fp::from_milli(220) && !contested_close {
                return AiMoveIntent {
                    move_dir: Vec2::ZERO,
                    sprint: false,
                    jockey: true,
                    trigger_dive: None,
                };
            }
            let step_to_ball = if delta_meet.len() <= Fp::from_milli(280) {
                (ball_xy - p.pos).normalize_or_zero()
            } else {
                delta_meet.normalize_or_zero()
            };
            return AiMoveIntent {
                move_dir: step_to_ball,
                sprint: contested_close || delta_meet.len() > Fp::from_milli(650),
                jockey: !contested_close && delta_meet.len() <= Fp::from_milli(550),
                trigger_dive: None,
            };
        }
    }

    // 2. During non-OpenPlay phases, drift smoothly toward tactical home anchor.
    if !matches!(state.phase, MatchPhase::OpenPlay) {
        let anchor = world_anchor_for_player(state, side, idx, Fp::ZERO);
        note_intent_target(state, side, idx, anchor, false); // target memory (no snap on return)
        let delta = anchor - p.pos;
        if delta.len() < Fp::from_milli(400) {
            return AiMoveIntent {
                move_dir: Vec2::ZERO,
                sprint: false,
                jockey: false,
                trigger_dive: None,
            };
        }
        return AiMoveIntent {
            move_dir: delta.normalize_or_zero(),
            sprint: false,
            jockey: false,
            trigger_dive: None,
        };
    }

    // 2b. FIFA 22 / EA FC 27 Teammate Contain (`RB / R1` held by human on defense):
    //     Conservative `1.48m` contain gap in Tactical mode so user must switch & time manual Stand Tackle!
    //     Round 4, area T: the contain mate is registered in the team plan as the second engager
    //     (excluded from presser / cover / mark election, AI presser demoted to cover), his target
    //     is low-passed through the plan's target memory and his move class is 1.
    if state.teammate_contain_idx[side.index()] == Some(idx)
        && state.ball.owner.map(|(s, _)| s) != Some(side)
    {
        update_team_plan(state, side);
        let own_goal = Vec2::new(Fp::from_milli(-attack_sign * half_len.to_milli()), Fp::ZERO);
        let pred_ball = predict_ball_xy_at_ticks(state, 5);
        let is_legacy = state.control_settings[side.index()].defending_mode
            == crate::input::DefendingMode::Legacy;
        let hold_gap = Fp::from_milli(if is_legacy { 650 } else { 1_480 });
        let raw = pred_ball + (own_goal - pred_ball).normalize_or_zero().scale(hold_gap);
        let contain_pt = {
            let mut mems = state.ai_memory.borrow_mut();
            let m = &mut mems[side.index()];
            let t = match (m.target.get(idx).copied(), m.target_tick.get(idx).copied()) {
                (Some(prev), Some(tt)) if tt != 0 && tt.wrapping_add(1) == state.tick => {
                    prev.lerp(raw, Fp::from_milli(650))
                }
                _ => raw,
            };
            if idx < m.target.len() {
                m.target[idx] = t;
                m.target_tick[idx] = state.tick;
            }
            if let Some(c) = m.move_class.get_mut(idx) {
                *c = 1;
            }
            t
        };
        let delta = contain_pt - p.pos;
        let dist = delta.len();
        return AiMoveIntent {
            move_dir: if dist > Fp::from_milli(140) {
                delta.normalize_or_zero()
            } else {
                Vec2::ZERO
            },
            sprint: dist > Fp::from_milli(1_450),
            jockey: dist <= Fp::from_milli(1_750),
            trigger_dive: None,
        };
    }

    // 3. Loose ball: exactly ONE elected chaser per team (exclusivity layer, `elect_chaser`). Everyone
    //    else goes to his tactical slot, yielding around the chaser's path.
    if state.ball.owner.is_none() {
        update_team_plan(state, side);
        if elected_chaser(state, side) == Some(idx) {
            let ci = chase_intent(state, side, idx);
            let chase_pt = state.ai_memory.borrow()[side.index()].chaser_pt;
            note_intent_target(state, side, idx, chase_pt, true); // target memory (no snap on return)
            return ci;
        }
    }

    // 4. Phase-aware formation shape, role behaviours, committed marking/pressing & smoothed targets.
    outfield_shape_intent(state, side, idx)
}

/// Checks if an opposing outfielder stands (or will step) directly in the shooting corridor between shooter and goal mouth.
fn is_shot_corridor_blocked(
    state: &MatchState,
    side: TeamSide,
    shooter_pos: Vec2,
    shot_target: Vec2,
) -> bool {
    let ray = shot_target - shooter_pos;
    let dist = ray.len();
    if dist <= Fp::from_milli(500) {
        return false;
    }
    let dir = ray.normalize_or_zero();
    let check_len = (dist - Fp::from_milli(1_400)).max(Fp::from_milli(3_500)).min(dist);
    for opp in state.players[side.opponent().index()].iter().skip(1) {
        if opp.sent_off {
            continue;
        }
        let rel_now = opp.pos - shooter_pos;
        let along_now = rel_now.dot(dir);
        if along_now > Fp::from_milli(180) && along_now < check_len {
            let ball_t = along_now.div(Fp::from_milli(22_500)).min(Fp::from_milli(450));
            let pred_opp = opp.pos + opp.vel.scale(ball_t);
            let rel = pred_opp - shooter_pos;
            let along = rel.dot(dir).clamp(Fp::ZERO, dist);
            let perp = (rel - dir.scale(along)).len();
            let block_r = Fp::from_milli(640) + along.mul(Fp::from_milli(55));
            if perp < block_r {
                return true;
            }
        }
    }
    false
}

/// Chance quality of a shot struck from `from` by `side`'s `shooter_idx`, as an expected-goals
/// proxy in permille (`0..=650`). The base is `450 x theta^2`, theta the goal mouth angle seen from
/// the shot (rad), which reproduces open-play xG by distance for central shots (0.19 from the
/// penalty spot, 0.55 at 6 m, 0.07 at 18 m, 0.04 at 25 m; xGstats 2024/25 top-5 leagues: 0.405
/// 0-6 m, 0.150 6-12 m, 0.092 12-18 m, 0.040 18-25 m) and falls off at tight angles. It is then
/// scaled by the factors xG models and FIFA's own shot-chance reading name: pressure from the
/// nearest outfield opponent (StatsBomb "under pressure"; FIFA 16 product.ini shot-chance pressure
/// 0.85-0.95), each defender in the shot triangle (StatsBomb odds ratio 0.79), a keeper out of the
/// triangle (open goal, odds ratio 1.83), the shooter's body shape and a full sprint.
pub fn shot_quality_pm(state: &MatchState, side: TeamSide, shooter_idx: usize, from: Vec2) -> i64 {
    let Some(me) = state.players[side.index()].get(shooter_idx) else {
        return 0;
    };
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let gx = Fp::from_milli(attack_sign * state.format.half_length().to_milli());
    let hw = state.format.goal_half_width();
    let post_a = Vec2::new(gx, hw);
    let post_b = Vec2::new(gx, -hw);
    let mut q = goal_mouth_quality_pm(state, side, from);
    let opp = &state.players[side.opponent().index()];
    let mut nearest = Fp::from_int(99);
    let mut blockers = 0_i64;
    // Inside the triangle (from, post_a, post_b): same side of all three edges.
    let side_of = |p: Vec2, s: Vec2, e: Vec2| -> bool {
        let d = e - s;
        let r = p - s;
        (d.x.mul(r.y) - d.y.mul(r.x)) >= Fp::ZERO
    };
    let in_triangle = |p: Vec2| -> bool {
        let s1 = side_of(p, from, post_a);
        let s2 = side_of(p, post_a, post_b);
        let s3 = side_of(p, post_b, from);
        s1 == s2 && s2 == s3
    };
    for o in opp.iter().skip(1) {
        if o.sent_off {
            continue;
        }
        nearest = nearest.min(o.pos.dist(from));
        if in_triangle(o.pos) {
            blockers += 1;
        }
    }
    q = q * if nearest < Fp::from_milli(1_000) {
        550
    } else if nearest < Fp::from_milli(2_000) {
        750
    } else if nearest < Fp::from_milli(3_000) {
        900
    } else {
        1_000
    } / 1_000;
    for _ in 0..blockers.min(3) {
        q = q * 790 / 1_000;
    }
    let gk = &opp[0];
    if !gk.sent_off && !in_triangle(gk.pos) && (gk.pos.x - gx).abs() > Fp::from_milli(1_200) {
        q = q * 1_500 / 1_000;
    }
    let to_goal = (Vec2::new(gx, Fp::ZERO) - from).normalize_or_zero();
    let body_cos = Vec2::from_bam(me.facing_bam, Fp::ONE).dot(to_goal);
    if body_cos < Fp::ZERO {
        q = q * 500 / 1_000;
    } else if body_cos < Fp::from_milli(350) {
        q = q * 750 / 1_000;
    }
    if me.vel.len() > Fp::from_milli(6_600) {
        q = q * 850 / 1_000;
    }
    q.clamp(0, 650)
}

/// The goal-mouth part of [`shot_quality_pm`]: `450 x theta^2` permille, theta the angle the goal
/// mouth subtends from `from` (`0..=650`), with no defender, pressure or body factor. It depends on
/// the goal frame alone, the same in every format.
pub fn goal_mouth_quality_pm(state: &MatchState, side: TeamSide, from: Vec2) -> i64 {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let gx = Fp::from_milli(attack_sign * state.format.half_length().to_milli());
    let hw = state.format.goal_half_width();
    let a = Vec2::new(gx, hw) - from;
    let b = Vec2::new(gx, -hw) - from;
    let cross = (a.x.mul(b.y) - a.y.mul(b.x)).abs();
    let denom = a.len().mul(b.len()) + a.dot(b);
    // tan(theta / 2); theta >= 90 degrees (within ~3.7 m of the goal centre) caps the quality.
    if denom <= Fp::from_milli(1) || cross >= denom {
        650
    } else {
        let t = cross.div(denom);
        // atan(t) ~= t / (1 + 0.28 t^2) for t <= 1.
        let theta = t.div(Fp::ONE + t.mul(t).mul(Fp::from_milli(280))).mul(Fp::from_int(2));
        theta.mul(theta).mul(Fp::from_milli(450)).to_milli().clamp(0, 650)
    }
}

/// Whether the ball has gone back out of `side`'s shooting range at `lp`: beyond the CPU's longest
/// shot, or where even an open, unpressured shot would not reach the level's gate
/// (`goal_mouth_quality_pm` below `shot_min_quality_pm`). Goal-relative, so the same in every
/// format; the shorter Rush pitch simply puts more of it within range.
pub fn ball_out_of_shooting_range(state: &MatchState, side: TeamSide, lp: &LevelProfile) -> bool {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let goal = Vec2::new(Fp::from_milli(attack_sign * state.format.half_length().to_milli()), Fp::ZERO);
    let ball = state.ball.pos.xy();
    ball.dist(goal) > Fp::from_milli(CPU_MAX_SHOT_DIST_MM)
        || goal_mouth_quality_pm(state, side, ball) * 1_000 < lp.shot_min_quality_pm * SHOT_PATIENCE_RANGE_PM
}

/// A teammate clearly better placed to score than the carrier's own chance `own_q`, reachable by a
/// ground pass through an open lane, onside, with no opponent within 2 m of him (FIFA's CPU "will
/// constantly look to create better scoring opportunities"; the keeper report's rec 23: prefer
/// the ball to the better-placed runner). Returns the pass direction.
fn better_placed_mate(state: &MatchState, side: TeamSide, carrier: usize, own_q: i64) -> Option<Vec2> {
    let me = &state.players[side.index()][carrier];
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let onside_x = compute_onside_limit_x(state, side).to_milli() * attack_sign;
    let offside_zone_mm = crate::referee::RulesProfile::of(state).offside_zone_mm(&state.format);
    let opps = &state.players[side.opponent().index()];
    let mut best: Option<(i64, Vec2)> = None;
    for (i, mate) in state.players[side.index()].iter().enumerate().skip(1) {
        if i == carrier || mate.sent_off {
            continue;
        }
        let target = mate.pos + mate.vel.scale(Fp::from_milli(200));
        let lane = target - me.pos;
        let d = lane.len();
        if d < Fp::from_milli(3_000) || d > Fp::from_milli(18_000) {
            continue;
        }
        let proj = mate.pos.x.to_milli() * attack_sign;
        if state.rules.offsides_enabled
            && proj > offside_zone_mm
            && proj > me.pos.x.to_milli() * attack_sign + 100
            && proj > onside_x + 100
        {
            continue;
        }
        let q_mate = shot_quality_pm(state, side, i, target);
        if q_mate < own_q * 8 / 5 + 40 {
            continue;
        }
        let dir = lane.normalize_or_zero();
        let open = opps.iter().skip(1).all(|o| {
            if o.sent_off {
                return true;
            }
            if o.pos.dist(target) < Fp::from_milli(2_000) {
                return false;
            }
            let rel = o.pos - me.pos;
            let along = rel.dot(dir);
            along <= Fp::from_milli(300)
                || along >= d - Fp::from_milli(300)
                || (rel - dir.scale(along)).len() > Fp::from_milli(1_300)
        });
        if open && best.is_none_or(|(bq, _)| q_mate > bq) {
            best = Some((q_mate, dir));
        }
    }
    best.map(|(_, d)| d)
}

/// Deterministic noise in `-max..=max` for `(a, b, c)` (no shared rng draw).
fn hash_noise(a: u32, b: u32, c: u32, max: i64) -> i64 {
    if max <= 0 {
        return 0;
    }
    let mut z = ((a as u64) << 32) ^ ((b as u64) << 16) ^ (c as u64) ^ 0xD1B5_4A32_D192_ED03;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % (2 * max as u64 + 1)) as i64 - max
}

/// Whether `vision` lets `side`'s carrier at `level` see an inventive option toward `mate` right now
/// (FIFA 12: "Players with high vision will see opportunities for through balls that other players
/// won't"). The roll drifts over 0.75 s so an option does not flicker tick to tick.
fn sees_option(state: &MatchState, side: TeamSide, lp: &LevelProfile, vision: u8, mate: usize, kind: u32) -> bool {
    let see = (lp.see_options_pm + (i64::from(vision) - 70) * VISION_SEE_PM_PER_POINT).clamp(0, 1_000);
    if see >= 1_000 {
        return true;
    }
    let roll = (smooth_noise_pm(state.tick, 45, side.index() as u32 * 97 + kind, mate as u32) + 1_000) / 2;
    roll < see
}

/// Measures free forward dribbling space (`0m..18m`) along `dir` before encountering an opponent.
fn measure_free_space_ahead(
    state: &MatchState,
    side: TeamSide,
    origin: Vec2,
    dir: Vec2,
) -> Fp {
    let mut free = Fp::from_milli(18_000);
    for opp in state.players[side.opponent().index()].iter().skip(1) {
        if opp.sent_off {
            continue;
        }
        let rel = opp.pos - origin;
        let along = rel.dot(dir);
        if along > Fp::from_milli(-350) && along < free {
            let perp = (rel - dir.scale(along.max(Fp::ZERO))).len();
            if perp < Fp::from_milli(2_600) {
                free = free.min(along.max(Fp::ZERO));
            }
        }
    }
    free
}

/// The stick the CPU's virtual user holds to put a shot from `kicker_pos` at `target_y` on the goal
/// line when it drives a human side, whose shots go through that side's Shot Assistance like a
/// person's (`execute_kick`). Assisted reads a person's stick as a tilt across the goal frame
/// (frame tilt x 0.82 + the stick's ray x 0.18), so the world-space ray at the corner that the CPU
/// path aims (and that `execute_kick` takes as the CPU's exact aim) lands near the centre on the
/// human path: from 12 m a ray at the far corner reads as a target about 1.1 m off centre instead
/// of 2.85 m. A person with Assisted shooting tilts the stick toward the corner instead ("Shot
/// direction will be assisted to always aim towards the goal", FIFA 17 in-game text; Semi: "You
/// have to aim toward the target", FIFPlay), so the virtual user inverts the side's assistance for
/// its corner: the tilt whose assisted, error-free shot crosses the goal line at `target_y`
/// (Manual: the ray itself). The goal-line crossing rises with the stick's lateral tilt on each
/// side of the neutral-stick snap, so each branch is solved by bisection on the tilt (permille);
/// the result keeps the stick toward the goal.
pub fn virtual_user_shot_stick(state: &MatchState, side: TeamSide, kicker_pos: Vec2, target_y: Fp, finesse: bool) -> Vec2 {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let opp_goal_x = Fp::from_milli(attack_sign * state.format.half_length().to_milli());
    let goal_half_w = state.format.goal_half_width();
    let opp_gk_y = state.players[side.opponent().index()][0].pos.y;
    let assist = state.control_settings[side.index()].shot_assist;
    let dx_goal = (opp_goal_x - kicker_pos.x).abs().max(Fp::from_milli(1_500));
    let stick = |sy_pm: i64| -> Vec2 {
        let sy = Fp::from_milli(sy_pm);
        let sx = (Fp::ONE - sy.mul(sy)).max(Fp::ZERO).sqrt();
        Vec2::new(sx.mul(Fp::from_int(attack_sign as i32)), sy)
    };
    // Error-free goal-line crossing (mm) of a shot with the stick tilted `sy_pm`.
    let crossing = |sy_pm: i64| -> i64 {
        let aim = stick(sy_pm);
        let ty = crate::sim::shot_assist_target_y(
            aim,
            kicker_pos,
            attack_sign,
            opp_goal_x,
            goal_half_w,
            opp_gk_y,
            finesse,
            false,
        );
        if assist == crate::input::AssistLevel::Assisted {
            return ty.to_milli();
        }
        let d = crate::sim::shot_assist_base_dir(aim, kicker_pos, attack_sign, opp_goal_x, ty, assist);
        let toward = d.x.mul(Fp::from_int(attack_sign as i32));
        if toward > Fp::from_milli(120) {
            (kicker_pos.y + dx_goal.mul(d.y).div(toward)).to_milli()
        } else if d.y >= Fp::ZERO {
            i64::MAX / 4
        } else {
            -i64::MAX / 4
        }
    };
    let goal = target_y.to_milli();
    // The smallest tilt in `lo..=hi` whose crossing reaches the target (the crossing is
    // non-decreasing in the tilt on each branch), and its lower neighbour.
    let solve = |lo: i64, hi: i64| -> [i64; 2] {
        let (mut a, mut b) = (lo, hi);
        while a < b {
            let m = a + (b - a) / 2;
            if crossing(m) >= goal {
                b = m;
            } else {
                a = m + 1;
            }
        }
        [a, (a - 1).max(lo)]
    };
    let [p0, p1] = solve(161, 1_000);
    let [n0, n1] = solve(-1_000, -161);
    let [c0, c1] = solve(-160, 160);
    let best = [p0, p1, n0, n1, c0, c1, 0]
        .into_iter()
        .min_by_key(|&s| ((crossing(s) - goal).abs(), s.abs()))
        .unwrap_or(0);
    stick(best)
}

/// Side-effect-free variant of [`generate_cpu_input`] for callers OUTSIDE `MatchSimulation::tick`
/// (auto-pilot of a human side, HUD suggestions, tools). `generate_cpu_input` runs the team plan and
/// the shape intent for the controlled player, which write into `MatchState::ai_memory` (hashed
/// state). Inside `tick` that is wanted, once per tick per CPU side; outside it the writes would
/// not be reproduced by a replay of the recorded inputs, so this wrapper snapshots and restores the
/// AI memory around the call and leaves `state_hash` unchanged.
///
/// The frame is tagged [`crate::input::RESERVED_VIRTUAL_USER_FLAG`]: it is the CPU's virtual user,
/// not a person's pad, so the sim drives its controlled player through the virtual user's intent
/// layer (the AI command filter and full avoidance), as on a CPU side (`docs/human-cpu-parity.md`).
pub fn suggest_cpu_input(state: &MatchState, side: TeamSide, difficulty: CpuDifficulty) -> InputFrame {
    let saved = state.ai_memory.borrow().clone();
    let mut frame = generate_cpu_input(state, side, difficulty);
    *state.ai_memory.borrow_mut() = saved;
    frame.reserved |= crate::input::RESERVED_VIRTUAL_USER_FLAG;
    frame
}

/// Generates a deterministic `InputFrame` for a CPU-controlled team at `difficulty` (its
/// [`LevelProfile`]: decisions, reactions, marking and execution per FIFA level).
/// NOTE: writes the tick's team plan and the controlled player's smoothed shape target into
/// `state.ai_memory` (interior mutability; part of the hashed state). Call it exactly once per tick
/// per CPU side from `MatchSimulation::tick`; anything outside the tick must use
/// [`suggest_cpu_input`], or a replay of the recorded inputs will diverge.
pub fn generate_cpu_input(
    state: &MatchState,
    side: TeamSide,
    difficulty: CpuDifficulty,
) -> InputFrame {
    let mut patience_op = 0_u16;
    let mut frame = virtual_user_frame(state, side, difficulty, &mut patience_op);
    // What the shooting patience did this frame travels with the frame; the sim writes the state
    // (`MatchState::shot_patience`) inside the tick.
    frame.reserved |= patience_op & crate::input::RESERVED_PATIENCE_MASK;
    frame
}

/// Whether `side`'s virtual user is in its shooting-patience window: it passed up a chance and
/// fewer than [`SHOT_PATIENCE_BEATS`] of its decision beats have gone by since
/// (`MatchState::shot_patience`; the window also ends when the ball goes back out of range).
#[inline]
pub fn shot_patient(state: &MatchState, side: TeamSide) -> bool {
    let k = u32::from(state.shot_patience[side.index()]);
    k > 0 && k <= SHOT_PATIENCE_BEATS
}

/// The body of [`generate_cpu_input`]. `patience_op` receives what the shooting patience did this
/// frame (`input::RESERVED_PATIENCE_*`, `0` for nothing).
fn virtual_user_frame(
    state: &MatchState,
    side: TeamSide,
    difficulty: CpuDifficulty,
    patience_op: &mut u16,
) -> InputFrame {
    use crate::input::{RESERVED_PATIENCE_ARM, RESERVED_PATIENCE_BEAT, RESERVED_PATIENCE_END};
    let side_idx = side.index();
    let ctrl_idx = state.controlled_idx[side_idx];
    let me = &state.players[side_idx][ctrl_idx];
    let fmt = &state.format;
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let half_len = state.format.half_length();
    let half_wid = state.format.half_width();
    let goal_half_w = state.format.goal_half_width();
    let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());
    let own_goal_x = -opp_goal_x;

    // Handle KickOff & SetPiece restarts
    match state.phase {
        MatchPhase::KickOff {
            team,
            wait_ticks,
        } if team == side => {
            if wait_ticks >= 24 {
                return vec_and_buttons_to_input(
                    Vec2::new(Fp::from_int(-attack_sign as i32), Fp::from_milli(350)),
                    Vec2::ZERO,
                    BTN_PASS,
                );
            }
            return InputFrame::IDLE;
        }
        MatchPhase::SetPiece {
            kind,
            team,
            spot,
            taker_idx,
            wait_ticks,
        } if team == side => {
            let taker = &state.players[side_idx][taker_idx];
            if let PlayerActionState::Charging {
                button,
                ticks,
                aim: stored_aim,
                ..
            } = taker.action
            {
                let target_charge: u16 = match kind {
                    RestartKind::PenaltyKick => 11,
                    RestartKind::CornerKick => {
                        if (button & BTN_PASS) != 0 {
                            7
                        } else {
                            12 + ((state.tick % 4) as u16)
                        }
                    }
                    RestartKind::GoalKick => 13,
                    RestartKind::ThrowIn => 9,
                    RestartKind::FreeKick => 11,
                };
                let hold_aim = if stored_aim.len() > Fp::from_milli(120) {
                    stored_aim.normalize_or_zero()
                } else {
                    Vec2::from_bam(taker.facing_bam, Fp::ONE)
                };
                if ticks >= charge_units_to_ticks(target_charge, button) {
                    return vec_and_buttons_to_input(hold_aim, hold_aim, 0);
                }
                return vec_and_buttons_to_input(hold_aim, hold_aim, button);
            }

            if wait_ticks >= 24 {
                let (btn, aim) = match kind {
                    RestartKind::PenaltyKick => (
                        BTN_SHOOT,
                        Vec2::new(
                            Fp::from_int(attack_sign as i32),
                            if (state.tick & 1) == 0 {
                                Fp::from_milli(580)
                            } else {
                                Fp::from_milli(-580)
                            },
                        )
                        .normalize_or_zero(),
                    ),
                    RestartKind::CornerKick => {
                        let short_corner = (state.tick & 3) == 0;
                        if short_corner {
                            let y_in = if spot.y >= Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                            (
                                BTN_PASS,
                                Vec2::new(
                                    Fp::from_milli(-attack_sign * 780),
                                    y_in.mul(Fp::from_milli(620)),
                                )
                                .normalize_or_zero(),
                            )
                        } else {
                            let pen_x = Fp::from_milli(
                                attack_sign
                                    * (half_len.to_milli()
                                        - state.format.box_deep(crate::sim::CORNER_AIM_DEPTH_MM)),
                            );
                            (BTN_LOB, (Vec2::new(pen_x, Fp::ZERO) - spot).normalize_or_zero())
                        }
                    }
                    RestartKind::ThrowIn => {
                        let y_in = if spot.y >= Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                        let mut best_dir =
                            Vec2::new(Fp::from_milli(attack_sign * 420), y_in).normalize_or_zero();
                        let mut best_sc = Fp::from_int(-999);
                        for (m_idx, mate) in state.players[side_idx].iter().enumerate().skip(1) {
                            if m_idx == taker_idx || mate.sent_off {
                                continue;
                            }
                            let d = spot.dist(mate.pos);
                            if d < Fp::from_milli(2_500) || d > Fp::from_milli(21_000) {
                                continue;
                            }
                            let mut opp_clr = Fp::from_milli(9_000);
                            for opp in &state.players[side.opponent().index()] {
                                if !opp.sent_off {
                                    opp_clr = opp_clr.min(opp.pos.dist(mate.pos));
                                }
                            }
                            let sc = opp_clr.mul(Fp::from_int(2))
                                + (mate.pos.x - spot.x).mul(Fp::from_milli(attack_sign * 250));
                            if sc > best_sc {
                                best_sc = sc;
                                best_dir = (mate.pos - spot).normalize_or_zero();
                            }
                        }
                        (BTN_PASS, best_dir)
                    }
                    RestartKind::GoalKick => {
                        let (gk_btn, _, gk_aim) = choose_safe_gk_distribution(state, side);
                        (gk_btn, gk_aim)
                    }
                    RestartKind::FreeKick => {
                        // Rush free kicks are always indirect ("shooting directly at the goal is not
                        // allowed", EA FC 25 Rush Deep Dive), as is any IFAB indirect free kick:
                        // pass to a teammate.
                        let is_indirect_fk = !crate::referee::RulesProfile::of(state).direct_free_kicks()
                            || state.restart_touch_state.is_some_and(|rt| rt.indirect);
                        let goal_vec = Vec2::new(opp_goal_x, Fp::ZERO) - spot;
                        if !is_indirect_fk && goal_vec.len() <= Fp::from_milli(25_000) {
                            (BTN_SHOOT | BTN_FINESSE, goal_vec.normalize_or_zero())
                        } else {
                            let mut best_dir =
                                Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO);
                            let mut best_sc = Fp::from_int(-999_999);
                            for (m_idx, mate) in state.players[side_idx].iter().enumerate().skip(1) {
                                if m_idx == taker_idx || mate.sent_off {
                                    continue;
                                }
                                let d = spot.dist(mate.pos);
                                if d < Fp::from_milli(2_200) || d > Fp::from_milli(24_000) {
                                    continue;
                                }
                                let mut opp_clr = Fp::from_milli(9_000);
                                for opp in &state.players[side.opponent().index()] {
                                    if !opp.sent_off {
                                        opp_clr = opp_clr.min(opp.pos.dist(mate.pos));
                                    }
                                }
                                let sc = opp_clr.mul(Fp::from_int(2))
                                    + (mate.pos.x - spot.x).mul(Fp::from_milli(attack_sign * 220))
                                    - d.mul(Fp::from_milli(120));
                                if sc > best_sc {
                                    best_sc = sc;
                                    best_dir = (mate.pos - spot).normalize_or_zero();
                                }
                            }
                            (BTN_PASS, best_dir)
                        }
                    }
                };
                return vec_and_buttons_to_input(aim, aim, btn);
            }
            return InputFrame::IDLE;
        }
        MatchPhase::OpenPlay => {}
        _ => return InputFrame::IDLE,
    }

    let lp = level_profile(difficulty);
    // Shooting patience ends once its window is spent or the ball has gone back out of range.
    if state.shot_patience[side_idx] > 0 && (!shot_patient(state, side) || ball_out_of_shooting_range(state, side, lp)) {
        *patience_op = RESERVED_PATIENCE_END;
    }

    if state.ball.owner == Some((side, 0)) && state.ball.gk_hold_ticks < 88 {
        let gk = &state.players[side_idx][0];
        if let PlayerActionState::Charging {
            button,
            ticks,
            aim: stored_aim,
            ..
        } = gk.action
        {
            let (_, target_ch, fallback_aim) = choose_safe_gk_distribution(state, side);
            let hold_aim = if stored_aim.len() > Fp::from_milli(120) {
                stored_aim.normalize_or_zero()
            } else {
                fallback_aim
            };
            if ticks >= target_ch {
                return vec_and_buttons_to_input(Vec2::ZERO, hold_aim, 0);
            }
            return vec_and_buttons_to_input(Vec2::ZERO, hold_aim, button);
        }
        let (gk_btn, _, gk_aim) = choose_safe_gk_distribution(state, side);
        return vec_and_buttons_to_input(gk_aim, gk_aim, gk_btn);
    }

    // Reaction speed: the level's decision interval, scaled by the carrier's Reactions (FIFA 12:
    // Reactions "how responsive a player feels"): 0.85x at 99, 1.15x at 40.
    let decision_cadence: u32 = ((lp.decision_cadence as i64
        * (1_000 + (70 - i64::from(me.attributes.reactions())).clamp(-30, 30) * 5))
        / 1_000)
        .max(2) as u32;
    let cadence_tick = state.tick.wrapping_add((side_idx as u32) * 7);

    let mut nearest_opp_dist = Fp::from_int(999);
    let mut nearest_opp_vec = Vec2::ZERO;
    for opp in &state.players[side.opponent().index()] {
        if opp.sent_off {
            continue;
        }
        let d = me.pos.dist(opp.pos);
        if d < nearest_opp_dist {
            nearest_opp_dist = d;
            nearest_opp_vec = opp.pos - me.pos;
        }
    }

    let evade_stride = |desired: Vec2| -> Vec2 {
        if nearest_opp_dist < Fp::from_milli(3_800) && nearest_opp_vec.len() > Fp::from_milli(80) {
            let opp_dir = nearest_opp_vec.normalize_or_zero();
            let perp_a = Vec2::new(-opp_dir.y, opp_dir.x);
            let perp_b = Vec2::new(opp_dir.y, -opp_dir.x);
            let score_side = |cand: Vec2| -> Fp {
                let next_y = me.pos.y + cand.y.mul(Fp::from_milli(2_500));
                let wall_margin = (half_wid - next_y.abs())
                    .clamp(Fp::from_milli(-3_000), Fp::from_milli(6_000));
                cand.dot(desired).mul(Fp::from_milli(1_400)) + wall_margin.mul(Fp::from_milli(220))
            };
            let lateral = if evade_side(state, side, ctrl_idx, score_side(perp_a), score_side(perp_b)) {
                perp_a
            } else {
                perp_b
            };
            let head_on = opp_dir.dot(desired);
            if head_on > Fp::from_milli(250) {
                let lat_w = if nearest_opp_dist < Fp::from_milli(1_850) {
                    Fp::from_milli(760)
                } else {
                    Fp::from_milli(560)
                };
                (desired.scale(Fp::ONE - lat_w) + lateral.scale(lat_w) - opp_dir.scale(Fp::from_milli(220)))
                    .normalize_or_zero()
            } else {
                (desired - opp_dir.scale(Fp::from_milli(360))).normalize_or_zero()
            }
        } else {
            desired
        }
    };

    if let PlayerActionState::Charging {
        button,
        ticks,
        finesse,
        aim: stored_aim,
    } = me.action
    {
        let planned = state.cpu_target_charge[side_idx] as u16;
        let point_blank_press = nearest_opp_dist < Fp::from_milli(1_550);
        // Power-bar timing error: the CPU holds the button like a pad user and misses the planned
        // power by up to the level's error (FC 26: "the CPU now powers up shots and passes the same
        // way human players do"; FIFA 11: "too much button and you'll over hit"). Keyed on the
        // charge's start tick, so one charge has one error.
        let charge_start = state.tick.wrapping_sub(u32::from(ticks));
        let charge_err = hash_noise(charge_start, side_idx as u32 + 1, ctrl_idx as u32, lp.charge_err_units);
        let jitter = |base: u16| -> u16 { (i64::from(base) + charge_err).clamp(2, 22) as u16 };
        let target_charge: u16 = if (button & BTN_SHOOT) != 0 {
            let base = jitter(if planned >= 4 { planned } else { 11 });
            if point_blank_press { base.min(7) } else { base }
        } else {
            let base = jitter(if planned >= 4 { planned } else { 9 });
            if point_blank_press { base.min(6) } else { base }
        };
        let hold_aim = if stored_aim.len() > Fp::from_milli(120) {
            stored_aim.normalize_or_zero()
        } else {
            Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO)
        };
        // The virtual user aims the way a pad user does: the left stick holds the aim while the
        // bar fills and at the release. A person aims passes and shots with the left stick, which
        // `step_all_players` re-reads every tick of the charge and at the release (Pass Receiver
        // Lock "Late": "you retain the flexibility to adjust your passing direction until just
        // before kicking the ball"). The CPU path reads the aim from the frame's aim vector first,
        // the human path (a person, or this generator auto-piloting his side) from the left stick,
        // so both carry the same aim. Steering the charge glide away from the nearest opponent
        // with the left stick instead aimed the auto-pilot's passes and shots along that glide.
        let hold_btns = if finesse { button | BTN_FINESSE } else { button };
        if ticks >= charge_units_to_ticks(target_charge, button) {
            return vec_and_buttons_to_input(hold_aim, hold_aim, 0);
        } else {
            return vec_and_buttons_to_input(hold_aim, hold_aim, hold_btns);
        }
    }

    // --- ON-BALL CPU DECISION BRAIN (FIFA Space-Based Attacking: Angle-Gated Finishing + Byline Cutback + TTI Passing) ---
    if state.ball.owner == Some((side, ctrl_idx)) {
        let opp_gk = &state.players[side.opponent().index()][0];
        let opp_gk_y = opp_gk.pos.y;
        // Aim: the corner away from the keeper, as close to the post as the level dares.
        let primary_corner_y = if opp_gk_y >= Fp::ZERO {
            -goal_half_w.mul(Fp::from_milli(lp.shot_aim_pm))
        } else {
            goal_half_w.mul(Fp::from_milli(lp.shot_aim_pm))
        };
        let alt_corner_y = -primary_corner_y;
        let primary_target = Vec2::new(opp_goal_x, primary_corner_y);
        let alt_target = Vec2::new(opp_goal_x, alt_corner_y);
        let goal_center = Vec2::new(opp_goal_x, Fp::ZERO);
        let dist_to_goal = me.pos.dist(goal_center).max(Fp::ONE);
        let dx_goal = (opp_goal_x - me.pos.x).abs();
        let cos_goal_angle = dx_goal.div(dist_to_goal);
        // Never shoot from beyond 30 m, whatever the pitch: the goal and the strike are the same,
        // so a shorter pitch simply puts more of it within range.
        let max_shot_dist = Fp::from_milli(CPU_MAX_SHOT_DIST_MM);

        let urgent_press = lp.urgent_press
            && nearest_opp_dist < Fp::from_milli(1_850)
            && cadence_tick.is_multiple_of(3);
        let on_decision_beat = cadence_tick.is_multiple_of(decision_cadence) || urgent_press;

        // 1. Strict Angle-Gated Dual-Corner Finishing: NEVER shoot from `79°` dead byline angles outside the posts!
        let central_six_yard =
            dist_to_goal <= Fp::from_milli(5_800) && me.pos.y.abs() <= goal_half_w + Fp::from_milli(700);
        let good_shot_angle = cos_goal_angle >= Fp::from_milli(440)
            || (central_six_yard && cos_goal_angle >= Fp::from_milli(350));
        // A low level does not read the blockers and shoots into them.
        let corridor_open = |t: Vec2| !lp.shot_reads_blockers || !is_shot_corridor_blocked(state, side, me.pos, t);
        let chosen_shot_target = if corridor_open(primary_target) {
            Some(primary_target)
        } else if (opp_gk_y - alt_corner_y).abs() >= Fp::from_milli(1_450) && corridor_open(alt_target) {
            Some(alt_target)
        } else {
            None
        };
        // Shot selection (report rows 13-14): a chance-quality gate, not a range. A high level waits
        // for a better chance (FIFA 14 Legendary "refuses to shoot unless the conditions are all met
        // ... when the CPU does shoot they are highly likely to score"; FIFA 21 World Class and
        // Legendary shoot "almost only ... from inside the box"), a low level shoots on sight
        // ("random nice tries ... shots from anywhere" on Professional). Shooters of 80+ take the
        // longer chances more readily (FIFA's Long Shot Taker trait).
        let mut declined_shot = false;
        // The shot a declined chance would have been: taken after all when the chance cannot be
        // recycled by a pass (`declined_shot` below), never carried closer to goal.
        let mut declined_frame: Option<InputFrame> = None;
        // How close an opponent must be before that shot is taken after all.
        let mut declined_press_mm = DECLINED_SHOT_PRESS_MM;
        // Shooting patience (FIFA's Chance Creation: Shooting "Little"): having passed up a chance,
        // the team keeps the ball and takes only a sure chance until the ball has gone back out of
        // range or `SHOT_PATIENCE_BEATS` of the virtual user's decision beats have gone by. Every
        // decision beat in the window counts, whatever the carrier does with it.
        let patient = shot_patient(state, side) && *patience_op != RESERVED_PATIENCE_END;
        if on_decision_beat && patient {
            *patience_op = RESERVED_PATIENCE_BEAT;
        }
        if on_decision_beat && dist_to_goal <= max_shot_dist && good_shot_angle {
            // Through traffic: with both corners screened a level that reads blockers still shoots a
            // good chance (the blockers already cut its quality, x 0.79 each), as players do: some
            // shots are blocked, but a player does not wait for a clear lane. Before, it never shot
            // into a screened corridor and carried the ball on to find a clear one, which in a
            // crowded 11v11 box meant walking it in or losing it (`docs/passing-and-shooting.md`).
            let through_traffic = chosen_shot_target.is_none() && lp.shot_reads_blockers;
            if let Some(shot_target) = chosen_shot_target.or(through_traffic.then_some(primary_target)) {
                let q_raw = shot_quality_pm(state, side, ctrl_idx, me.pos);
                let base_min = lp.shot_min_quality_pm;
                let min_q = if me.attributes.shooting >= 80 {
                    base_min * 3 / 4
                } else {
                    base_min
                };
                // The shot this chance would be.
                let shot_frame = {
                    let aim = (shot_target - me.pos).normalize_or_zero();
                    let gk_off_line = (opp_gk.pos.x - opp_goal_x).abs();
                    let shot_btns = if lp.chip_shot
                        && gk_off_line > Fp::from_milli(5_800)
                        && dist_to_goal > Fp::from_milli(7_500)
                        && nearest_opp_dist > Fp::from_milli(1_800)
                    {
                        BTN_SHOOT | BTN_LOB
                    } else if lp.finesse_shot
                        && me.pos.y.abs() > Fp::from_milli(2_200)
                        && dist_to_goal >= Fp::from_milli(7_800)
                    {
                        BTN_SHOOT | BTN_FINESSE
                    } else {
                        BTN_SHOOT
                    };
                    // On a human side (the auto-pilot, the "sim to end") the shot goes through the
                    // side's Shot Assistance like a person's: tilt the stick for the corner as a
                    // person with that assistance would, instead of pointing a ray at it.
                    let aim = if cpu_side_profile(state, side).is_none() {
                        virtual_user_shot_stick(state, side, me.pos, shot_target.y, (shot_btns & BTN_FINESSE) != 0)
                    } else {
                        aim
                    };
                    vec_and_buttons_to_input(aim, aim, shot_btns)
                };
                // Patience: a chance between the gate and a good chance is taken with the level's
                // `shot_take_at_gate_pm`; a declined chance is recycled by a pass
                // (the ball goes back out), never dribbled closer (FIFA's CPU "spam of passes").
                // Once a chance has been passed up, only a good chance is taken in the window. A
                // good chance (`shot_sure_quality_pm`, an open chance from about 12-13 m) is always
                // taken; with the bar at a near-certain chance (280-320, inside about 8.5 m) the
                // CPU carried the ball toward goal until it was lost (`docs/passing-and-shooting.md`).
                let q_sure = lp.shot_sure_quality_pm.max(min_q + 1);
                // Use it or lose it: below the gate within 15 m because a defender is on him (often
                // screening the line too), the carrier keeps this shot in hand; if no pass is played
                // (checked below) he shoots rather than dribble into the tackle. At the top levels
                // defenders close to 1-3 m, which kept 83% of the 11v11 Legendary carrier's time in
                // range below the gate, and the ball was carried on until it was lost
                // (`docs/passing-and-shooting.md`).
                if q_raw < min_q
                    && q_raw >= PRESSED_SHOT_MIN_Q
                    && dist_to_goal <= Fp::from_milli(PRESSED_SHOT_MAX_MM)
                    && nearest_opp_dist < Fp::from_milli(DECLINED_SHOT_PRESS_MM)
                {
                    // Kept in hand until the tackle is about to land: with a defender near but not
                    // on him he recycles it or works a better chance (in 5v5 this branch took 53 of
                    // 75 shots, from 12-16 m with a man within 2.5 m: half of all possessions).
                    declined_frame = Some(shot_frame);
                    declined_press_mm = FIRST_TIME_TACKLE_MM;
                }
                if !(through_traffic && q_raw < q_sure) {
                    let will = if q_raw >= q_sure {
                        1_000
                    } else if patient {
                        0
                    } else {
                        lp.shot_take_at_gate_pm
                    };
                    let will_roll = (hash_noise(state.tick, side_idx as u32 + 7, ctrl_idx as u32, 500) + 500).clamp(0, 999);
                    if q_raw >= min_q && will_roll >= will {
                        declined_shot = true;
                        // Shot after all only if the chance is at least halfway to a good one.
                        if q_raw * 2 >= min_q + q_sure {
                            declined_frame = Some(shot_frame);
                        }
                        if !patient {
                            *patience_op = RESERVED_PATIENCE_ARM;
                        }
                    }
                    let q = if declined_shot { -1 } else { q_raw };
                    let better_mate = if lp.shot_reads_alternatives && q >= min_q {
                        better_placed_mate(state, side, ctrl_idx, q)
                    } else {
                        None
                    };
                    if let Some(mate_dir) = better_mate {
                        return vec_and_buttons_to_input(mate_dir, mate_dir, BTN_PASS);
                    }
                    if q >= min_q {
                        // The chance is taken: patience is over.
                        if state.shot_patience[side_idx] > 0 {
                            *patience_op = RESERVED_PATIENCE_END;
                        }
                        return shot_frame;
                    }
                    // A long shot: below the gate from 16-22 m, unpressured and facing goal with a clear
                    // line, a shooter tries his luck with a chance set by his Shooting, rolled once per
                    // half-second window (not per decision beat, so the level's decision cadence does not
                    // change it). FIFA's Chance Creation: Shooting "Normal": "a variety of long shots and
                    // short shots depending on the situation"; 31-48% of real shots come from outside the
                    // box, and a FIFA 10-12 CPU took almost none, the "CPU never shoots" failure mode
                    // (`research_notes/FIFA keeper recovery contact and flow/match_flow_and_shot_selection.md`).
                    let to_goal_dir = (Vec2::new(opp_goal_x, Fp::ZERO) - me.pos).normalize_or_zero();
                    let facing = Vec2::from_bam(me.facing_bam, Fp::ONE).dot(to_goal_dir);
                    if !declined_shot
                        && !patient
                        && q_raw < min_q
                        && dist_to_goal >= Fp::from_milli(LONG_SHOT_MIN_MM)
                        && dist_to_goal <= Fp::from_milli(LONG_SHOT_MAX_MM)
                        && nearest_opp_dist >= Fp::from_milli(LONG_SHOT_FREE_MM)
                        && facing >= Fp::from_milli(LONG_SHOT_FACING_MILLI)
                    {
                        let p_long = ((me.attributes.shooting as i64 - LONG_SHOT_BASE_SHOOTING) * LONG_SHOT_PM_PER_POINT)
                            .clamp(0, LONG_SHOT_MAX_PM);
                        let roll = (hash_noise(state.tick / 30, side_idx as u32 + 41, ctrl_idx as u32, 500) + 500).clamp(0, 999);
                        if roll < p_long {
                            return shot_frame;
                        }
                    }
                }
            }
        }

        // 2. Byline Cutback Pass & Wing Crossing Zone:
        //    When wide near the endline/box (`!good_shot_angle`), look FIRST for a crisp ground cutback to a central box teammate!
        let prog_x = me.pos.x.mul(Fp::from_int(attack_sign as i32));
        // Cut-back zone (absolute: the goal mouth it serves is the same in every format).
        let in_byline_cutback_zone = prog_x > half_len - Fp::from_milli(15_500)
            && me.pos.y.abs() > goal_half_w + Fp::from_milli(700);
        if on_decision_beat && in_byline_cutback_zone && sees_option(state, side, lp, me.attributes.vision(), 0, 1) {
            let mut best_cutback: Option<(Vec2, Fp)> = None;
            for (m_idx, mate) in state.players[side_idx].iter().enumerate().skip(1) {
                if m_idx == ctrl_idx || mate.sent_off {
                    continue;
                }
                let mate_dx_g = (opp_goal_x - mate.pos.x).abs();
                if mate_dx_g > Fp::from_milli(18_500)
                    || mate.pos.y.abs() > state.format.penalty_box_half_width()
                {
                    continue;
                }
                let d_mate = me.pos.dist(mate.pos);
                if d_mate < Fp::from_milli(2_400) || d_mate > Fp::from_milli(20_000) {
                    continue;
                }
                let mut opp_clr = Fp::from_milli(10_000);
                for opp in state.players[side.opponent().index()].iter().skip(1) {
                    if !opp.sent_off {
                        opp_clr = opp_clr.min(opp.pos.dist(mate.pos));
                    }
                }
                if opp_clr >= Fp::from_milli(2_100) {
                    let sc = opp_clr.mul(Fp::from_int(2)) - mate.pos.y.abs().mul(Fp::from_milli(350));
                    if best_cutback.is_none_or(|(_, bs)| sc > bs) {
                        let target_pt = mate.pos + mate.vel.scale(Fp::from_milli(180));
                        best_cutback = Some(((target_pt - me.pos).normalize_or_zero(), sc));
                    }
                }
            }
            if let Some((cb_dir, _)) = best_cutback {
                return vec_and_buttons_to_input(cb_dir, cb_dir, BTN_PASS);
            }
        }

        let in_wing_cross_zone = prog_x > half_len.mul(Fp::from_milli(440))
            && me.pos.y.abs() > state.format.penalty_box_half_width().mul(Fp::from_milli(700));
        if on_decision_beat && in_wing_cross_zone && sees_option(state, side, lp, me.attributes.vision(), 0, 2) {
            // Cross target and box runners: inside the penalty area, in penalty-area depths.
            let box_spot = Vec2::new(
                Fp::from_milli(attack_sign * (half_len.to_milli() - fmt.box_deep(9_600))),
                Fp::ZERO,
            );
            let mut has_box_runner = false;
            for (m_idx, mate) in state.players[side_idx].iter().enumerate().skip(1) {
                if m_idx != ctrl_idx
                    && !mate.sent_off
                    && (mate.pos.x - opp_goal_x).abs() <= Fp::from_milli(fmt.box_deep(20_000))
                    && mate.pos.y.abs() <= state.format.penalty_box_half_width()
                {
                    has_box_runner = true;
                    break;
                }
            }
            if has_box_runner {
                let cross_aim = (box_spot - me.pos).normalize_or_zero();
                return vec_and_buttons_to_input(cross_aim, cross_aim, BTN_LOB);
            }
        }

        let goal_drive = (goal_center - me.pos).normalize_or_zero();
        let drive_corridor = evade_stride(goal_drive);
        let free_space_ahead = measure_free_space_ahead(state, side, me.pos, drive_corridor);

        // 3. Time-To-Intercept (`TTI`) & Rush Offside-Aware Pass / Through-Ball / Switch Evaluation!
        if on_decision_beat {
            let in_own_half = prog_x < Fp::ZERO;
            let offside_zone_mm = crate::referee::RulesProfile::of(state).offside_zone_mm(&state.format);
            let onside_limit_proj = compute_onside_limit_x(state, side).to_milli() * attack_sign;
            // The opponents' last line: their deepest outfielder (with or without the offside law).
            let last_line_proj = state.players[side.opponent().index()]
                .iter()
                .skip(1)
                .filter(|o| !o.sent_off)
                .map(|o| o.pos.x.to_milli() * attack_sign)
                .max()
                .unwrap_or(i64::MAX / 4);
            let recent_passer_id = state
                .ball
                .assist_candidate
                .as_ref()
                .filter(|ac| ac.team == side && state.tick.saturating_sub(ac.completed_tick) < 95)
                .map(|ac| ac.passer_id.as_str());

            let tti_safety_ticks: i32 = lp.pass_safety_ticks;

            // (aim, score, button, receiver, progress part of the score, safe released-runner ball)
            let mut best_pass: Option<(Vec2, Fp, u16, usize, bool)> = None;
            // The safest square or backward ground pass (recycling a declined chance).
            let mut best_back: Option<(Vec2, i32, usize)> = None;
            // Committed runners (round 4): evaluated at their post-release look-ahead, so the pass
            // choice and the run commit together; selecting one releases him.
            let (run_roles, run_ends) = {
                let mems = state.ai_memory.borrow();
                (mems[side_idx].run_role.clone(), mems[side_idx].run_end.clone())
            };
            // Explicit through ball to a committed runner: safe by the runner's own control race
            // (he is moving at the release, the generic margin assumes a standing receiver), and
            // a killer ball when the carrier faces forward and is not tight-pressed.
            let runner_pass_ok = passer_ready_schmitt(state, side) && nearest_opp_dist >= Fp::from_milli(1_950);
            let opp_defs = opp_movers(state, side);

            for (m_idx, mate) in state.players[side_idx].iter().enumerate() {
                if m_idx == ctrl_idx || mate.sent_off {
                    continue;
                }
                let dist_feet = me.pos.dist(mate.pos);
                if m_idx == 0 {
                    if !in_own_half
                        || nearest_opp_dist > Fp::from_milli(1_850)
                        || dist_feet < Fp::from_milli(5_500)
                        || dist_feet > Fp::from_milli(22_000)
                    {
                        continue;
                    }
                } else if dist_feet < Fp::from_milli(2_600)
                    || dist_feet > Fp::from_milli(36_000)
                {
                    continue;
                }

                // Never pass to an offside teammate (past the rule book's offside zone line)!
                let mate_proj = mate.pos.x.to_milli() * attack_sign;
                let my_proj = me.pos.x.to_milli() * attack_sign;
                if state.rules.offsides_enabled
                    && m_idx != 0
                    && mate_proj > offside_zone_mm
                    && mate_proj > my_proj + 100
                    && mate_proj > onside_limit_proj + 100
                {
                    continue;
                }

                let feet_target = mate.pos + mate.vel.scale(Fp::from_milli(200));
                // Through-ball lead: an absolute distance into the runner's path.
                let lead_step = Fp::from_milli(5_200);
                let committed_end = matches!(run_roles.get(m_idx).copied(), Some(RUN_PENETRATE | RUN_CALLED))
                    .then(|| run_ends.get(m_idx).copied())
                    .flatten();
                let run_dir = if let Some(end) = committed_end {
                    (end - mate.pos).normalize_or_zero()
                } else if mate.vel.len() > Fp::from_milli(1_100) {
                    mate.vel.normalize_or_zero()
                } else {
                    Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO)
                };
                let raw_through = match committed_end {
                    Some(end) => runner_release_point(mate, end),
                    None => mate.pos + run_dir.scale(lead_step),
                };
                let through_in_bounds = raw_through.x.abs() < half_len - Fp::from_milli(2_600)
                    && raw_through.y.abs() < half_wid - Fp::from_milli(1_600);
                let through_onside = !state.rules.offsides_enabled
                    || mate_proj <= offside_zone_mm
                    || mate_proj <= my_proj + 100
                    || mate_proj <= onside_limit_proj + 100;
                // A through ball is played into space for a team-mate to run on to: only to one on a
                // committed run or already running forward (> THROUGH_RUNNER_MM_S toward goal). It
                // was offered to every team-mate, a standing one assumed to run forward, and as the
                // point 5.2 m ahead of him out-scored his feet, 46% of CPU passes went into empty
                // space ahead of players who were not running (5v5, 32 matches).
                // A committed run (the run arbiter's run in behind) qualifies as it stands; any other
                // forward mover only when the lead point is level with or beyond the opponents'
                // deepest outfielder. A forward run in front of the defence is served to feet.
                let forward_speed = mate.vel.x.mul(Fp::from_int(attack_sign as i32));
                let in_behind = raw_through.x.to_milli() * attack_sign >= last_line_proj - THROUGH_BEHIND_SLACK_MM;
                let running_in_behind = committed_end.is_some()
                    || (forward_speed > Fp::from_milli(THROUGH_RUNNER_MM_S) && in_behind);
                let can_try_through = m_idx != 0
                    && running_in_behind
                    && sees_option(state, side, lp, me.attributes.vision(), m_idx, 3)
                    && through_in_bounds
                    && through_onside
                    && run_dir.x.mul(Fp::from_int(attack_sign as i32)) > Fp::from_milli(350);

                for (is_through_cand, cand_pt) in [
                    (false, feet_target),
                    (true, raw_through),
                ] {
                    if is_through_cand && !can_try_through {
                        continue;
                    }
                    let lane_vec = cand_pt - me.pos;
                    let d_cand = lane_vec.len();
                    if d_cand < Fp::from_milli(2_500) {
                        continue;
                    }
                    let lane_dir = lane_vec.normalize_or_zero();
                    // The race against the interceptors at an average ball speed: the worst margin
                    // (opponent ticks minus ball ticks, along the lane and at the end point), the
                    // receiver's space, and an opponent standing in the lane at point-blank range.
                    let total_ball_ticks = ((d_cand.to_milli() * 60) / PASS_AVG_MM_S).max(4) as i32;
                    let race = || -> (i32, Fp, bool) {
                        let mate_arrive_ticks = estimate_ticks_to_point(mate, cand_pt) as i32;
                        let recv_ready_ticks = mate_arrive_ticks.max(total_ball_ticks);
                        let mut worst_margin_ticks: i32 = 99;
                        let mut receiver_space = Fp::from_milli(15_000);
                        let mut point_blank_blocked = false;
                        for (o_idx, opp) in state.players[side.opponent().index()].iter().enumerate() {
                            if opp.sent_off {
                                continue;
                            }
                            receiver_space = receiver_space.min(opp.pos.dist(cand_pt));
                            let opp_to_end = estimate_ticks_to_point(opp, cand_pt) as i32;
                            worst_margin_ticks = worst_margin_ticks.min(opp_to_end - recv_ready_ticks);
                            if o_idx != 0 {
                                let rel = opp.pos - me.pos;
                                let proj = rel.dot(lane_dir);
                                if proj > Fp::from_milli(150) && proj < d_cand - Fp::from_milli(400) {
                                    let perp_d = (rel - lane_dir.scale(proj)).len();
                                    if proj < Fp::from_milli(1_800) && perp_d < Fp::from_milli(1_050) {
                                        point_blank_blocked = true;
                                    }
                                    let closest_pt = me.pos + lane_dir.scale(proj);
                                    let ball_t_at_proj = ((proj.to_milli() * 60) / (PASS_AVG_MM_S + 2_400)).max(2) as i32;
                                    let opp_t_to_lane = estimate_ticks_to_point(opp, closest_pt) as i32;
                                    worst_margin_ticks = worst_margin_ticks.min(opp_t_to_lane - ball_t_at_proj);
                                }
                            }
                        }
                        (worst_margin_ticks, receiver_space, point_blank_blocked)
                    };
                    // FIFA 10-12 had one ground pass whose pace came from power and distance; the
                    // driven ground pass first appears in FIFA 16's controls, so the CPU plays none
                    // (`docs/passing-and-shooting.md`).
                    let (worst_margin_ticks, receiver_space, point_blank_blocked) = race();

                    // A low level misreads the interceptors' race (sees passes safer than they are).
                    let misread = hash_noise(state.tick / 8, side_idx as u32 * 13 + m_idx as u32, u32::from(is_through_cand), lp.pass_read_err_ticks as i64) as i32;
                    let req_safety = if is_through_cand {
                        tti_safety_ticks + 3
                    } else {
                        tti_safety_ticks
                    } - misread.abs();
                    let runner_cand = is_through_cand && m_idx != 0 && committed_end.is_some();
                    let runner_safe = runner_cand && !point_blank_blocked && {
                        let dir = (cand_pt - mate.pos).normalize_or_zero();
                        let runner = crate::space::Mover::new(mate.pos, dir.scale(RUN_FORECAST_SPEED));
                        let ball_t = Fp::from_ratio(i64::from(total_ball_ticks), 60);
                        crate::space::control(cand_pt, ball_t, &[runner], &opp_defs) > RUNNER_PASS_CONTROL_MIN
                    };
                    let ground_safe = if runner_cand {
                        runner_safe
                    } else {
                        !point_blank_blocked && worst_margin_ticks >= req_safety
                    };
                    // A lofted switch is played only to a receiver who will still be free when the
                    // ball comes down: no opponent reaches the landing point by the ball's arrival
                    // plus `LOB_FREE_TICKS`, and the receiver gets there in time (FIFA's CPU rarely
                    // lobs; "less linear attack - ex. lobbed through ball over the top" was a goal of
                    // the FIFA 14 Legendary slider sets). Without it, lofted switches from midfield
                    // under pressure were 23-29% of 11v11 passes and 3-12% of them arrived
                    // (`docs/passing-and-shooting.md`).
                    let lob_free = || {
                        let flight = (d_cand.to_milli() * 60 / LOB_FLIGHT_MM_S) as u32;
                        estimate_ticks_to_point(mate, cand_pt) <= flight
                            && state.players[side.opponent().index()].iter().all(|o| {
                                o.sent_off || estimate_ticks_to_point(o, cand_pt) > flight + LOB_FREE_TICKS
                            })
                    };
                    let can_loft_switch = !ground_safe
                        && !is_through_cand
                        // A committed runner is served on the ground into his run, not by a switch.
                        && committed_end.is_none()
                        && m_idx != 0
                        && sees_option(state, side, lp, me.attributes.vision(), m_idx, 4)
                        && d_cand >= Fp::from_milli(26_000)
                        && (cand_pt.y - me.pos.y).abs() >= Fp::from_milli(12_000)
                        && receiver_space >= Fp::from_milli(6_800)
                        && lob_free();

                    if !ground_safe && !can_loft_switch {
                        continue;
                    }

                    let forward_gain = (cand_pt.x - me.pos.x).mul(Fp::from_int(attack_sign as i32));
                    let mate_goal_dist = cand_pt.dist(goal_center);
                    let x_threat_gain = (dist_to_goal - mate_goal_dist).mul(Fp::from_milli(680));
                    let space_bonus = receiver_space.min(Fp::from_milli(7_500)).mul(Fp::from_milli(620));
                    let tti_weight: i64 = lp.pass_safety_weight;
                    let tti_bonus = Fp::from_milli((worst_margin_ticks.clamp(0, 24) as i64) * tti_weight);
                    let return_pen = if recent_passer_id == Some(mate.footballer_id.as_str())
                        && forward_gain < Fp::from_milli(3_000)
                    {
                        Fp::from_milli(4_200)
                    } else {
                        Fp::ZERO
                    };
                    let gk_pen = if m_idx == 0 {
                        Fp::from_milli(5_500)
                    } else {
                        Fp::ZERO
                    };
                    let through_bonus = if is_through_cand && forward_gain > Fp::from_milli(3_500) {
                        Fp::from_milli(1_900)
                    } else {
                        Fp::ZERO
                    };

                    let runner_bonus = if runner_safe && runner_pass_ok { RUNNER_KILLER_BONUS } else { Fp::ZERO };
                    // Progress: what the pass gains toward goal. The receiver's space and the race
                    // margin rank the options but are no reason to pass by themselves.
                    let score = forward_gain.mul(Fp::from_milli(880)) + x_threat_gain + through_bonus + runner_bonus
                        - return_pen
                        - gk_pen
                        + space_bonus
                        + tti_bonus;

                    let btn = if can_loft_switch {
                        BTN_LOB
                    } else if is_through_cand {
                        BTN_THROUGH
                    } else {
                        BTN_PASS
                    };

                    if best_pass.is_none_or(|(_, bs, _, _, _)| score > bs) {
                        best_pass = Some((lane_dir, score, btn, m_idx, runner_safe && runner_pass_ok));
                    }
                    if ground_safe
                        && !is_through_cand
                        && !can_loft_switch
                        && m_idx != 0
                        && forward_gain <= Fp::from_milli(1_500)
                        && best_back.is_none_or(|(_, bm, _)| worst_margin_ticks > bm)
                    {
                        best_back = Some((lane_dir, worst_margin_ticks, m_idx));
                    }
                }
            }
            if declined_shot {
                if let Some((back_dir, _, _)) = best_back {
                    return vec_and_buttons_to_input(back_dir, back_dir, BTN_PASS);
                }
            }

            let tight_pressure = nearest_opp_dist < Fp::from_milli(1_950);
            let moderate_pressure = nearest_opp_dist < Fp::from_milli(3_300);
            let open_carry_lane =
                free_space_ahead >= Fp::from_milli(7_400) && nearest_opp_dist >= Fp::from_milli(3_400);

            // The control touch (`control_touch_ticks`): a carrier takes the ball into his stride
            // before the next pass. Only a closing opponent or a released runner's through ball is
            // played first time.
            let settled = state.ball.owner_ticks >= control_touch_ticks(&me.attributes);
            if let Some((aim_dir, score, btn, target_idx, runner_ball)) = best_pass {
                let killer_ball = (settled || runner_ball)
                    && score > Fp::from_milli(if open_carry_lane { 8_200 } else { 4_600 });
                // Pressure alone does not play it first time: he takes his touch (away from the
                // man, section 4) unless a tackle is about to land, an opponent one step plus a
                // boot's reach away (`STAND_TACKLE_BOOT_REACH_MM`).
                let imminent = nearest_opp_dist < Fp::from_milli(FIRST_TIME_TACKLE_MM);
                let pressured_progression =
                    moderate_pressure && (settled || imminent) && score > Fp::from_milli(2_200);
                // A chance kept in hand (declined, or pressed below the gate) is recycled first.
                let safe_recycle = ((tight_pressure && (settled || imminent)) || declined_shot || declined_frame.is_some())
                    && score > Fp::from_milli(-1_800);
                if killer_ball || pressured_progression || safe_recycle {
                    if matches!(run_roles.get(target_idx).copied(), Some(RUN_PENETRATE | RUN_CALLED)) {
                        // The decision that selects a committed runner releases him.
                        let mut mems = state.ai_memory.borrow_mut();
                        mems[side_idx].run_release = target_idx as u8;
                        mems[side_idx].run_release_tick = state.tick.wrapping_add(1);
                    }
                    return vec_and_buttons_to_input(aim_dir, aim_dir, btn);
                }
            }

            // A declined chance (or a pressed below-gate one, "use it or lose it") that no pass
            // recycles, with an opponent closing in: shoot rather than dribble into him and lose
            // it. With space the carrier goes on, and a good chance (about 12-13 m out) is always
            // taken, so he never carries it into the six-yard box.
            if let Some(f) = declined_frame {
                if nearest_opp_dist < Fp::from_milli(declined_press_mm) {
                    *patience_op = RESERVED_PATIENCE_END;
                    return f;
                }
            }

            // Deep defensive-third safety clearance ONLY when heavily swarmed with zero safe pass outlets!
            // Deep in our own half: 55 % of the half-length from halfway, on any pitch.
            let clear_line = -half_len.mul(Fp::from_milli(550));
            if prog_x < clear_line && nearest_opp_dist < Fp::from_milli(1_550) {
                let clear_y = if me.pos.y >= Fp::ZERO {
                    Fp::from_milli(380)
                } else {
                    Fp::from_milli(-380)
                };
                let clear_aim =
                    Vec2::new(Fp::from_int(attack_sign as i32), clear_y).normalize_or_zero();
                return vec_and_buttons_to_input(clear_aim, clear_aim, BTN_LOB);
            }
        }

        // 4. Progressive 360° Ball Carrying (single unchained skill feint when `skill_chain_count == 0`, zero double-roulette spam!)
        let try_skill = lp.driven_and_skills
            && me.skill_chain_count == 0
            && me.attributes.dribbling >= 82
            && nearest_opp_dist >= Fp::from_milli(1_300)
            && nearest_opp_dist <= Fp::from_milli(1_900)
            && nearest_opp_vec.normalize_or_zero().dot(goal_drive) > Fp::from_milli(580)
            && cadence_tick.is_multiple_of(43);
        let sprint_carry = free_space_ahead >= Fp::from_milli(lp.sprint_carry_space_mm)
            && nearest_opp_dist > Fp::from_milli(lp.sprint_carry_clear_mm);
        let btns = if try_skill {
            BTN_SKILL
        } else if sprint_carry {
            BTN_SPRINT
        } else {
            0
        };
        return vec_and_buttons_to_input(drive_corridor, Vec2::ZERO, btns);
    }

    // --- OFF-BALL CPU PLAYER ---
    // The virtual user decides for its controlled player the way a person does, reading the team
    // plan, which never plans for him (either side, `update_team_plan` 3b): he chases a loose ball
    // when he counts as the chaser, and closes the carrier unless an AI teammate is committed as
    // the presser; otherwise he follows his tactical slot like the AI teammates (no third engager).
    update_team_plan(state, side);
    let plan_presser = state.ai_memory.borrow()[side_idx].presser;
    let opp_owns_ball = state.ball.owner.is_some_and(|(os, _)| os != side);
    let engage = match state.ball.owner {
        None => elected_chaser(state, side) == Some(ctrl_idx) && user_chase_contestable(state, side, ctrl_idx),
        Some((os, _)) if os == side => false,
        Some(_) => plan_presser == AI_NONE,
    };
    // With an AI teammate committed on the carrier, the virtual user stands off goal-side of him as
    // the cover, as a person drops off when a teammate presses (the plan reads him there and elects
    // no AI cover; `update_team_plan` 4).
    let covering = opp_owns_ball && plan_presser != AI_NONE && state.teammate_contain_idx[side_idx] != Some(ctrl_idx);
    let (move_dir, mut buttons) = if engage {
        cpu_engage_move(state, side, difficulty, me, ctrl_idx, own_goal_x)
    } else if covering {
        let ctx = ShapeCtx::new(state, side);
        let pt = cover_point(&ctx, state.ball.pos.xy(), state.players[side_idx][plan_presser as usize].pos);
        let to = pt - me.pos;
        let d = to.len();
        let mv = if d > Fp::from_milli(900) {
            to.normalize_or_zero()
        } else if d <= Fp::from_milli(150) {
            Vec2::ZERO
        } else {
            to.normalize_or_zero().scale(d.div(Fp::from_milli(900)))
        };
        (mv, if d > Fp::from_milli(4_000) { BTN_SPRINT } else { 0 })
    } else {
        let intent = outfield_shape_intent(state, side, ctrl_idx);
        let mut b = 0_u16;
        if intent.sprint {
            b |= BTN_SPRINT;
        }
        if intent.jockey && opp_owns_ball {
            b |= BTN_JOCKEY;
        }
        (intent.move_dir, b)
    };
    let my_dist = me.pos.dist(state.ball.pos.xy());
    // Teammate Contain (defending intelligence): the virtual user closes the carrier down with a
    // second man while its controlled player engages him in the danger zone, as a good user does
    // ("Secondary contain should be used when you're reading the play with your selected defender
    // and you want to close your opponent down with the second man ... more when the opponent is
    // in my final third", FIFA 12 pro tips; the FC 26 CPU AI "will know better when and how to
    // defend, press the player, stay back, or use double contain"). The level sets how far from
    // goal it starts (`teammate_contain_zone_pm`); the sim picks the mate and never pulls a back
    // liner off a runner he owns, and the mate's contain stamina limits how long it can be held.
    // The zone is a fraction of the half-length from our goal line (World Class: our third,
    // Legendary: our half), so it scales with the pitch by itself.
    let contain_zone_pm = lp.teammate_contain_zone_pm;
    if engage
        && opp_owns_ball
        && contain_zone_pm > 0
        && (state.ball.pos.x - own_goal_x).abs() < half_len.mul(Fp::from_milli(contain_zone_pm))
    {
        buttons |= crate::input::BTN_TEAMMATE_CONTAIN;
    }

    // Tackle timing: difficulty sets the base cadence/reach, the defender's `tackling` sets how
    // often he commits (confident tacklers pick the moment sooner) and how rash he is (a low
    // tackler also lunges at a carrier who is turned away from him).
    let (base_cadence, base_reach_mm): (i64, i64) = (lp.tackle_cadence, lp.tackle_reach_mm);
    let tackle_conf = player_style(me).tackle_confidence;
    let tackle_cadence = (base_cadence * (1_400 - tackle_conf) / 540).clamp(6, 48) as u32;
    let tackle_reach_mm = base_reach_mm + (tackle_conf - 860) / 5;
    let rash_pm = 480 + (600 - tackle_conf).max(0);
    if let Some((o_side, o_idx)) = state.ball.owner {
        if o_side != side && state.ball.possession_grace_ticks == 0 {
            let carrier = &state.players[o_side.index()][o_idx];
            let c_fwd = Vec2::from_bam(carrier.facing_bam, Fp::ONE);
            let def_to_c = (carrier.pos - me.pos).normalize_or_zero();
            let front_or_side = def_to_c.dot(c_fwd) < Fp::from_milli(rash_pm);
            // Tackle timing (defending intelligence): a reading defender commits when the ball,
            // a few ticks ahead, will sit at his boot and he faces it ("at the first sign of a bad
            // touch ... move in for the ball", FIFA 11 manual; teammate contain tackles "only ...
            // when the opportunity is right", FIFA 12 manual); a low level lunges at the man on a
            // timer instead.
            let timed = lp.tackle_window_mm > 0 && {
                let boot = me.pos + Vec2::from_bam(me.facing_bam, Fp::ONE).scale(Fp::from_milli(550));
                let ball_soon = predict_ball_xy_at_ticks(state, 4);
                let faces = Vec2::from_bam(me.facing_bam, Fp::ONE).dot((ball_soon - me.pos).normalize_or_zero())
                    >= Fp::from_milli(500);
                faces && boot.dist(ball_soon) <= Fp::from_milli(lp.tackle_window_mm)
            };
            let lunge = my_dist <= Fp::from_milli(tackle_reach_mm) && cadence_tick.is_multiple_of(tackle_cadence);
            if front_or_side && (timed || lunge) {
                buttons |= BTN_TACKLE;
            }
        }
    }

    vec_and_buttons_to_input(move_dir, Vec2::ZERO, buttons)
}

/// The CPU-controlled player's own chase / contain movement (he is the elected chaser or the
/// committed presser): arrive at the goal-side contain point, sprint/jockey with hysteresis.
fn cpu_engage_move(
    state: &MatchState,
    side: TeamSide,
    difficulty: CpuDifficulty,
    me: &PlayerState,
    ctrl_idx: usize,
    own_goal_x: Fp,
) -> (Vec2, u16) {
    let ball_xy = state.ball.pos.xy();
    let my_dist = me.pos.dist(ball_xy);
    // Our pass in flight to him: the receive rule (`receive_point`), as for every receiver.
    if state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == side && pf.intended_receiver_idx == ctrl_idx) {
        let (recv_pt, how) = receive_point(state, side, ctrl_idx);
        if how != Receive::Contested {
            let (mv, sprint) = receive_move(me, recv_pt, how);
            return (mv, if sprint { BTN_SPRINT } else { 0 });
        }
    }
    let (mut my_intercept, _) = best_ball_intercept_for_player(state, side, ctrl_idx);
    if state.ball.owner.is_none() {
        // Continuous chase target (no waypoint snapping); attack the ball itself once on top of it.
        my_intercept = if my_dist <= Fp::from_milli(1_500) && state.ball.pos.z <= Fp::from_milli(900) {
            predict_ball_xy_at_ticks(state, 3)
        } else {
            smooth_ball_intercept(me, &sample_ball_3d_waypoints(state))
        };
    }

    // A carrier standing on the ball (slower than `STILL_CARRIER_MM_S`, not a keeper holding it):
    // contain is for a dribbler, so the defender steps in goal-side to the ball, without jockey or
    // contain held, and the tackle timing below takes it off him. FIFA's CPU dispossesses a user who
    // stands still on the ball; holding the contain distance against him (1.55 m off the ball, out
    // of tackle reach) stood the two of them off for a whole match.
    let still_carrier = state.ball.owner.is_some_and(|(o_side, o_idx)| {
        o_side != side
            && !(o_idx == 0 && state.ball.gk_hold_ticks > 0)
            && state.players[o_side.index()][o_idx].vel.len() < Fp::from_milli(STILL_CARRIER_MM_S)
    }) && my_dist <= Fp::from_milli(level_profile(difficulty).sprint_close_mm);
    let goal_side_pt = if state.ball.owner.is_some() {
        let hold_dist = Fp::from_milli(if still_carrier { STILL_CARRIER_STEP_MM } else { level_profile(difficulty).contain_mm });
        let to_own_goal = (Vec2::new(own_goal_x, Fp::ZERO) - my_intercept)
            .normalize_or_zero()
            .scale(hold_dist);
        my_intercept + to_own_goal
    } else {
        my_intercept
    };

    // Arrive at the contain point instead of bang-bang stepping across it every tick.
    let to_pt = goal_side_pt - me.pos;
    let d_pt = to_pt.len();
    // A loose ball on top of him (the near zone where he attacks the ball itself) and inside his
    // turning circle: brake and turn onto it (`loose_ball_inside_turn`).
    let arrive_brake = state.ball.owner.is_none()
        && my_dist <= Fp::from_milli(CHASE_NEAR_ENTER_MM)
        && state.ball.pos.z <= Fp::from_milli(900)
        && loose_ball_inside_turn(me, goal_side_pt);
    let move_dir = if arrive_brake {
        to_pt.normalize_or_zero().scale(Fp::from_milli(ARRIVE_BRAKE_THROTTLE_PM))
    } else if state.ball.owner.is_none() || d_pt > Fp::from_milli(900) {
        to_pt.normalize_or_zero()
    } else if d_pt <= Fp::from_milli(120) {
        Vec2::ZERO
    } else {
        to_pt.normalize_or_zero().scale(d_pt.div(Fp::from_milli(900)))
    };
    let mut buttons = 0_u16;
    let sprint_close_dist = Fp::from_milli(level_profile(difficulty).sprint_close_mm);
    // Sprint/jockey hysteresis: a player already at sprint speed keeps sprinting until well inside.
    let at_sprint_speed = me.vel.len() > Fp::from_milli(6_000);
    // Jockeying is how a defender who is between the ball and his goal holds the attacker up; one
    // who is still behind or level with the carrier keeps sprinting to get in front of him first.
    // Jockeying from behind matched the carrier's pace at his shoulder, out of tackle angle, and
    // escorted him 27 m to the box while no one else engaged (the plan leaves the carrier to the
    // engaged player).
    let to_goal = (Vec2::new(own_goal_x, Fp::ZERO) - ball_xy).normalize_or_zero();
    let goal_side = (me.pos - ball_xy).dot(to_goal) > Fp::from_milli(JOCKEY_GOAL_SIDE_MM);
    if arrive_brake {
        // No sprint and no jockey: a plain run at the braking throttle.
    } else if my_dist > sprint_close_dist
        || state.ball.owner.is_none()
        || (at_sprint_speed && my_dist > sprint_close_dist.mul(Fp::from_milli(700)))
        || (!goal_side && !still_carrier)
    {
        buttons |= BTN_SPRINT;
    } else if !still_carrier {
        buttons |= BTN_JOCKEY | BTN_CONTAIN;
    }
    (move_dir, buttons)
}

/// A defender at least this far (mm) on his own goal's side of the ball counts as goal-side and
/// may jockey (`cpu_engage_move`).
const JOCKEY_GOAL_SIDE_MM: i64 = 300;
/// A carrier slower than this (mm/s) is standing on the ball (`cpu_engage_move`).
const STILL_CARRIER_MM_S: i64 = 800;
/// The CPU's presser steps in to this far goal-side of a standing carrier's ball (mm): his boot
/// (0.55 m ahead of him) is then at the ball, inside every level's tackle window and reach.
const STILL_CARRIER_STEP_MM: i64 = 550;

/// An AI teammate's challenge on the carrier in his own third (defending intelligence). FIFA 12's
/// Teammate Contain mate "will only launch a tackle when the opportunity is right" (FIFA 12 PC
/// manual), and the FIFA 11 manual's defender moves in "at the first sign of a bad touch". Only
/// an engager already on the carrier may challenge, the plan's committed presser or the Teammate
/// Contain mate, so the engager cap (one presser plus at most one contain man) is untouched; only
/// while the ball is within a third of the pitch length of his own goal line; and only on the
/// reading the virtual user's own defender uses: the ball, four ticks ahead, will sit within the
/// level's `tackle_window_mm` of his boot while he faces it, and he is not behind the carrier
/// (the same confidence-scaled cone). The level is the side's AI level (`side_ai_level`: the CPU
/// side's level, Professional for a human side's AI teammates), so the rule is the same body rule
/// on both sides and in every format. Returns the lunge direction (toward the ball four ticks
/// ahead); the sim starts the same standing tackle a pressed Tackle button starts, resolved and
/// refereed by the same contact model as every other tackle.
pub fn ai_teammate_challenge(state: &MatchState, side: TeamSide, idx: usize) -> Option<Vec2> {
    if idx == 0 || !matches!(state.phase, MatchPhase::OpenPlay) {
        return None;
    }
    let (o_side, o_idx) = state.ball.owner?;
    if o_side == side
        || state.ball.possession_grace_ticks > 0
        || (o_idx == 0 && state.ball.gk_hold_ticks > 0)
        || state.ball.pos.z > Fp::from_milli(520)
    {
        return None;
    }
    let lp = level_profile(side_ai_level(state, side));
    if lp.tackle_window_mm <= 0 {
        return None;
    }
    let engager = state.teammate_contain_idx[side.index()] == Some(idx)
        || state
            .ai_memory
            .try_borrow()
            .is_ok_and(|m| plan_idx(m[side.index()].presser) == Some(idx));
    if !engager {
        return None;
    }
    let me = state.players[side.index()].get(idx)?;
    if me.sent_off || me.z > Fp::ZERO || !me.can_control_ball() || !matches!(me.action, PlayerActionState::Normal) {
        return None;
    }
    // Own third: a third of the pitch length from the goal line, on any pitch.
    let half_len = state.format.half_length();
    let own_goal_x = Fp::from_milli(-side.attack_sign(state.second_half_swapped()) * half_len.to_milli());
    if (state.ball.pos.x - own_goal_x).abs() > half_len.mul(Fp::from_milli(667)) {
        return None;
    }
    let carrier = state.players[o_side.index()].get(o_idx)?;
    let rash_pm = 480 + (600 - player_style(me).tackle_confidence).max(0);
    let def_to_c = (carrier.pos - me.pos).normalize_or_zero();
    if def_to_c.dot(Vec2::from_bam(carrier.facing_bam, Fp::ONE)) >= Fp::from_milli(rash_pm) {
        return None;
    }
    let fwd = Vec2::from_bam(me.facing_bam, Fp::ONE);
    let ball_soon = predict_ball_xy_at_ticks(state, 4);
    let to_ball = (ball_soon - me.pos).normalize_or_zero();
    let boot = me.pos + fwd.scale(Fp::from_milli(550));
    (fwd.dot(to_ball) >= Fp::from_milli(500) && boot.dist(ball_soon) <= Fp::from_milli(lp.tackle_window_mm))
        .then_some(to_ball)
}

pub fn world_anchor_for_player(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
    forward_shift_norm: Fp,
) -> Vec2 {
    let (ax_pm, ay_pm) = state.players[side.index()][idx].base_anchor_permille;
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let half_len = state.format.half_length();
    let half_wid = state.format.half_width();

    let norm_x = (Fp::from_milli(ax_pm) + forward_shift_norm)
        .clamp(Fp::from_milli(-950), Fp::from_milli(880));
    let norm_y = Fp::from_milli(ay_pm);

    let world_x = norm_x
        .mul(half_len)
        .mul(Fp::from_int(attack_sign as i32));
    let world_y = norm_y
        .mul(half_wid)
        .mul(Fp::from_int(attack_sign as i32));
    Vec2::new(world_x, world_y)
}

pub(crate) fn compute_onside_limit_x(state: &MatchState, attacking_side: TeamSide) -> Fp {
    let attack_sign = attacking_side.attack_sign(state.second_half_swapped());
    let half_len = state.format.half_length();
    if !state.rules.offsides_enabled {
        return Fp::from_milli(attack_sign * (half_len.to_milli() - 1_800));
    }
    let min_offside_zone = crate::referee::RulesProfile::of(state).offside_zone_mm(&state.format);
    let opp_side = attacking_side.opponent();
    // Only the two deepest defenders matter. Equal positions count twice.
    let (mut last, mut second_last_mm) = (i64::MIN, i64::MIN);
    for player in state.players[opp_side.index()].iter().filter(|p| !p.sent_off) {
        let projected = player.pos.x.to_milli() * attack_sign;
        second_last_mm = second_last_mm.max(last.min(projected));
        last = last.max(projected);
    }
    if second_last_mm == i64::MIN {
        second_last_mm = half_len.to_milli();
    }
    let ball_proj_mm = state.ball.pos.x.to_milli() * attack_sign;
    let line_mm = second_last_mm.max(ball_proj_mm).max(min_offside_zone) - 350;
    Fp::from_milli(attack_sign * line_mm)
}

fn vec_and_buttons_to_input(mv: Vec2, aim: Vec2, buttons: u16) -> InputFrame {
    let to_axis = |v: Fp| -> i8 {
        ((v.to_milli() * 127) / 1000).clamp(-127, 127) as i8
    };
    InputFrame {
        move_x: to_axis(mv.x),
        move_y: to_axis(mv.y),
        aim_x: to_axis(aim.x),
        aim_y: to_axis(aim.y),
        buttons,
        reserved: 0,
    }
}

// =================================================================================================
// Phase-aware team shape, role behaviours, committed assignments and attribute-driven style.
// See `docs/team-shape-ai.md` for the shapes, derivations and constants.
// =================================================================================================

use crate::config::{formation_shape, ShapeSlot, SlotRole};
use crate::state::{
    TeamAiMemory, AI_NONE, AI_PHASE_ATTACK, AI_PHASE_COUNTER_ATTACK, AI_PHASE_COUNTER_PRESS,
    AI_PHASE_DEFEND, AI_PHASE_RETREAT,
};

const FLAG_SPRINT: u8 = 1;
/// Defensive line moves 0.55 m per metre of ball progress (block slides, does not lurch).
const DEF_LINE_RATE_PM: i64 = 550;
/// Rest-defence line moves 0.6 m per metre of ball progress when attacking.
const ATT_LINE_RATE_PM: i64 = 600;
const FLAG_JOCKEY: u8 = 2;

/// Team playing style derived from squad attributes and the formation name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamStyle {
    /// Higher rest-defence line, widest attacking shape, medium counter-press.
    Possession,
    /// Highest defensive block, most compact, longest counter-press.
    Press,
    /// Deepest block, quick retreat on loss, long forward-run window after a regain.
    Counter,
}

/// Per-player behavioural style (`0..=1000` each) derived from attributes and current stamina.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerStyle {
    /// `positioning`: how precisely and how early the player reaches his anchor; line judgement.
    pub discipline: i64,
    /// `tackling + strength - 2 * positioning`: aggressive presser (high) vs disciplined holder (low).
    pub aggression: i64,
    /// `pace + acceleration`: quality of recovery runs.
    pub recovery: i64,
    /// `stamina` attribute scaled by current stamina: pressing intensity, decays during a match.
    pub work_rate: i64,
    /// `tackling` (+ a little `positioning`): tackle timing confidence.
    pub tackle_confidence: i64,
    /// FIFA 11 defensive work rate on `0..=100` (`PlayerAttributes::work_rates`): whether the
    /// player is threatened on a turnover, how long he bursts and how deep his defensive slot sits.
    pub def_work_rate: i64,
}

pub fn player_style(p: &PlayerState) -> PlayerStyle {
    let a = p.attributes;
    let pos = a.positioning as i64;
    PlayerStyle {
        discipline: (pos * 10).clamp(0, 1_000),
        aggression: (500 + (a.tackling as i64 + a.strength as i64 - 2 * pos) * 12).clamp(0, 1_000),
        recovery: ((a.pace as i64 + a.acceleration as i64) * 5).clamp(0, 1_000),
        work_rate: ((a.stamina as i64 * 10) * (300 + (p.stamina_permille as i64) * 7 / 10) / 1_000)
            .clamp(0, 1_000),
        tackle_confidence: (a.tackling as i64 * 8 + pos * 2).clamp(0, 1_000),
        def_work_rate: a.work_rates(p.role).1 as i64,
    }
}

// -------------------------------------------------------------------------------------------------
// Round 4, area T: transition urgency, work-rate recovery runs and off-ball defending
// (`docs/transition-and-defending.md`; parameters from `docs/05-fifa-pes-off-ball-teammate-
// intelligence.md` Work areas 2 and 4, evidence label in each comment).
// -------------------------------------------------------------------------------------------------

/// Defensive work-rate bands on the 0..100 scale: Low <= 37 < Medium < 63 <= High (FIFA's Low 25 /
/// Medium 50 / High 75 centres) [official FIFA 11 attribute; band edges estimate].
const DWR_LOW_MAX: i64 = 37;
const DWR_HIGH_MIN: i64 = 63;
/// Superiority radius around the ball for the counter-press decision: 10 m with ten outfielders a
/// side on 105 x 68 m, scaled by the space per outfielder (`MatchFormat::spacing`) [peer-reviewed
/// Bauer & Anzer 2021].
const CP_SUPERIORITY_MM: i64 = 10_000;
/// Own outfielders behind the ball needed to counter-press: four in ten [peer-reviewed], i.e.
/// `ceil(0.4 x outfield)` (4 of 10 in 11v11, 2 of 4 in Rush).
fn cp_behind_min(fmt: &crate::config::MatchFormat) -> i64 {
    (4 * fmt.outfield_per_side() + 9) / 10
}
/// Counter-press window 180 ticks x style (Press 1.2 / Possession 1.0 / Counter 0.6) x work rate,
/// floor 90. The report's 300 / floor 180 [peer-reviewed 5 s; official FIFA 19 7 s] was measured
/// worse here (11v11, 16 seeds, stamina fixed: behind-ball at 3 s / 6 s -2 pt, line_x_std +0.6 m):
/// the compressed counter-press block keeps non-pressers high for too long [sim-calibrated].
const CP_WINDOW_TICKS: i64 = 180;
const CP_WINDOW_FLOOR: i64 = 90;
/// Team work rate that maps to a 1.0 window factor (typical full-stamina squad) [estimate].
const CP_WORK_REF: i64 = 750;
/// A pass longer than this beats the counter-press and ends it (16 m) [peer-reviewed].
const CP_BEATEN_PASS_MM: i64 = 16_000;
/// RETREAT (the 4.5 m deeper block) hands over to DEFEND after 75 ticks. The report's "until shape,
/// cap 540-600 ticks" [peer-reviewed 9-10 s] kept the deeper block for most of the defending time
/// and was measured worse (line_x_std 6.72 vs 6.12 m, 11v11, 16 seeds); the recovery runs carry the
/// re-forming instead [sim-calibrated].
const RETREAT_TICKS: u16 = 75;
/// Stamina drain multiplier on pressing engagers while counter-pressing: x2.5 [official FIFA 21 2.2-3].
const PRESS_DRAIN_PM: i64 = 2_500;
/// Recovery trigger: the player is ahead of the ball and more than 30 ticks from his target
/// (replaces `2.5 m + recovery x 2.5 mm`) [estimate 30-45; audit].
const RECOVERY_TRIGGER_TICKS: u32 = 30;
/// ... or, whatever the distance, when the ball travels toward our goal faster than 2.5 m/s (a
/// counter: the deficit only grows); then also players not yet 3 m goal-side latch. Measured on
/// 11v11 (16 seeds): 4 m/s -> 2.5 m/s and the goal-side latch moved behind-ball at 3 s 67.5 -> 70.4%
/// and forwards staying high 1.68 -> 1.51 [estimate, sim-calibrated].
const COUNTER_BALL_MM_S: i64 = 2_500;
/// Recovery sprint ends 3 m goal-side of the ball [peer-reviewed shape]; ending it level with the
/// ball left forwards hovering across it as the counter moved on, so forwards use 3 m too [estimate].
const RECOVERY_EXIT_MM: i64 = 3_000;
/// Loose-ball stand-off for latched recovery runners within 25 m of the ball (the exclusivity
/// test's behavioural-chaser radius): jog at most 4.3 m/s, under its 4.5 m/s floor [estimate].
const LOOSE_STANDOFF_MM: i64 = 25_000;
const LOOSE_STANDOFF_MM_S: i64 = 4_300;
/// ... and only for a plausible second chaser: intercept within 40 ticks of the elected chaser.
const LOOSE_STANDOFF_TICKS: u32 = 40;
/// Recovery burst caps (ticks) by defensive work rate: Low 210 / Medium 240 / High 240, inside the
/// 180-240 (3-4 s, ~26 m) range [peer-reviewed Ju et al. 2023]; the low end left Low-DWR forwards
/// short of the ball [sim-calibrated].
const BURST_CAP_TICKS: [u16; 3] = [210, 240, 240];
/// After a capped burst a player still ahead of the ball may start a new one after 45 ticks in the
/// high-speed band (repeated-sprint bouts) [estimate].
const BURST_REST_TICKS: u16 = 45;
/// A Low-work-rate player is threatened only within this distance ahead of the ball [estimate].
const LOW_DWR_REACH_MM: i64 = 40_000;
/// High-speed band ceiling 7 m/s (5.5-7 m/s band) [peer-reviewed speed band].
const HIGH_BAND_MM_S: i64 = 7_000;
/// High-intensity running threshold 5.5 m/s (19.8 km/h) and the 60 s window of the fatigue
/// integrator; above the peak the burst cap is multiplied by 0.65 and the band by 0.8
/// [peer-reviewed Ju et al. 2022, 20-53% post-peak drop]. The peak is 300 m, not the real-football
/// ~70 m: sim outfielders run 2-4x more at high intensity (measured 100-290 m in 11v11, round 4),
/// so 70 m (or 200 m) would mark most players as fatigued all match [estimate, sim-calibrated].
const HI_SPEED_MM_S: i64 = 5_500;
const HI_WINDOW_TICKS: u32 = 3_600;
const HI_PEAK_MM: u32 = 300_000;
const FATIGUE_PM: i64 = 650;
const FATIGUE_BAND_PM: i64 = 800;
/// Arrive profile `v = 0.75 * sqrt(stop_x2 * d)`: twice the assumed stopping deceleration (m/s^2)
/// for urgent movers (presser, chaser, cover, runners) and for routine repositioning.
const ARRIVE_STOP_X2: i32 = 18;
const ROUTINE_ARRIVE_STOP_X2: i32 = 10;
/// Re-target deadband of the rest-offence outlet (mm, reference pitch; `MatchFormat::along`): half
/// his 6 m outlet distance [estimate].
const OUTLET_DEADBAND_MM: i64 = 3_000;
/// Forward holding line goal-side of the ball by work rate: Low 8 m / Medium 10 m / High 12 m on
/// the reference pitch (`MatchFormat::along`), and the shallowest block depth (permille of the
/// block) each may drop to:
/// Low 400 / Medium 300 / High 150 [community FIFA 23 zones; line about 10 m estimate; 11v11 depths
/// deepened from 4/7/10 m after the stamina fix, 16 seeds: forwards staying high 1.80 -> 1.68].
const FWD_HOLD_MM: [i64; 3] = [8_000, 10_000, 12_000];
const FWD_FLOOR_PM: [i64; 3] = [400, 300, 150];
/// Presser lateral shift toward the most dangerous lane (cover shadow): 0.75 m [estimate 0.5-1 m].
const SHADOW_SHIFT_MM: i64 = 750;
/// Zonal holders block the best lane when within 12 m of the ball, on a leash from the slot
/// (3 m at Professional; `LevelProfile::lane_block_leash_mm`) [official eFootball two-tier rule;
/// distances estimate].
const LANE_BLOCK_BALL_MM: i64 = 12_000;
/// Marking zone around a defender's formation slot (mm, reference pitch; `MatchFormat::pitch_scaled`;
/// was 7 m in 5v5) [estimate].
const MARK_ZONE_MM: i64 = 9_000;
/// Mark arbiter: incumbent bonus 3 m, dwell 24 ticks [official FIFA 14; values estimate 20-28].
const MARK_INCUMBENT_MM: i64 = 3_000;
const MARK_DWELL_TICKS: u16 = 24;
/// Runner handover (Konami US8597094): cover within La = 3 m of the runner-to-goal line; intercept
/// line only when the carrier faces the marked man within theta_a = 25 deg (cos = 0.906)
/// [patent; La, theta_a estimate].
const COVER_LA_MM: i64 = 3_000;
const COS_THETA_A_PM: i64 = 906;
/// A runner in behind is tracked up to this distance from his marker [estimate].
const RUNNER_TRACK_MM: i64 = 15_000;
/// Shared line: back-liners lag-track one team value at 120 permille per tick [estimate].
const LINE_LAG_PM: i64 = 120;
/// Presser zone handover: released beyond 12 m lateral from his slot or 8 m beyond his line
/// [official FIFA 12 Barca rule; width estimate].
const ZONE_HANDOVER_LAT_MM: i64 = 12_000;
const ZONE_HANDOVER_DEPTH_MM: i64 = 8_000;
const ZONE_HANDOVER_HYST_MM: i64 = 2_000;
/// Press triggers [official FIFA 19 "pressure on heavy touch"]: ball more than 1.6 m off the
/// carrier (heavy touch), carrier facing his own goal, carrier within 5 m of the touchline; the
/// trigger holds 45 ticks [radius and hold estimate].
const HEAVY_TOUCH_MM: i64 = 1_600;
const TOUCHLINE_TRAP_MM: i64 = 5_000;
const PRESS_TRIGGER_HOLD: u16 = 45;
/// Second man: shadow 3.5 m behind-side of the presser, never inside 3 m of the carrier
/// [official FIFA 12 "cover off"; distance estimate 3-4 m].
const SECOND_MAN_MM: i64 = 3_500;
/// Non-engagers keep at least this gap from the carrier so at most two players engage (2.5 m is
/// the engager radius of `coord.engagers3`) [audit; estimate].
const NON_ENGAGER_GAP_MM: i64 = 2_900;
/// The engager radius around the carrier (`coord.engagers3`): at most two players inside it.
const ENGAGER_RADIUS_MM: i64 = 2_500;

/// `Some(idx)` for a plan index field that names an outfielder (`AI_NONE` and `0` mean none).
#[inline]
const fn plan_idx(v: u8) -> Option<usize> {
    if v == AI_NONE || v == 0 { None } else { Some(v as usize) }
}

/// Work-rate band: 0 Low, 1 Medium, 2 High.
#[inline]
const fn dwr_band(dwr: i64) -> usize {
    if dwr <= DWR_LOW_MAX {
        0
    } else if dwr >= DWR_HIGH_MIN {
        2
    } else {
        1
    }
}

/// How a front-line slot (striker, pivo, winger) sits in the defensive block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrontMode {
    /// Not a front slot, or attacking: the slot as the block places it.
    Plain,
    /// The rest offence: outlet up to 6 m (reference pitch) beyond the ball, never past halfway.
    Outlet,
    /// Work-rate band of the holder: holding line goal-side of the ball and depth floor.
    Hold(usize),
}

/// Front mode of slot `k` from the plan's assignment (`slot_of`) and rest offence.
fn front_mode(ctx: &ShapeCtx, state: &MatchState, slot_of: &[u8], rest_offence: u8, k: usize) -> FrontMode {
    let Some(slot) = ctx.slots.get(k) else { return FrontMode::Plain };
    if !matches!(slot.role, SlotRole::Striker | SlotRole::Pivo | SlotRole::Winger) {
        return FrontMode::Plain;
    }
    let players = &state.players[ctx.side.index()];
    let holder = (1..players.len()).find(|&i| slot_of.get(i).copied() == Some(k as u8) && !players[i].sent_off);
    match holder {
        Some(h) if Some(h) == plan_idx(rest_offence) => FrontMode::Outlet,
        Some(h) => FrontMode::Hold(dwr_band(player_style(&players[h]).def_work_rate)),
        None => FrontMode::Hold(0),
    }
}

/// Stamina drain multiplier (permille) for `players[side][idx]` in the sim's sprint-drain path
/// (`sim.rs` `step_all_players`, "5v5 Rush Short-Term Stamina"): x2.5 for the presser and the two
/// lane-closers while the side counter-presses, 1.0 otherwise.
pub fn stamina_drain_mult_pm(state: &MatchState, side: TeamSide, idx: usize) -> i64 {
    let Ok(mems) = state.ai_memory.try_borrow() else { return 1_000 };
    let m = &mems[side.index()];
    if !plan_is_fresh(state, m) || m.phase != AI_PHASE_COUNTER_PRESS || idx == 0 {
        return 1_000;
    }
    let pressing = [m.presser, m.second_presser, m.third_presser, m.chaser]
        .iter()
        .any(|&v| plan_idx(v) == Some(idx));
    if pressing { PRESS_DRAIN_PM } else { 1_000 }
}

/// `true` when `players[side][idx]` is a back-liner currently tracking a marked runner in behind
/// (he must not be pulled out as the teammate-contain mate).
pub fn owns_runner(state: &MatchState, side: TeamSide, idx: usize) -> bool {
    let Ok(mems) = state.ai_memory.try_borrow() else { return false };
    let m = &mems[side.index()];
    let Some(o) = m.mark_of.get(idx).copied().and_then(plan_idx) else { return false };
    let ctx = ShapeCtx::new(state, side);
    let back = ctx.slot(m.slot_of.get(idx).copied().unwrap_or(AI_NONE)).is_some_and(|s| s.role.is_back_line());
    let opps = &state.players[side.opponent().index()];
    back && o < opps.len() && plan_is_fresh(state, m) && m.line_prog != 0 && ctx.prog(opps[o].pos.x) < m.line_prog
}

/// Derives the team style: averages of outfield `stamina+pace+tackling` (press), `passing+dribbling`
/// (possession) and forward `pace` (counter, `-6` handicap because pace runs high), plus a `+3`
/// bias from the formation name. Ties resolve Possession > Press > Counter.
pub fn team_style(state: &MatchState, side: TeamSide) -> TeamStyle {
    let mut press = 0_i64;
    let mut poss = 0_i64;
    let mut n = 0_i64;
    let mut fwd_pace = 0_i64;
    let mut nf = 0_i64;
    for p in state.players[side.index()].iter().skip(1).filter(|p| !p.sent_off) {
        let a = p.attributes;
        press += (a.stamina as i64 + a.pace as i64 + a.tackling as i64) * 1_000 / 3;
        poss += (a.passing as i64 + a.dribbling as i64) * 1_000 / 2;
        n += 1;
        if p.role == PlayerRole::Forward {
            fwd_pace += a.pace as i64 * 1_000;
            nf += 1;
        }
    }
    let n = n.max(1);
    let mut press = press / n;
    let mut poss = poss / n;
    let mut counter = if nf > 0 { fwd_pace / nf - 6_000 } else { 0 };
    match state.teams[side.index()].formation.as_str() {
        "4-3-3" | "2-2" | "4-2-4" | "3-4-3" => press += 3_000,
        "4-4-2" | "1-1-2" | "5-3-2" | "3-5-2" | "4-5-1" | "5-4-1" => counter += 3_000,
        "4-2-3-1" | "1-2-1" | "4-1-4-1" | "4-3-2-1" => poss += 3_000,
        _ => {}
    }
    if poss >= press && poss >= counter {
        TeamStyle::Possession
    } else if press >= counter {
        TeamStyle::Press
    } else {
        TeamStyle::Counter
    }
}

#[derive(Clone, Copy, Debug)]
struct DiffProfile {
    /// Per-tick low-pass weight of the shape's ball reference (reaction delay; higher = faster).
    react_pm: i64,
    /// Judgement-error scale (permille) on line stepping.
    err_pm: i64,
    /// Minimum ticks a presser / mark is held before a marginal improvement may replace it.
    hold: u16,
    /// Tick advantage a new presser needs to replace the committed one.
    margin: u32,
}

/// The level the AI of `side` plays at (the human side's AI teammates: [`HUMAN_SIDE_AI_LEVEL`]).
#[inline]
fn side_difficulty(state: &MatchState, side: TeamSide) -> CpuDifficulty {
    side_ai_level(state, side)
}

const fn diff_profile(d: CpuDifficulty) -> DiffProfile {
    let lp = level_profile(d);
    DiffProfile { react_pm: lp.shape_react_pm, err_pm: lp.shape_err_pm, hold: lp.mark_hold, margin: lp.mark_margin }
}

/// Deterministic smooth noise in `[-1000, 1000]` for `(key_a, key_b)`, interpolated across
/// `period`-tick buckets so judgement error drifts instead of stepping.
fn smooth_noise_pm(tick: u32, period: u32, key_a: u32, key_b: u32) -> i64 {
    let hash = |bucket: u32| -> i64 {
        let mut z = ((bucket as u64) << 32) ^ ((key_a as u64) << 16) ^ (key_b as u64) ^ 0x9E37_79B9_7F4A_7C15;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z % 2_001) as i64 - 1_000
    };
    let period = period.max(1);
    let b = tick / period;
    let frac = (tick % period) as i64;
    let n0 = hash(b);
    let n1 = hash(b + 1);
    n0 + ((n1 - n0) * frac) / period as i64
}

// The role layout is immutable. Keep only the three selectable 5v5 shapes
// here. Custom and historical formations still use the general parser.
fn planning_slots(formation: &str, count: usize) -> Cow<'static, [ShapeSlot]> {
    static DIAMOND: LazyLock<Vec<ShapeSlot>> = LazyLock::new(|| formation_shape("1-2-1", 5));
    static BOX: LazyLock<Vec<ShapeSlot>> = LazyLock::new(|| formation_shape("2-2", 5));
    static TWO_UP: LazyLock<Vec<ShapeSlot>> = LazyLock::new(|| formation_shape("1-1-2", 5));
    match (count, formation) {
        (5, "1-2-1") => Cow::Borrowed(&DIAMOND),
        (5, "2-2") => Cow::Borrowed(&BOX),
        (5, "1-1-2") => Cow::Borrowed(&TWO_UP),
        _ => Cow::Owned(formation_shape(formation, count)),
    }
}

/// Geometry helper in the team's attacking frame: `prog` = millimetres from own goal line
/// towards the opponent goal; `yf` = lateral millimetres (negative = left when attacking).
struct ShapeCtx<'a> {
    side: TeamSide,
    sign: i64,
    half_len: i64,
    half_wid: i64,
    len: i64,
    /// Pitch, markings and players per side: every team-shape distance is scaled from it.
    fmt: &'a crate::config::MatchFormat,
    /// Rule book's offside zone, mm past halfway (`RulesProfile::offside_zone_mm`).
    offside_zone: i64,
    style: TeamStyle,
    slots: Cow<'static, [ShapeSlot]>,
}

impl<'a> ShapeCtx<'a> {
    fn new(state: &'a MatchState, side: TeamSide) -> Self {
        let half_len = state.format.half_length().to_milli();
        Self {
            side,
            sign: side.attack_sign(state.second_half_swapped()),
            half_len,
            half_wid: state.format.half_width().to_milli(),
            len: half_len * 2,
            fmt: &state.format,
            offside_zone: crate::referee::RulesProfile::of(state).offside_zone_mm(&state.format),
            style: team_style(state, side),
            slots: planning_slots(
                &state.teams[side.index()].formation,
                state.format.players_per_side,
            ),
        }
    }

    #[inline]
    fn prog(&self, x: Fp) -> i64 {
        x.to_milli() * self.sign + self.half_len
    }

    #[inline]
    fn yf(&self, y: Fp) -> i64 {
        y.to_milli() * self.sign
    }

    #[inline]
    fn world(&self, prog: i64, yf: i64) -> Vec2 {
        Vec2::from_milli((prog - self.half_len) * self.sign, yf * self.sign)
    }

    fn slot(&self, k: u8) -> Option<ShapeSlot> {
        self.slots.get(k as usize).copied()
    }
}

#[derive(Clone, Copy, Debug)]
struct Block {
    line: i64,
    len: i64,
    width_pm: i64,
    shift_pm: i64,
    ref_yf: i64,
    ref_prog: i64,
    front_cap: i64,
}

fn avg_positioning_pm(state: &MatchState, side: TeamSide) -> i64 {
    let mut sum = 0_i64;
    let mut n = 0_i64;
    for p in state.players[side.index()].iter().skip(1).filter(|p| !p.sent_off) {
        sum += p.attributes.positioning as i64 * 10;
        n += 1;
    }
    (sum / n.max(1)).clamp(0, 1_000)
}

/// Defensive block: back-line height follows the (reaction-delayed) ball and the offside zone,
/// drops when the carrier is unpressured and facing our goal, and the block is compact.
fn defend_block(ctx: &ShapeCtx, state: &MatchState, ref_ball: Vec2, retreat: bool) -> Block {
    let ball_p = ctx.prog(ref_ball.x);
    // Line height = min_line + 0.55 x (ball progress - pivot), never closer than gap_min to the ball.
    // Every length is a fraction of the pitch length (`MatchFormat::along`; reference values on
    // the 105 m pitch), widths are permille of the half-width: one formula for every format.
    let f = ctx.fmt;
    let (mut len_def, pivot, gap_min, min_line, front_ahead, len_min, mut width, shift, drop) = (
        f.along(30_000),
        f.along(16_000),
        f.along(14_000),
        f.along(7_000),
        f.along(4_000),
        f.along(26_000),
        720,
        380,
        f.along(3_500),
    );
    let max_line = f.along(match ctx.style {
        TeamStyle::Press => 48_000,
        TeamStyle::Possession => 42_000,
        TeamStyle::Counter => 34_000,
    });
    match ctx.style {
        TeamStyle::Press => {
            len_def -= f.along(2_000);
            width -= 30;
        }
        TeamStyle::Counter => len_def += f.along(2_000),
        TeamStyle::Possession => {}
    }
    let mut line = (min_line + (ball_p - pivot) * DEF_LINE_RATE_PM / 1_000).min(ball_p - gap_min);
    // Offside-line tie: only hold a line above an attacker where offside protects it (the
    // opponents' offside zone starts `offside_zone` past halfway, i.e. in our half under Rush).
    let off_zone = ctx.len / 2 - ctx.offside_zone;
    let deepest_opp = state.players[ctx.side.opponent().index()]
        .iter()
        .skip(1)
        .filter(|o| !o.sent_off)
        .map(|o| ctx.prog(o.pos.x))
        .min()
        .unwrap_or(ctx.len);
    line = line.min((deepest_opp - 800).max(off_zone));
    // Run-tracking policy by style, FC 25's line bands [official, unitless]: Counter = Deep (the line
    // drops with any runner in behind), Possession = Balanced (only when the runner's 1 s look-ahead
    // beats it by 2 m), Press = High (rarely: by 6 m). Runners: opponents running at our goal faster
    // than 3.5 m/s from within 2 m in front of the line to 10 m beyond it [trigger estimate].
    let beat_mm = match ctx.style {
        TeamStyle::Counter => 0,
        TeamStyle::Possession => 2_000,
        TeamStyle::Press => 6_000,
    };
    for o in state.players[ctx.side.opponent().index()].iter().skip(1).filter(|o| !o.sent_off) {
        let v_goal = -o.vel.x.to_milli() * ctx.sign;
        let o_p = ctx.prog(o.pos.x);
        if v_goal > 3_500 && o_p >= line - 2_000 && o_p <= line + 10_000 {
            let look = o_p - v_goal;
            if look < line - beat_mm {
                line = line.min(look + beat_mm);
            }
        }
    }
    // Drop off an unpressured carrier facing our goal (judged by team positioning).
    if let Some((os, oi)) = state.ball.owner {
        if os != ctx.side {
            let carrier = &state.players[os.index()][oi];
            let pressured = state.players[ctx.side.index()]
                .iter()
                .skip(1)
                .any(|d| !d.sent_off && d.pos.dist(carrier.pos) <= Fp::from_milli(2_800));
            let fwd = Vec2::from_bam(carrier.facing_bam, Fp::ONE);
            let facing_our_goal = -fwd.x.to_milli() * ctx.sign > 300;
            if !pressured && facing_our_goal {
                line -= drop * avg_positioning_pm(state, ctx.side) / 1_000;
            }
        }
    }
    if retreat {
        line -= f.along(4_500);
    }
    line = line.min(ball_p - 1_500).clamp(min_line, max_line);
    // The block's shortest length is the room its players need: with ten outfielders the reference
    // 26 m, with fewer proportionally less, so a small team's front line comes back to the ball
    // instead of standing a full block length ahead of it (5v5: two of four outfielders were
    // goal-side of the ball on average while defending their own half).
    let outfield = state.players[ctx.side.index()].iter().skip(1).filter(|p| !p.sent_off).count() as i64;
    let len_min = len_min * outfield.min(10) / 10;
    let len = len_def.min((ball_p + front_ahead - line).max(len_min));
    Block {
        line,
        len,
        width_pm: width,
        shift_pm: shift,
        ref_yf: ctx.yf(ref_ball.y),
        ref_prog: ball_p,
        front_cap: i64::MAX,
    }
}

/// Attacking block: rest-defence line behind the ball, front pinned to the opponent's offside line,
/// stretched long and wide. `counter_press` compresses it around the ball after a loss.
fn attack_block(ctx: &ShapeCtx, state: &MatchState, ref_ball: Vec2, counter_press: bool) -> Block {
    let ball_p = ctx.prog(ref_ball.x);
    // Rest-defence line = min_line + 0.6 x (ball progress - pivot), always `rest_gap` behind the ball.
    // Lengths are fractions of the pitch length (`MatchFormat::along`). The rest-defence line may
    // push 8 m (reference pitch) past the line where the opponents' offside zone starts: halfway
    // under the Laws, our own third's line under Rush, where a resting forward behind a higher
    // line could not be offside.
    let f = ctx.fmt;
    let (pivot, rest_gap, mut min_line, max_line, len_lo, len_hi, shift) = (
        f.along(30_000),
        f.along(18_000),
        f.along(16_000),
        ctx.len / 2 - ctx.offside_zone + f.along(8_000),
        f.along(34_000),
        f.along(56_000),
        240,
    );
    let mut width = 1_000;
    match ctx.style {
        TeamStyle::Possession => min_line += f.along(2_000),
        TeamStyle::Counter => {
            min_line -= f.along(3_000);
            width = 940;
        }
        TeamStyle::Press => {}
    }
    let onside_p = ctx.prog(compute_onside_limit_x(state, ctx.side));
    let front = (onside_p - 400).min(ctx.len - 3_000);
    if counter_press {
        let line = (ball_p - f.along(17_000))
            .clamp(min_line.min(ball_p - 2_000).max(3_000), max_line);
        return Block {
            line,
            len: f.along(24_000),
            width_pm: 780,
            shift_pm: 500,
            ref_yf: ctx.yf(ref_ball.y),
            ref_prog: ball_p,
            front_cap: front,
        };
    }
    // Rest defence (Forcher et al. 2023): the back line holds 5-10 m goal-side of the deepest
    // opposing forward (7 m on the reference pitch) and, with the ball in the final third, no
    // further than 45 m (reference pitch) from our goal line [peer-reviewed geometry; offsets
    // estimate]; both are fractions of the pitch length.
    let opp_fwd = state.players[ctx.side.opponent().index()]
        .iter()
        .skip(1)
        .filter(|o| !o.sent_off)
        .map(|o| ctx.prog(o.pos.x))
        .min()
        .unwrap_or(ctx.len);
    let rest_cap = (opp_fwd - f.along(7_000)).min(if ball_p > ctx.len * 2 / 3 {
        f.along(45_000)
    } else {
        i64::MAX
    });
    let line = (min_line + (ball_p - pivot) * ATT_LINE_RATE_PM / 1_000)
        .min(ball_p - rest_gap)
        .min(rest_cap)
        .clamp(min_line.min(ball_p - 3_000).max(3_000), max_line);
    let len = (front - line).clamp(len_lo, len_hi);
    Block {
        line,
        len,
        width_pm: width,
        shift_pm: shift,
        ref_yf: ctx.yf(ref_ball.y),
        ref_prog: ball_p,
        front_cap: front,
    }
}

/// World position of `slot` inside `blk`. Ball-side full-backs overlap, far-side full-backs tuck in
/// as rest defence; strikers are pinned to the last defender (offside line).
///
/// Defending front slots (striker, pivo, winger) follow `front`: the rest offence keeps the
/// 11v11 outlet (up to 6 m beyond the ball, never past halfway); every other holder drops to a
/// work-rate holding line goal-side of the ball, never deeper than his band's floor in the block.
fn slot_pos(ctx: &ShapeCtx, blk: &Block, slot: &ShapeSlot, attacking: bool, front: FrontMode) -> Vec2 {
    let (mut depth, mut y) = if attacking {
        (slot.attack_depth, slot.attack_y)
    } else {
        (slot.defend_depth, slot.defend_y)
    };
    if attacking && slot.role == SlotRole::FullBack && blk.ref_yf.abs() > 3_000 {
        if (y >= 0) == (blk.ref_yf >= 0) {
            depth += 150;
        } else {
            // Rest defence 3+1 (round 4, area T): the far-side full-back sits near the CB line
            // (depth 90, was 260); measured -0.4 m on line_x_std_m (11v11, 8 seeds).
            depth = 90;
            y = y * 65 / 100;
        }
    }
    let mut prog = blk.line + blk.len * depth / 1_000;
    if attacking && matches!(slot.role, SlotRole::Striker | SlotRole::Pivo) {
        prog = prog.min(blk.front_cap);
    }
    if !attacking {
        match front {
            FrontMode::Outlet => {
                // The rest offence stays as the outlet: up to 6 m (reference pitch) beyond the ball,
                // never past halfway. One rule in every format (it was 11v11 only).
                prog = prog.max((blk.ref_prog + ctx.fmt.along(6_000)).min(ctx.len / 2));
            }
            FrontMode::Hold(band) => {
                let hold = ctx.fmt.along(FWD_HOLD_MM[band]);
                let floor = blk.line + blk.len * FWD_FLOOR_PM[band] / 1_000;
                prog = prog.min(blk.ref_prog - hold).max(floor.min(prog));
            }
            _ => {}
        }
    }
    let mut lim_y = ctx.half_wid - 1_500;
    if attacking && slot.role == SlotRole::CentreBack && blk.front_cap != i64::MAX {
        // Rest defence about 28 m wide on the 68 m pitch [peer-reviewed Forcher et al. 2023], a
        // fraction of the pitch width (a Rush fixo is not a centre-back and is not clamped).
        lim_y = lim_y.min(ctx.fmt.across(14_000));
    }
    let yf = ((ctx.half_wid * y / 1_000) * blk.width_pm / 1_000 + blk.ref_yf * blk.shift_pm / 1_000)
        .clamp(-lim_y, lim_y);
    ctx.world(prog.clamp(1_500, ctx.len - 1_500), yf)
}

#[inline]
const fn is_defensive_phase(phase: u8) -> bool {
    matches!(phase, AI_PHASE_DEFEND | AI_PHASE_RETREAT | AI_PHASE_COUNTER_PRESS)
}

fn phase_block(ctx: &ShapeCtx, state: &MatchState, ref_ball: Vec2, phase: u8) -> (Block, bool) {
    match phase {
        AI_PHASE_DEFEND => (defend_block(ctx, state, ref_ball, false), false),
        AI_PHASE_RETREAT => (defend_block(ctx, state, ref_ball, true), false),
        AI_PHASE_COUNTER_PRESS => (attack_block(ctx, state, ref_ball, true), true),
        _ => (attack_block(ctx, state, ref_ball, false), true),
    }
}

fn dist_dm_sq(a: Vec2, b: Vec2) -> i64 {
    let d = a - b;
    let dx = d.x.to_milli() / 100;
    let dy = d.y.to_milli() / 100;
    dx * dx + dy * dy
}

/// Role-aware slot assignment with hysteresis. Keeps the 24-permutation optimum for 4 outfielders
/// (5v5) and 2-opt from the previous assignment otherwise; a new assignment is only adopted when the
/// previous one is invalid or, after `30` held ticks, when it is strictly cheaper including a ~3 m
/// switching penalty per moved player.
fn assign_slots(ctx: &ShapeCtx, state: &MatchState, mem: &mut TeamAiMemory, anchors: &[Vec2]) {
    let players = &state.players[ctx.side.index()];
    let active: Vec<usize> = (1..players.len()).filter(|&i| !players[i].sent_off).collect();
    let n = active.len();
    if n == 0 || anchors.is_empty() {
        return;
    }
    // Choose which slots are manned (drop the most advanced slots first after red cards).
    let mut kept: Vec<usize> = (0..anchors.len()).collect();
    while kept.len() > n {
        let drop_pos = kept
            .iter()
            .enumerate()
            .max_by_key(|(_, &k)| (ctx.slots[k].attack_depth, k))
            .map(|(pos, _)| pos)
            .unwrap_or(0);
        kept.remove(drop_pos);
    }
    let m = kept.len().min(n);
    // Previous assignment as positions into `kept`.
    let mut prev: Vec<usize> = Vec::with_capacity(n);
    let mut prev_valid = true;
    for &pi in &active {
        match kept.iter().position(|&k| k as u8 == mem.slot_of[pi]) {
            Some(kk) if !prev.contains(&kk) => prev.push(kk),
            _ => {
                prev_valid = false;
                break;
            }
        }
    }
    mem.slot_of[0] = AI_NONE;
    if prev_valid && mem.slot_ticks < 30 {
        mem.slot_ticks += 1;
        return;
    }
    let cost = |pi: usize, kk: usize| -> i64 {
        let p = &players[active[pi]];
        let k = kept[kk];
        let band = (role_band(p.role) - ctx.slots[k].role.band()).abs();
        let mut c = dist_dm_sq(p.pos, anchors[k]) + band * band * 60_000;
        if mem.slot_of[active[pi]] != k as u8 {
            c += 900;
        }
        c
    };
    let total = |assign: &[usize]| -> i64 { (0..m).map(|pi| cost(pi, assign[pi])).sum() };

    let (best, adopt): (Cow<'_, [usize]>, bool) = if n == 4 && m == 4 {
        const PERMS: [[usize; 4]; 24] = [
            [0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [0, 2, 3, 1], [0, 3, 1, 2], [0, 3, 2, 1],
            [1, 0, 2, 3], [1, 0, 3, 2], [1, 2, 0, 3], [1, 2, 3, 0], [1, 3, 0, 2], [1, 3, 2, 0],
            [2, 0, 1, 3], [2, 0, 3, 1], [2, 1, 0, 3], [2, 1, 3, 0], [2, 3, 0, 1], [2, 3, 1, 0],
            [3, 0, 1, 2], [3, 0, 2, 1], [3, 1, 0, 2], [3, 1, 2, 0], [3, 2, 0, 1], [3, 2, 1, 0],
        ];
        // Each player/slot pair occurs six times. Evaluate it once per
        // plan and retain the first minimum in the original replay order.
        let costs: [[i64; 4]; 4] = std::array::from_fn(|i| std::array::from_fn(|k| cost(i, k)));
        let score = |perm: &[usize]| {
            costs[0][perm[0]] + costs[1][perm[1]] + costs[2][perm[2]] + costs[3][perm[3]]
        };
        let winner = PERMS.iter().min_by_key(|p| score(*p)).unwrap();
        let adopt = !prev_valid || score(winner) < score(&prev);
        (Cow::Borrowed(winner), adopt)
    } else {
        let mut best = if prev_valid {
            prev.clone()
        } else {
            // Greedy role-aware seed: each player (defenders first) takes his cheapest free slot.
            let mut order: Vec<usize> = (0..m).collect();
            order.sort_by_key(|&pi| (role_band(players[active[pi]].role), active[pi]));
            let mut seed = vec![usize::MAX; m];
            let mut used = vec![false; m];
            for &pi in &order {
                let mut bk = 0;
                let mut bc = i64::MAX;
                for (kk, &u) in used.iter().enumerate() {
                    if !u {
                        let c = cost(pi, kk);
                        if c < bc {
                            bc = c;
                            bk = kk;
                        }
                    }
                }
                used[bk] = true;
                seed[pi] = bk;
            }
            seed
        };
        for _ in 0..3 {
            let mut improved = false;
            for a in 0..m {
                for b in (a + 1)..m {
                    let cur = cost(a, best[a]) + cost(b, best[b]);
                    let swp = cost(a, best[b]) + cost(b, best[a]);
                    if swp < cur {
                        best.swap(a, b);
                        improved = true;
                    }
                }
            }
            if !improved {
                break;
            }
        }
        let adopt = !prev_valid || total(&best) < total(&prev);
        (Cow::Owned(best), adopt)
    };
    if adopt {
        for (pi, &kk) in best.iter().enumerate().take(m) {
            mem.slot_of[active[pi]] = kept[kk] as u8;
        }
        mem.slot_ticks = 0;
    } else {
        mem.slot_ticks = mem.slot_ticks.saturating_add(1);
    }
}

/// Forward speed (mm/s) at which a team-mate counts as making a run for a through ball: above a
/// jog (FIFA-style off-ball "runs" are at running pace or faster).
const THROUGH_RUNNER_MM_S: i64 = 3_500;
/// A through ball's lead point may fall this far (mm) short of the opponents' last line and still
/// count as played in behind (the runner arrives there as the ball does).
const THROUGH_BEHIND_SLACK_MM: i64 = 2_000;

fn box_lane(ctx: &ShapeCtx, pos: Vec2) -> bool {
    ctx.prog(pos.x) <= 15_000 && pos.y.abs() <= ctx.fmt.penalty_box_half_width()
}

/// Updates the side's team plan once per tick: reaction-delayed ball reference, phase
/// (attack / defend / counter-press / retreat / counter-attack), slots, presser + cover, marks.
fn update_team_plan(state: &MatchState, side: TeamSide) {
    let tick = state.tick;
    {
        let mems = state.ai_memory.borrow();
        if mems[side.index()].plan_tick == tick.wrapping_add(1) {
            return;
        }
    }
    let ctx = ShapeCtx::new(state, side);
    let diff = diff_profile(side_difficulty(state, side));
    let players = &state.players[side.index()];
    let opps = &state.players[side.opponent().index()];
    let n = players.len();
    let ball_xy = state.ball.pos.xy();
    let controlled = state.controlled_idx[side.index()];
    let fmt = &state.format;

    let mut mems = state.ai_memory.borrow_mut();
    let mem = &mut mems[side.index()];
    mem.ensure_len(n);
    let fresh = mem.plan_tick == 0;
    let continuous = !fresh && mem.plan_tick == tick;

    // 1. Reaction-delayed ball reference (difficulty x team positioning).
    let lead = state.ball.vel.xy().scale(Fp::from_milli(120));
    let ball_ref_raw = ball_xy + lead;
    let react = (diff.react_pm * (700 + avg_positioning_pm(state, side) * 3 / 10) / 1_000).clamp(60, 900);
    mem.ref_ball = if continuous {
        mem.ref_ball.lerp(ball_ref_raw, Fp::from_milli(react))
    } else {
        ball_ref_raw
    };
    let ref_ball = mem.ref_ball;

    // 2. Phase with transitions (round 4, area T): on a loss the team reacts as if counter-pressing,
    //    then after a 6-12 tick reaction decides press-or-fall-back from superiority within 10 m and
    //    the count behind the ball (Bauer & Anzer 2021). The counter-press lasts 300 ticks x style x
    //    work rate (floor 180) and ends early on a regain, a stoppage, a pass > 16 m that beats it or
    //    the ball escaping back past the origin; RETREAT then runs until the shape is reached or 570
    //    ticks.
    let team_work = {
        let mut s = 0;
        let mut c = 0;
        for p in players.iter().skip(1).filter(|p| !p.sent_off) {
            s += player_style(p).work_rate;
            c += 1;
        }
        s / c.max(1)
    };
    let owner_ours = state.ball.owner.map(|(s, _)| s == side);
    let mut phase = mem.phase;
    let mut ph_ticks = mem.phase_ticks.saturating_add(1);
    let style_pm: i64 = match ctx.style {
        TeamStyle::Press => 1_200,
        TeamStyle::Possession => 1_000,
        TeamStyle::Counter => 600,
    };
    let work_pm = (team_work * 1_000 / CP_WORK_REF).clamp(700, 1_200);
    let cp_window = (CP_WINDOW_TICKS * style_pm / 1_000 * work_pm / 1_000).max(CP_WINDOW_FLOOR) as u16;
    let react = level_profile(side_difficulty(state, side)).cp_react_ticks;
    let ca_window: u16 = match ctx.style {
        TeamStyle::Counter => 150,
        TeamStyle::Press => 100,
        TeamStyle::Possession => 60,
    };
    let ball_p_now = ctx.prog(ball_xy.x);
    match owner_ours {
        Some(true) => {
            if fresh {
                phase = AI_PHASE_ATTACK;
            } else if is_defensive_phase(phase) {
                phase = AI_PHASE_COUNTER_ATTACK;
                ph_ticks = 0;
                mem.phase_origin = ball_xy;
            } else if phase == AI_PHASE_COUNTER_ATTACK && ph_ticks > ca_window {
                phase = AI_PHASE_ATTACK;
                ph_ticks = 0;
            }
        }
        Some(false) => {
            if fresh {
                phase = AI_PHASE_DEFEND;
            } else if !is_defensive_phase(phase) {
                phase = AI_PHASE_COUNTER_PRESS;
                ph_ticks = 0;
                mem.phase_origin = ball_xy;
                mem.cp_decided = false;
            } else if phase == AI_PHASE_COUNTER_PRESS {
                let escape = fmt.along(14_000);
                if !continuous || ball_p_now < ctx.prog(mem.phase_origin.x) - escape || ph_ticks > cp_window {
                    phase = AI_PHASE_RETREAT;
                    ph_ticks = 0;
                } else if !mem.cp_decided && ph_ticks >= react {
                    mem.cp_decided = true;
                    let r = Fp::from_milli(fmt.spacing(CP_SUPERIORITY_MM));
                    let near = |ps: &[PlayerState]| ps.iter().skip(1).filter(|p| !p.sent_off && p.pos.dist(ball_xy) <= r).count();
                    let behind = players
                        .iter()
                        .skip(1)
                        .filter(|p| !p.sent_off && ctx.prog(p.pos.x) < ball_p_now)
                        .count();
                    let press_ok = near(players) >= near(opps)
                        && behind as i64 >= cp_behind_min(fmt)
                        && ball_p_now > ctx.len * 35 / 100
                        && team_work > 450;
                    if !press_ok {
                        phase = AI_PHASE_RETREAT;
                        ph_ticks = 0;
                    }
                }
            } else if phase == AI_PHASE_RETREAT && ph_ticks > RETREAT_TICKS {
                phase = AI_PHASE_DEFEND;
                ph_ticks = 0;
            }
        }
        None => {
            if fresh {
                let bal = state.possession_balance_permille * if side == TeamSide::Home { 1 } else { -1 };
                phase = if bal >= 0 { AI_PHASE_ATTACK } else { AI_PHASE_DEFEND };
            } else if phase == AI_PHASE_COUNTER_PRESS {
                // A pass longer than 16 m beats the counter-press: fall back.
                let beaten = state
                    .ball
                    .pass_in_flight
                    .as_ref()
                    .is_some_and(|pf| pf.team != side && pf.target_pos.dist(ball_xy) > Fp::from_milli(CP_BEATEN_PASS_MM));
                if beaten || !continuous {
                    phase = AI_PHASE_RETREAT;
                    ph_ticks = 0;
                }
            }
        }
    }

    // 2b. High-intensity distance (fatigue integrator) and press triggers.
    for (i, p) in players.iter().enumerate() {
        let sp = p.vel.len().to_milli();
        let hi = mem.hi_dist_mm[i];
        let add = if sp > HI_SPEED_MM_S { (sp / 60) as u32 } else { 0 };
        mem.hi_dist_mm[i] = hi - hi / HI_WINDOW_TICKS + add;
    }
    let carrier_idx = state.ball.owner.and_then(|(os, oi)| (os != side).then_some(oi));
    let trigger_now = carrier_idx.is_some_and(|ci| {
        let c = &opps[ci];
        let heavy = state.ball.pos.xy().dist(c.pos) > Fp::from_milli(HEAVY_TOUCH_MM);
        let fwd = Vec2::from_bam(c.facing_bam, Fp::ONE);
        // The carrier attacks our goal (-sign); facing +sign means facing his own goal.
        let back_to_goal = fwd.x.to_milli() * ctx.sign > 500;
        let touchline = c.pos.y.abs() > state.format.half_width() - Fp::from_milli(TOUCHLINE_TRAP_MM);
        heavy || back_to_goal || touchline
    });
    mem.press_trigger_ticks = if trigger_now && matches!(phase, AI_PHASE_DEFEND | AI_PHASE_RETREAT) {
        PRESS_TRIGGER_HOLD
    } else {
        mem.press_trigger_ticks.saturating_sub(1)
    };

    // 2c. Rest offence: exactly one Low-work-rate front-slot forward stays high (the incumbent keeps
    //     it while eligible; otherwise the lowest work rate, then the most advanced slot).
    {
        let eligible = |i: usize| -> Option<(i64, i64)> {
            let p = &players[i];
            let s = ctx.slot(mem.slot_of[i])?;
            let dwr = player_style(p).def_work_rate;
            (!p.sent_off && matches!(s.role, SlotRole::Striker | SlotRole::Pivo) && dwr_band(dwr) == 0)
                .then_some((dwr, -s.attack_depth))
        };
        // Nobody stays up when outnumbered (rest-defence superiority, Forcher et al. 2023): when
        // the ball is lost, the striker stays up as the outlet only if the rest of the outfield
        // outnumbers the opponents' outfielders in our half by one; the decision holds until we
        // win the ball back (no toggling mid-defence). With ten outfielders this practically
        // always holds; with four, the outlet stays up only against two or fewer.
        let others = players.iter().skip(1).filter(|p| !p.sent_off).count() as i64 - 1;
        let opp_in_half =
            opps.iter().skip(1).filter(|o| !o.sent_off && ctx.prog(o.pos.x) < ctx.len / 2).count() as i64;
        let inc = plan_idx(mem.rest_offence).filter(|&i| i < n && eligible(i).is_some());
        let elect = || {
            (1..n)
                .filter_map(|i| eligible(i).map(|(d, a)| (d, a, i)))
                .min()
                .map_or(AI_NONE, |(_, _, i)| i as u8)
        };
        mem.rest_offence = if !is_defensive_phase(phase) {
            inc.map_or_else(elect, |i| i as u8)
        } else if fresh || !is_defensive_phase(mem.phase) {
            if others > opp_in_half {
                inc.map_or_else(elect, |i| i as u8)
            } else {
                AI_NONE
            }
        } else {
            inc.map_or(AI_NONE, |i| i as u8)
        };
    }
    let rest_offence = mem.rest_offence;

    mem.phase = phase;
    mem.phase_ticks = ph_ticks;

    // 3. Slots against this phase's anchors.
    let (blk, attacking) = phase_block(&ctx, state, ref_ball, phase);
    let anchors: Vec<Vec2> = ctx
        .slots
        .iter()
        .enumerate()
        .map(|(k, s)| slot_pos(&ctx, &blk, s, attacking, front_mode(&ctx, state, &mem.slot_of, rest_offence, k)))
        .collect();
    assign_slots(&ctx, state, mem, &anchors);

    // 3a. Shared back line (one value per team, lag-tracked by the back-liners).
    if is_defensive_phase(phase) {
        let target = defend_block(&ctx, state, ref_ball, phase == AI_PHASE_RETREAT).line;
        mem.line_prog = if mem.line_prog == 0 || !continuous {
            target
        } else {
            mem.line_prog + (target - mem.line_prog) * LINE_LAG_PM / 1_000
        };
    } else {
        mem.line_prog = 0;
    }

    // 3b. Exclusivity layer: elect the one loose-ball chaser (agent2d margins + GRF ratio hysteresis).
    //     The controlled player is the user's (the person's pad or the CPU's virtual user), on both
    //     sides alike: the team plan gives him no role (presser, second man, cover, marks), it plans
    //     around him, and on a loose ball the AI teammates defer to him while he is about as fast
    //     as the best of them. FIFA runs one AI-teammate logic for the non-controlled players of
    //     both teams; the CPU AI is "the virtual user controlling the team you're playing against"
    //     (EA FC 26), which drives its active player the way a person does
    //     (docs/human-cpu-parity.md).
    // Same role cost as the presser ranking: centre-backs hold the line instead of chasing a ball
    // far in front of it.
    // Only price slots for defenders actually in a loose-ball race.
    let far_ahead = state.ball.owner.is_none()
        && ctx.prog(ball_xy.x) > defend_block(&ctx, state, ref_ball, false).line + 8_000;
    elect_chaser(state, side, mem, controlled, |slot| {
        if far_ahead && ctx.slot(slot).is_some_and(|s| s.role.is_back_line()) { 14 } else { 0 }
    });
    let chaser = mem.chaser;
    // On a loose ball the elected chaser (or the committed keeper) is the only player going to the
    // ball, so there is no presser on it: the presser role is for a carrier.
    let loose_exclusive = state.ball.owner.is_none() && (chaser != 0 || mem.keeper_claim);

    // 4. One presser, the counter-press lane-closers (or the second man on a press trigger) and one
    //    cover, with hysteresis. An AI presser is committed only when clearly faster than the
    //    controlled player (whose user, person or virtual, decides for himself whether to engage).
    //    The chaser is never the presser, and the controlled player is never planned for. The
    //    teammate-contain mate (the user's Teammate Contain / secondary contain button, either side)
    //    is the second engager: he is excluded from every election and the AI presser is demoted to
    //    cover while contain is held (FIFA 12: without the button "the other centre-back is
    //    automatically tracking the run of his strike partner"; holding it "your other centre-back
    //    comes across to help out", EA Backpage, "Slow Down. Win More").
    let opp_owns = owner_ours == Some(false);
    let defensive = is_defensive_phase(phase) && owner_ours != Some(true);
    let def_blk = defend_block(&ctx, state, ref_ball, false);
    let contain = opp_owns
        .then(|| state.teammate_contain_idx[side.index()])
        .flatten()
        .filter(|&c| c > 0 && c < n && c != controlled && !players[c].sent_off);
    mem.contain_mate = contain.map_or(AI_NONE, |c| c as u8);
    let def_anchor: Vec<Vec2> = (0..n)
        .map(|i| match ctx.slot(mem.slot_of[i]) {
            Some(s) => {
                let fm = front_mode(&ctx, state, &mem.slot_of, rest_offence, mem.slot_of[i] as usize);
                slot_pos(&ctx, &def_blk, &s, false, fm)
            }
            None => players[i].pos,
        })
        .collect();
    let mut new_presser = AI_NONE;
    let mut new_second = AI_NONE;
    let mut new_third = AI_NONE;
    let mut demoted = AI_NONE;
    if defensive {
        let waypoints = if state.ball.owner.is_some() {
            [state.ball.pos; 21]
        } else {
            sample_ball_3d_waypoints(state)
        };
        // Ranking the AI pressers among themselves uses the plain time to the ball (stable from tick
        // to tick); whether one steps out ahead of the controlled player compares pursuit times
        // against a carried ball (`step_eval`), so the defender in the carrier's path, not the one
        // he has just beaten, is the one who engages. Ranking by pursuit time changed the presser
        // too often as the carrier turned (11v11 shape test: 3.5-3.7 changes per defending minute).
        let eval = |i: usize| -> u32 { best_intercept_from_waypoints(&players[i], &waypoints, false).1 };
        let step_eval = |i: usize| -> u32 {
            if state.ball.owner.is_some() {
                carried_ball_intercept_ticks(state, &players[i])
            } else {
                eval(i)
            }
        };
        // Press radius: an absolute football distance (16 m, 20 m while counter-pressing).
        let radius = Fp::from_milli(if phase == AI_PHASE_COUNTER_PRESS { 20_000 } else { 16_000 });
        let ball_p = ctx.prog(ball_xy.x);
        let ball_yf = ctx.yf(ball_xy.y);
        let middle_third = ball_p > ctx.len / 3 && ball_p < ctx.len * 2 / 3;
        let press_cost = |i: usize| -> u32 {
            let p = &players[i];
            let st = player_style(p);
            let mut c = eval(i) as i64;
            let slot = ctx.slot(mem.slot_of[i]);
            // Centre-backs hold the line instead of chasing a ball far in front of it.
            if slot.is_some_and(|s| s.role.is_back_line()) && ball_p > def_blk.line + 8_000 {
                c += 14;
            }
            // Prefer a midfielder as presser in the middle third [official FIFA 12-13; estimate].
            if middle_third
                && slot.is_some_and(|s| matches!(s.role, SlotRole::CentralMid | SlotRole::Holding | SlotRole::WideMid))
            {
                c -= 3;
            }
            // Zone handover: a presser far outside his zone costs 2 ticks per metre beyond 12 m.
            let lat = (ctx.yf(def_anchor[i].y) - ball_yf).abs();
            if lat > ZONE_HANDOVER_LAT_MM {
                c += (lat - ZONE_HANDOVER_LAT_MM) / 500;
            }
            c -= (st.aggression - 500) / 100;
            c += (500 - st.work_rate).max(0) / 100;
            // No bonus for the CPU-controlled player here: control follows the presser via the
            // auto-switch, and a bonus that moves with control would flip the presser back and forth.
            c.max(0) as u32
        };
        let ctrl_ticks = if controlled > 0 && controlled < n && !players[controlled].sent_off {
            step_eval(controlled)
        } else {
            u32::MAX / 4
        };
        // Zone handover: outside the counter-press, the incumbent is released once the carrier is
        // beyond 12 m laterally from his slot or 8 m beyond his line (back-liners excepted).
        let released = plan_idx(mem.presser).filter(|&cur| {
            // Hysteresis (merge fix): the incumbent is held `diff.hold` ticks first and released only
            // 2 m beyond the zone edge the challengers are charged from, so the handover cannot
            // flip the presser back and forth at the edge.
            cur < n
                && phase != AI_PHASE_COUNTER_PRESS
                && mem.presser_ticks >= diff.hold
                && ((ctx.yf(def_anchor[cur].y) - ball_yf).abs() > ZONE_HANDOVER_LAT_MM + ZONE_HANDOVER_HYST_MM
                    || (!ctx.slot(mem.slot_of[cur]).is_some_and(|s| s.role.is_back_line())
                        && ball_p < ctx.prog(def_anchor[cur].x) - ZONE_HANDOVER_DEPTH_MM - ZONE_HANDOVER_HYST_MM))
        });
        let mut ranked: Vec<(u32, usize)> = (1..n)
            .filter(|&i| {
                i != controlled
                    && i as u8 != chaser
                    && Some(i) != contain
                    && Some(i) != released
                    && !loose_exclusive
                    && !players[i].sent_off
                    && players[i].pos.dist(ball_xy) <= radius
            })
            .map(|i| (press_cost(i), i))
            .collect();
        ranked.sort_unstable();
        let cur = mem.presser as usize;
        let cur_valid = mem.presser != AI_NONE && ranked.iter().any(|&(_, i)| i == cur);
        if let Some(&(best_c, best_i)) = ranked.first() {
            let chosen = if cur_valid {
                let cur_c = ranked.iter().find(|&&(_, i)| i == cur).map_or(u32::MAX, |&(c, _)| c);
                let margin = if mem.presser_ticks >= diff.hold { 3 } else { diff.margin };
                if best_i != cur && best_c + margin < cur_c { best_i } else { cur }
            } else {
                best_i
            };
            let chosen_ticks = step_eval(chosen);
            let ctrl_margin = if cur_valid && chosen == cur { 2 } else { 5 };
            if chosen_ticks + ctrl_margin < ctrl_ticks || (cur_valid && chosen == cur && chosen_ticks < ctrl_ticks + 3) {
                new_presser = chosen as u8;
            }
            if contain.is_some() && new_presser != AI_NONE {
                // The human and his contain mate are the two engagers: the AI presser covers.
                demoted = new_presser;
                new_presser = AI_NONE;
            }
            let free = |i: usize| -> bool {
                i != chosen
                    && i as u8 != new_presser
                    && i as u8 != demoted
                    && !ctx.slot(mem.slot_of[i]).is_some_and(|s| s.role.is_back_line())
            };
            if phase == AI_PHASE_COUNTER_PRESS && opp_owns && contain.is_none() {
                // Two lane-closers (the rest-defence back line never joins the counter-press).
                // One closer per five outfielders on the pitch (two of ten, one of four): the rest
                // of the team keeps its shape behind the press.
                let outfield_n = players.iter().skip(1).filter(|p| !p.sent_off).count();
                let mut closers =
                    ranked.iter().filter(|&&(c, i)| c < 70 && free(i)).map(|&(_, i)| i).take((outfield_n + 2) / 5);
                new_second = closers.next().map_or(AI_NONE, |i| i as u8);
                new_third = closers.next().map_or(AI_NONE, |i| i as u8);
            } else if mem.press_trigger_ticks > 0 && opp_owns && contain.is_none() {
                // Press trigger outside the counter-press: a second man shadows the presser.
                new_second = ranked
                    .iter()
                    .find(|&&(c, i)| c < 50 && free(i))
                    .map_or(AI_NONE, |&(_, i)| i as u8);
            }
        }
    }
    if new_presser != mem.presser {
        mem.presser_ticks = 0;
    } else {
        mem.presser_ticks = mem.presser_ticks.saturating_add(1);
    }
    mem.presser = new_presser;
    mem.second_presser = new_second;
    mem.third_presser = new_third;

    // 4b. Lanes for the closers: the two best receiver lanes from the carrier (incumbent lanes are
    //     kept while still among the candidates), assigned to minimise the closers' total distance.
    if let Some(ci) = carrier_idx.filter(|_| new_second != AI_NONE && phase == AI_PHASE_COUNTER_PRESS) {
        let lanes = best_lanes(&ctx, state, side, ci, &mem.closer_lane);
        let pos = |k: u8| plan_idx(k).map(|i| players[i].pos);
        let lane_pt = |o: usize| opps[ci].pos.lerp(opps[o].pos, Fp::HALF);
        mem.closer_lane = match (lanes.first().copied(), lanes.get(1).copied(), pos(new_second), pos(new_third)) {
            (Some(a), Some(b), Some(p2), Some(p3)) => {
                if p2.dist(lane_pt(a)) + p3.dist(lane_pt(b)) <= p2.dist(lane_pt(b)) + p3.dist(lane_pt(a)) {
                    [a as u8, b as u8]
                } else {
                    [b as u8, a as u8]
                }
            }
            (Some(a), _, _, _) => [a as u8, AI_NONE],
            _ => [AI_NONE; 2],
        };
    } else {
        mem.closer_lane = [AI_NONE; 2];
    }

    let mut new_cover = AI_NONE;
    // On a loose ball the chaser (or keeper) is the only player with a job on it: everyone else, the
    // would-be cover included, goes to his tactical slot.
    if defensive && !loose_exclusive {
        let pressing_pos = if new_presser != AI_NONE {
            players[new_presser as usize].pos
        } else if chaser != 0 {
            players[chaser as usize].pos
        } else if controlled > 0 && controlled < n {
            players[controlled].pos
        } else {
            ball_xy
        };
        let cover_pt = cover_point(&ctx, ball_xy, pressing_pos);
        // The plan reads the controlled player like an AI teammate reads a user's player: when an
        // AI teammate presses and the controlled player already stands at the cover point, he is
        // the cover, whoever drives him, and no AI teammate leaves his job for it.
        let user_covers = new_presser != AI_NONE
            && controlled > 0
            && controlled < n
            && !players[controlled].sent_off
            && players[controlled].pos.dist(cover_pt) <= Fp::from_milli(USER_COVER_MM);
        let mut best: Option<(i64, usize)> = None;
        for (i, cand) in players.iter().enumerate().skip(1) {
            if user_covers {
                break;
            }
            if cand.sent_off
                || i == controlled
                || i as u8 == chaser
                || i as u8 == new_presser
                || i as u8 == new_second
                || i as u8 == new_third
                || Some(i) == contain
            {
                continue;
            }
            let pref = match ctx.slot(mem.slot_of[i]).map(|s| s.role) {
                Some(SlotRole::CentreBack | SlotRole::Holding | SlotRole::Fixo) => 0,
                Some(SlotRole::FullBack | SlotRole::CentralMid) => 3_000,
                _ => 8_000,
            };
            let mut c = cand.pos.dist(cover_pt).to_milli() + pref;
            if i as u8 == mem.cover {
                c -= 3_000;
            }
            if best.is_none_or(|(bc, _)| c < bc) {
                best = Some((c, i));
            }
        }
        new_cover = best.map_or(AI_NONE, |(_, i)| i as u8);
        if demoted != AI_NONE {
            new_cover = demoted;
        }
    }
    if new_cover != mem.cover {
        mem.cover_ticks = 0;
    } else {
        mem.cover_ticks = mem.cover_ticks.saturating_add(1);
    }
    mem.cover = new_cover;

    // 5. Marking by one arbiter (round 4, area T; FIFA 14 "most dangerous player"): incumbents first
    //    (kept for a 24-tick dwell, then only beaten by a candidate 3 m closer), then the free
    //    opponents in danger order to the nearest free defender. A back-liner keeps a runner in
    //    behind until a deeper teammate covers the runner-to-goal line (Konami's La check).
    //    Defend / retreat: everyone but the rest offence and Low-work-rate front slots; counter-press:
    //    the back line and the holding slot (the rest-defence core). A defender marks within his
    //    zone around his formation slot: 9 m on the reference pitch, scaled with the pitch as the
    //    slots are (`MatchFormat::pitch_scaled`).
    let zone = Fp::from_milli(fmt.pitch_scaled(MARK_ZONE_MM));
    let front_p = def_blk.line + def_blk.len + 2_000;
    let own_goal = ctx.world(0, 0);
    let eligible: Vec<bool> = (0..n)
        .map(|i| {
            let p = &players[i];
            let slot = ctx.slot(mem.slot_of[i]);
            let front = slot.is_some_and(|s| matches!(s.role, SlotRole::Striker | SlotRole::Pivo | SlotRole::Winger));
            let core = slot.is_some_and(|s| s.role.is_back_line() || s.role == SlotRole::Holding);
            let phase_ok = match phase {
                AI_PHASE_DEFEND | AI_PHASE_RETREAT => {
                    !front || (dwr_band(player_style(p).def_work_rate) > 0 && Some(i) != plan_idx(rest_offence))
                }
                AI_PHASE_COUNTER_PRESS => core,
                _ => false,
            };
            i > 0
                && slot.is_some()
                && phase_ok
                && !p.sent_off
                && (!state.five_outlets_and_cover || available_for_shape(p))
                && i != controlled
                && i as u8 != chaser
                && i as u8 != new_presser
                && i as u8 != new_cover
                && i as u8 != new_second
                && i as u8 != new_third
                && Some(i) != contain
        })
        .collect();
    let opp_ok = |o: usize| -> bool {
        o < opps.len() && o != 0 && !opps[o].sent_off && Some(o) != carrier_idx && ctx.prog(opps[o].pos.x) <= front_p
    };
    // Konami cover check: a teammate other than `me` within La of the opponent-to-goal line and
    // closer to goal than the opponent.
    let covered = |o: usize, me: usize| -> bool {
        let op = opps[o].pos;
        let op_p = ctx.prog(op.x);
        players.iter().enumerate().skip(1).any(|(j, t)| {
            j != me
                && !t.sent_off
                && (!state.five_outlets_and_cover || available_for_shape(t))
                && ctx.prog(t.pos.x) < op_p
                && closest_on_segment(op, own_goal, t.pos).dist(t.pos) <= Fp::from_milli(COVER_LA_MM)
        })
    };
    let line_p = mem.line_prog;
    let mut taken = vec![false; opps.len()];
    let mut new_mark = vec![AI_NONE; n];
    let mut new_ticks = vec![0_u16; n];
    // A wide ball can pull the formation slots farther apart than two marking
    // zones. Inside the danger area a nearby defender can still pick up a run.
    let in_box_lane = |o: usize| state.box_handoffs && box_lane(&ctx, opps[o].pos);
    let mark_distance = |i: usize, o: usize| {
        let anchor = def_anchor[i].dist(opps[o].pos);
        if in_box_lane(o) { anchor.min(players[i].pos.dist(opps[o].pos)) } else { anchor }
    };
    // (a) Incumbents.
    for i in 1..n {
        if !eligible[i] {
            continue;
        }
        let Some(o) = plan_idx(mem.mark_of[i]).filter(|&o| opp_ok(o) && !taken[o]) else { continue };
        let d_anchor = mark_distance(i, o);
        let back = ctx.slot(mem.slot_of[i]).is_some_and(|s| s.role.is_back_line());
        let runner = back && line_p != 0 && ctx.prog(opps[o].pos.x) < line_p;
        let keep = if runner {
            players[i].pos.dist(opps[o].pos) <= Fp::from_milli(RUNNER_TRACK_MM) && !covered(o, i)
        } else {
            d_anchor <= zone.mul(Fp::from_milli(1_350))
        };
        if keep {
            new_mark[i] = o as u8;
            new_ticks[i] = mem.mark_ticks[i].saturating_add(1);
            taken[o] = true;
        }
    }
    // (b) Free opponents by danger: value (closeness to our goal of the 1 s look-ahead point, central
    //     bonus) x reachability (closeness to the ball).
    let mut free_opps: Vec<(i64, usize)> = (1..opps.len())
        .filter(|&o| opp_ok(o) && !taken[o])
        .map(|o| {
            let look = opps[o].pos + opps[o].vel;
            let value = (1_000 - ctx.prog(look.x) * 1_000 / ctx.len).clamp(0, 1_000)
                + if ctx.yf(look.y).abs() < ctx.half_wid / 3 { 200 } else { 0 };
            let reach = 15_000_000 / (15_000 + look.dist(ball_xy).to_milli());
            (-(value * reach / 1_000), o)
        })
        .collect();
    free_opps.sort_unstable();
    for &(_, o) in &free_opps {
        let mut best: Option<(Fp, usize)> = None;
        for i in 1..n {
            if !eligible[i] || new_mark[i] != AI_NONE {
                continue;
            }
            let d = mark_distance(i, o);
            if d <= zone && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
        if let Some((_, i)) = best {
            new_mark[i] = o as u8;
            new_ticks[i] = 0;
            taken[o] = true;
        }
    }
    // (c) After the dwell, an incumbent may switch to a still-free opponent 3 m closer.
    for i in 1..n {
        let Some(cur) = plan_idx(new_mark[i]) else { continue };
        if new_ticks[i] < MARK_DWELL_TICKS || new_ticks[i] == 0 {
            continue;
        }
        let cd = mark_distance(i, cur);
        let mut best: Option<(Fp, usize)> = None;
        for o in 1..opps.len() {
            if opp_ok(o) && !taken[o] {
                let d = mark_distance(i, o);
                if d <= zone && d + Fp::from_milli(MARK_INCUMBENT_MM) < cd && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, o));
                }
            }
        }
        if let Some((_, o)) = best {
            taken[cur] = false;
            taken[o] = true;
            new_mark[i] = o as u8;
            new_ticks[i] = 0;
        }
    }
    // Exchange both assignments together once each defender has a clearly
    // shorter route. A momentary overlap or a feint cannot trigger a swap.
    if state.box_handoffs {
        for i in 1..n {
            let Some(a) = plan_idx(new_mark[i]).filter(|&o| in_box_lane(o)) else { continue };
            if new_ticks[i] < MARK_DWELL_TICKS { continue; }
            for j in i + 1..n {
                let Some(b) = plan_idx(new_mark[j]).filter(|&o| in_box_lane(o)) else { continue };
                if new_ticks[j] < MARK_DWELL_TICKS { continue; }
                let improves = |d: usize, old: usize, next: usize| {
                    let distance = players[d].pos.dist(opps[next].pos);
                    distance <= zone && distance + Fp::from_milli(MARK_INCUMBENT_MM / 2)
                        < players[d].pos.dist(opps[old].pos)
                };
                if improves(i, a, b) && improves(j, b, a) {
                    new_mark.swap(i, j);
                    new_ticks[i] = 0;
                    new_ticks[j] = 0;
                    break;
                }
            }
        }
    }
    mem.mark_of = new_mark;
    mem.mark_ticks = new_ticks;
    assign_move_classes(state, side, mem);
    mem.plan_tick = tick.wrapping_add(1);
}

/// Depth of the cover behind the presser on the reference pitch (`MatchFormat::spacing`).
const COVER_DEPTH_MM: i64 = 6_500;

/// A controlled player within this distance of the cover point while an AI teammate presses is
/// the cover (no AI cover is elected) [estimate: about one stride beyond the 2.2 m engager gap].
const USER_COVER_MM: i64 = 3_000;

/// The cover point behind whoever presses: halfway between the ball and the presser, 6.5 m toward
/// our goal with ten outfielders on 105 x 68 m, scaled by the space per outfielder.
fn cover_point(ctx: &ShapeCtx, ball_xy: Vec2, pressing_pos: Vec2) -> Vec2 {
    let own_goal = ctx.world(0, 0);
    let depth = Fp::from_milli(ctx.fmt.spacing(COVER_DEPTH_MM));
    ball_xy.lerp(pressing_pos, Fp::HALF) + (own_goal - ball_xy).normalize_or_zero().scale(depth)
}

/// The best (up to two) receiver lanes from opponent carrier `ci` for the counter-press closers:
/// receivers within 25 m ranked by distance minus half their progress toward our goal; a lane in
/// `prev` stays while it is within 3 m of the best score.
fn best_lanes(ctx: &ShapeCtx, state: &MatchState, side: TeamSide, ci: usize, prev: &[u8; 2]) -> Vec<usize> {
    let opps = &state.players[side.opponent().index()];
    let c = opps[ci].pos;
    let c_p = ctx.prog(c.x);
    let mut cands: Vec<(i64, usize)> = opps
        .iter()
        .enumerate()
        .skip(1)
        .filter(|&(o, op)| {
            o != ci
                && !op.sent_off
                && op.pos.dist(c) <= Fp::from_milli(25_000)
                // Only lanes toward our goal (receivers no more than 3 m behind the carrier): a
                // closer on a back-pass lane stood ahead of the ball.
                && ctx.prog(op.pos.x) <= c_p + 3_000
        })
        .map(|(o, op)| {
            let mut score = op.pos.dist(c).to_milli() - (c_p - ctx.prog(op.pos.x)) / 2;
            if prev.contains(&(o as u8)) {
                score -= 3_000;
            }
            (score, o)
        })
        .collect();
    cands.sort_unstable();
    cands.into_iter().take(2).map(|(_, o)| o).collect()
}

/// Defensive-shape anchor `players[side][idx]` currently owns (public for metrics and tests).
pub fn defensive_shape_anchor(state: &MatchState, side: TeamSide, idx: usize) -> Vec2 {
    let ctx = ShapeCtx::new(state, side);
    let (slot, ref_ball, slot_of, rest) = {
        let mems = state.ai_memory.borrow();
        let m = &mems[side.index()];
        (m.slot_of.get(idx).copied().unwrap_or(AI_NONE), m.ref_ball, m.slot_of.clone(), m.rest_offence)
    };
    match ctx.slot(slot) {
        Some(s) => {
            let fm = front_mode(&ctx, state, &slot_of, rest, slot as usize);
            slot_pos(&ctx, &defend_block(&ctx, state, ref_ball, false), &s, false, fm)
        }
        None => world_anchor_for_player(state, side, idx, Fp::ZERO),
    }
}

/// The AI outfielder currently committed to pressing for `side`, if any (metrics and tests).
pub fn committed_presser(state: &MatchState, side: TeamSide) -> Option<usize> {
    let p = state.ai_memory.borrow()[side.index()].presser;
    (p != AI_NONE).then_some(p as usize)
}

/// Current AI team phase (`AI_PHASE_*`) for `side` (public for metrics and tests).
pub fn team_phase(state: &MatchState, side: TeamSide) -> u8 {
    state.ai_memory.borrow()[side.index()].phase
}

/// Formation-slot anchor `players[side][idx]` owns in the current phase's block, before role
/// refinements, spacing and yield (public for metrics and tests).
pub fn shape_slot_anchor(state: &MatchState, side: TeamSide, idx: usize) -> Vec2 {
    let ctx = ShapeCtx::new(state, side);
    let (slot, ref_ball, phase, slot_of, rest) = {
        let mems = state.ai_memory.borrow();
        let m = &mems[side.index()];
        (m.slot_of.get(idx).copied().unwrap_or(AI_NONE), m.ref_ball, m.phase, m.slot_of.clone(), m.rest_offence)
    };
    match ctx.slot(slot) {
        Some(s) => {
            let (blk, attacking) = phase_block(&ctx, state, ref_ball, phase);
            let fm = front_mode(&ctx, state, &slot_of, rest, slot as usize);
            slot_pos(&ctx, &blk, &s, attacking, fm)
        }
        None => world_anchor_for_player(state, side, idx, Fp::ZERO),
    }
}

// -------------------------------------------------------------------------------------------------
// Exclusivity layer (see `docs/exclusivity-layer.md`): one chaser per team, engager cap, one runner
// per destination, teammate yield radius, off-ball cruise speed, keeper-defender arbitration and
// movement priority classes. All decisions are made once per side per tick inside the team plan
// and stored in `TeamAiMemory`, so the read-outs below are cheap and deterministic.
// -------------------------------------------------------------------------------------------------

/// Challengers to an incumbent chaser are evaluated no more often than every 8 ticks (133 ms).
const CHASER_EVAL_PERIOD: u32 = 8;
/// GRF designated-player smoothing: `(best + K) / (incumbent + K) < 0.8` with `K` = 500 ms.
const CHASER_RATIO_K: u32 = 30;
/// agent2d contest rule `self <= 3 || self < opp + 3` in 100 ms cycles, converted to 60 Hz ticks.
const CHASE_CONTEST_TICKS: u32 = 18;
/// An incumbent chaser keeps the ball until the opponent is clearly first by this many ticks.
const CHASE_RELEASE_TICKS: u32 = 30;
/// Chaser-ranking preference for the controlled player of either side (ticks): his user counts as
/// the chaser while about as fast as the best AI teammate (the round-4 human rule's 6 ticks; the
/// CPU's old bonus was 4).
const USER_CHASE_PREF_TICKS: u32 = 6;
/// Off-ball cruise speed of an uninvolved (class 3) player: 70% of top (sprint) speed.
const CRUISE_TOP_SPEED_PM: i64 = 700;
/// Off-ball jog: 48% of the sprint top speed (about 4.3 m/s, the futsal high-intensity threshold of
/// 15.5 km/h, Castagna et al. 2009) to a target within [`JOG_NEAR_MM`], rising to the cruise for a
/// target [`JOG_FAR_MM`] away.
const JOG_SPEED_PM: i64 = 480;
const JOG_NEAR_MM: i64 = 6_000;
const JOG_FAR_MM: i64 = 16_000;

/// The keeper is committed to a loose ball (Collect / CrossClaim / Sweep, or a human-held rush).
pub fn keeper_committed(state: &MatchState, side: TeamSide) -> bool {
    if state.ball.owner.is_some() {
        return false;
    }
    match state.gk_brain[side.index()].scenario {
        GkScenario::HumanRush if state.defensive_handoffs => {
            // Use the same decision for movement priority and the keeper corridor.
            state.ai_memory.try_borrow().map_or(true, |mems| {
                let m = &mems[side.index()];
                !plan_is_fresh(state, m) || m.keeper_claim
            })
        }
        GkScenario::Collect | GkScenario::CrossClaim | GkScenario::Sweep | GkScenario::HumanRush => true,
        _ => false,
    }
}

/// `true` when `best` beats `incumbent` by the GRF ratio rule `(best + K) / (incumbent + K) < 0.8`.
#[inline]
const fn clearly_better(best: u32, incumbent: u32) -> bool {
    (best as u64 + CHASER_RATIO_K as u64) * 10 < (incumbent as u64 + CHASER_RATIO_K as u64) * 8
}

/// A human-controlled player is "closing" when he is on the ball or running at >= 2 m/s toward his
/// intercept point.
fn human_closing(p: &PlayerState, intercept: Vec2, ball: Vec2) -> bool {
    p.pos.dist(ball) <= Fp::from_milli(2_500)
        || p.vel.dot((intercept - p.pos).normalize_or_zero()) >= Fp::from_milli(2_000)
}

/// Elects at most one loose-ball chaser for `side` and stores it in `mem.chaser` / `mem.chaser_pt`.
///
/// - Ball owned, or the keeper committed to it: no chaser (`keeper_claim` records the second case).
/// - Our own pass in flight: the intended receiver is the chaser.
/// - The controlled player (either side: his user is the person's pad or the CPU's virtual user)
///   is a candidate with a `USER_CHASE_PREF_TICKS` preference (about as fast as the best AI
///   teammate), and keeps the role while he is closing and not clearly beaten (GRF ratio rule).
/// - Otherwise the best intercept time wins if contested (agent2d: `t <= 18` or `t < opp + 18`
///   ticks); the incumbent keeps the role unless a challenger is clearly better (ratio < 0.8,
///   checked every `CHASER_EVAL_PERIOD` ticks) or the opponent is first by `CHASE_RELEASE_TICKS`.
fn elect_chaser(
    state: &MatchState,
    side: TeamSide,
    mem: &mut TeamAiMemory,
    controlled: usize,
    role_cost: impl Fn(u8) -> u32,
) {
    let players = &state.players[side.index()];
    let n = players.len();
    let tick = state.tick;
    let ball_xy = state.ball.pos.xy();
    let prev = mem.chaser;
    let mut chosen: u8 = 0;
    let mut chosen_pt = ball_xy;
    let mut eval_now = false;
    mem.keeper_claim = false;
    if state.ball.owner.is_none() {
        let receiver = state.ball.pass_in_flight.as_ref().and_then(|pf| {
            (pf.team == side && pf.intended_receiver_idx > 0 && pf.intended_receiver_idx < n)
                .then_some(pf.intended_receiver_idx)
                .filter(|&r| !players[r].sent_off)
        });
        let waypoints = sample_ball_3d_waypoints(state);
        // Rush still moves the keeper. Give him an exclusive path only if
        // a teammate cannot play the ball at least one sample earlier.
        let claim = if state.defensive_handoffs && state.gk_brain[side.index()].scenario == GkScenario::HumanRush {
            let geo = GkGeo::new(state, side);
            read_loose_ball(state, side, &geo, &waypoints, 0, Fp::from_milli(2_250), |_| true)
                .is_some_and(|race| race.gk_t <= race.mate_t)
        } else {
            keeper_committed(state, side)
        };
        if claim {
            mem.keeper_claim = true;
        } else if let Some(r) = receiver {
            chosen = r as u8;
            chosen_pt = best_intercept_from_waypoints(&players[r], &waypoints, false).0;
        } else {
            let user = controlled > 0 && controlled < n && !players[controlled].sent_off;
            // Interception read (defending intelligence): on an opponent's pass in flight the level
            // sets how readily a defender steps in to cut it out (FIFA 12: from Professional "the
            // computer actually starts to move players to intercept ... whereas leaves them walking
            // about for Semi"); any other loose ball keeps the fixed contest window.
            let opp_pass = state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team != side);
            let profile = level_profile(side_ai_level(state, side));
            let contest = if opp_pass { profile.intercept_contest_ticks } else { CHASE_CONTEST_TICKS };
            let pass_age = state.ball.pass_in_flight.as_ref()
                .filter(|pf| state.five_defensive_reads && pf.team != side)
                .map_or(u32::MAX, |pf| tick.saturating_sub(pf.launched_tick));
            let manual = user && cpu_side_profile(state, side).is_none();
            // Candidates: every outfielder, the controlled player (either side) with the user's
            // `USER_CHASE_PREF_TICKS` preference (the old human rule "about as fast as the best AI
            // teammate"), under the same contest gate and GRF hysteresis as everyone, so the role
            // does not follow the auto-switch back and forth.
            let mut best: Option<(u32, usize)> = None;
            let mut best_ai: Option<u32> = None;
            let mut incumbent_time = 0;
            let mut best_time = 0;
            let mut inc_cost: Option<u32> = None;
            for (i, p) in players.iter().enumerate().skip(1) {
                if p.sent_off {
                    continue;
                }
                // A new run after a pass behind the defender needs a shoulder
                // check. Keep existing pursuits, manual input and blocks in reach.
                if pass_age < 14 && i as u8 != prev && !(manual && i == controlled) {
                    let to_ball = ball_xy - p.pos;
                    let distance = to_ball.len();
                    if distance > Fp::from_milli(1_500)
                        && Vec2::from_bam(p.facing_bam, Fp::ONE).dot(to_ball) < Fp(-distance.0 / 2)
                    {
                        let rating = (70 - i32::from(p.attributes.reactions())).clamp(-30, 30);
                        let delay = 3 + i32::from(profile.cp_react_ticks) / 2 + rating / 14;
                        if pass_age < delay.clamp(3, 14) as u32 {
                            continue;
                        }
                    }
                }
                let t = best_intercept_from_waypoints(p, &waypoints, false).1;
                let mut c = t + role_cost(mem.slot_of.get(i).copied().unwrap_or(AI_NONE));
                if user && i == controlled {
                    c = c.saturating_sub(USER_CHASE_PREF_TICKS);
                } else if best_ai.is_none_or(|bc| c < bc) {
                    best_ai = Some(c);
                }
                if best.is_none_or(|(bc, _)| c < bc) {
                    best_time = t;
                    best = Some((c, i));
                }
                if i as u8 == prev {
                    incumbent_time = t;
                    inc_cost = Some(c);
                }
            }
            let mut opp_best = u32::MAX / 4;
            for (oi, op) in state.players[side.opponent().index()].iter().enumerate() {
                if !op.sent_off {
                    opp_best = opp_best.min(best_intercept_from_waypoints(op, &waypoints, oi == 0).1);
                }
            }
            let due = mem.chaser_eval_tick == 0
                || tick.wrapping_sub(mem.chaser_eval_tick.wrapping_sub(1)) >= CHASER_EVAL_PERIOD;
            // A controlled player who holds the role and is visibly going for the ball (closing)
            // keeps it unless an AI teammate is clearly better: his user is acting on it.
            let user_keeps = user && prev as usize == controlled && {
                let hp = &players[controlled];
                let (h_pt, h_t) = best_intercept_from_waypoints(hp, &waypoints, false);
                human_closing(hp, h_pt, ball_xy) && !clearly_better(best_ai.unwrap_or(u32::MAX / 4), h_t)
            };
            if user_keeps {
                chosen = controlled as u8;
                chosen_pt = smooth_ball_intercept(&players[controlled], &waypoints);
            } else if let Some((best_c, best_i)) = best {
                // On a lost race, evaluate the replacement immediately under
                // the same difficulty gate as a fresh interception.
                let released = inc_cost.is_some_and(|ic| ic > CHASE_CONTEST_TICKS && ic >= opp_best + CHASE_RELEASE_TICKS);
                // Switching control and role costs can reorder two players
                // even if the second cannot beat the first to the ball.
                // A second late defender should hold his lane rather than
                // abandon it to lose the same race. Use the first touch
                // window only when electing the initial challenger.
                let faster = !state.five_defensive_reads
                    || (best_time <= opp_best && clearly_better(best_time, incumbent_time));
                chosen = match inc_cost.filter(|_| !released) {
                    None if released && !state.defensive_handoffs => 0,
                    // Give the new chaser time to turn. A fresh pass can
                    // still demand an immediate interception.
                    None if released && state.five_defensive_reads && pass_age > 1 && !faster => 0,
                    None if released && state.five_defensive_reads && pass_age > 1 && !due => prev,
                    Some(ic) => {
                        if due {
                            eval_now = true;
                        }
                        if due && faster && best_i as u8 != prev && clearly_better(best_c, ic) {
                            best_i as u8
                        } else {
                            prev
                        }
                    }
                    None if best_c <= contest || best_c < opp_best + contest => {
                        eval_now = true;
                        best_i as u8
                    }
                    None => 0,
                };
                if chosen != 0 {
                    chosen_pt = smooth_ball_intercept(&players[chosen as usize], &waypoints);
                }
            }
        }
    }
    if chosen != prev {
        mem.chaser_ticks = 0;
        eval_now = chosen != 0;
    } else {
        mem.chaser_ticks = mem.chaser_ticks.saturating_add(1);
    }
    if chosen == 0 {
        mem.chaser_eval_tick = 0;
    } else if eval_now {
        mem.chaser_eval_tick = tick.wrapping_add(1);
    }
    mem.chaser = chosen;
    mem.chaser_pt = chosen_pt;
}

/// Baseline movement priority class per player for this tick (refined per player by
/// `outfield_shape_intent`): 0 = carrier / elected chaser / committed or ball-holding keeper,
/// 1 = presser, lane-closers / second man, cover and the teammate-contain mate, 2 = everyone else.
/// The controlled player of either side has no class of his own: 0 with the ball or as the chaser,
/// 2 otherwise (the human's round-4 class 1, applied to the CPU's controlled player too, made his
/// AI teammates yield to him and raised CPU-versus-CPU side flips by 7-13 % in 5v5).
fn assign_move_classes(state: &MatchState, side: TeamSide, mem: &mut TeamAiMemory) {
    let n = state.players[side.index()].len();
    for i in 0..n {
        let c = if state.ball.owner == Some((side, i)) || (i != 0 && i as u8 == mem.chaser) {
            0
        } else if i == 0 {
            if mem.keeper_claim { 0 } else { 2 }
        } else if i as u8 == mem.presser
            || i as u8 == mem.second_presser
            || i as u8 == mem.third_presser
            || i as u8 == mem.contain_mate
            || i as u8 == mem.cover
        {
            1
        } else {
            2
        };
        mem.move_class[i] = c;
    }
}

#[inline]
fn plan_is_fresh(state: &MatchState, m: &TeamAiMemory) -> bool {
    matches!(state.phase, MatchPhase::OpenPlay)
        && (m.plan_tick == state.tick.wrapping_add(1) || m.plan_tick == state.tick)
}

/// The CPU's virtual user goes for a loose ball with its controlled player only when the chase is
/// one it can contest, by the same agent2d gate the plan applies to an AI chaser (`t <= 18` or
/// `t < t_opp + contest` ticks, the level's interception read on an opponent's pass), and keeps an
/// incumbent chase until the opponent is first by `CHASE_RELEASE_TICKS`. The plan lets the
/// controlled player of either side count as the chaser without that gate, because a person
/// decides for himself; the virtual user decides like a sensible one.
fn user_chase_contestable(state: &MatchState, side: TeamSide, idx: usize) -> bool {
    let waypoints = sample_ball_3d_waypoints(state);
    let t = best_intercept_from_waypoints(&state.players[side.index()][idx], &waypoints, false).1;
    let mut opp_best = u32::MAX / 4;
    for (oi, op) in state.players[side.opponent().index()].iter().enumerate() {
        if !op.sent_off {
            opp_best = opp_best.min(best_intercept_from_waypoints(op, &waypoints, oi == 0).1);
        }
    }
    let opp_pass = state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team != side);
    let contest = if opp_pass {
        level_profile(side_ai_level(state, side)).intercept_contest_ticks
    } else {
        CHASE_CONTEST_TICKS
    };
    let incumbent = state.ai_memory.try_borrow().is_ok_and(|m| {
        let m = &m[side.index()];
        m.chaser as usize == idx && m.chaser_ticks > 0
    });
    if incumbent {
        !(t > CHASE_CONTEST_TICKS && t >= opp_best + CHASE_RELEASE_TICKS)
    } else {
        t <= CHASE_CONTEST_TICKS || t < opp_best + contest
    }
}

/// The one outfielder elected to chase the loose ball for `side` (the controlled player of either
/// side when he counts as the chaser), or `None` (ball owned, keeper committed, or nobody contests it).
pub fn elected_chaser(state: &MatchState, side: TeamSide) -> Option<usize> {
    if state.ball.owner.is_some() || keeper_committed(state, side) {
        return None;
    }
    let mems = state.ai_memory.try_borrow().ok()?;
    let m = &mems[side.index()];
    (plan_is_fresh(state, m) && m.chaser != 0).then_some(m.chaser as usize)
}

/// Movement priority class of `players[side][idx]` for local avoidance (lower = higher priority):
///
/// - `0`: the ball carrier, the elected chaser, or the keeper while committed to a loose ball;
///   never yields to teammates.
/// - `1`: an engager (presser, second presser, cover, teammate-contain mate).
/// - `2`: a tactical mover (recovery run, reserved attacking run, marking, far from his slot).
/// - `3`: idle, cruising to his slot, or yielding (most yielding).
///
/// Reads the tick's team plan only (no recomputation). Outside open play, or before the side has
/// been planned this tick, it returns `2` for everyone but the carrier.
pub fn move_priority(state: &MatchState, side: TeamSide, idx: usize) -> u8 {
    let players = &state.players[side.index()];
    if idx >= players.len() || players[idx].sent_off {
        return 3;
    }
    if state.ball.owner == Some((side, idx)) {
        return 0;
    }
    if idx == 0 {
        return if keeper_committed(state, side) { 0 } else { 2 };
    }
    let Ok(mems) = state.ai_memory.try_borrow() else {
        return 2;
    };
    let m = &mems[side.index()];
    if !plan_is_fresh(state, m) {
        return 2;
    }
    if m.chaser as usize == idx && !keeper_committed(state, side) && state.ball.owner.is_none() {
        return 0;
    }
    m.move_class.get(idx).copied().map_or(2, |c| c.max(1))
}

/// Chaser intercept anti-dither (UvA Trilearn `WorldModelPredict`: keep the previous intercept
/// unless the new one moved materially [code]): a new intercept point closer than
/// `min(0.4 m, 15% of the distance to it)` to the previous tick's accepted point is not taken
/// (0.4 m = one body radius, the WA1 re-target deadband [estimate]); the 15% bound keeps the
/// heading error under ~9 degrees as the chaser closes in.
const CHASE_DEADBAND_MM: i64 = 400;
const CHASE_DEADBAND_REL_MILLI: i64 = 150;
/// Attack-the-ball mode (aim 3 ticks ahead) enters within 1.5 m of a low ball and, with
/// hysteresis, leaves beyond 1.9 m [estimate], so the chase point does not toggle between the
/// two predictors at the boundary.
const CHASE_NEAR_ENTER_MM: i64 = 1_500;
const CHASE_NEAR_EXIT_MM: i64 = 1_900;

/// Loose-ball chase for the elected AI chaser: slide along the ball path (continuous intercept),
/// attack the ball itself once on top of it. The accepted point is remembered per player
/// (`steer_chase_*`, hashed) so it only moves when the new intercept moved materially; a second
/// call on the same tick returns the same point.
/// Throttle (share of top speed, no sprint) a loose-ball chaser brakes to when the ball lies
/// inside his turning circle: a desired speed of about 2.9 m/s at pace 70, under the 4.5 m/s
/// free-turn floor, so he can turn onto it.
const ARRIVE_BRAKE_THROTTLE_PM: i64 = 400;

/// Arrival on a loose ball (Reynolds, "Steering Behaviors For Autonomous Characters", GDC 1999:
/// seek "will pass through the target, and then turn back for another try", arrival slows inside a
/// radius). Above the free-turn speed a body's heading turns at most `grip / v`
/// (`limit_turn_rate`), so its turning circle has radius `v^2 / grip` (1.35 m at 6 m/s, Agility
/// 70). A target inside the circle on its side cannot be reached at this speed: a chaser that keeps
/// sprinting at it circles it at that radius, just outside control reach, and two opposing chasers
/// doing so can hold a loose ball for minutes. Returns `true` when `target` lies inside that circle,
/// so the chaser brakes (no sprint, [`ARRIVE_BRAKE_THROTTLE_PM`]) and turns onto it, as a player
/// does when the ball runs inside his stride. The callers apply it only in the chase's near zone
/// (the ball itself within 1.5 m, no higher than 0.9 m): braking for an intercept point further
/// along a pass turned the chaser across opponents' runs off the ball and more than doubled the
/// impeding calls (`docs/loose-ball-orbit.md`). The same rule for every chaser, CPU or auto-pilot.
fn loose_ball_inside_turn(me: &PlayerState, target: Vec2) -> bool {
    let sp = me.vel.len().to_milli();
    if sp <= crate::avoidance::TURN_FREE_BELOW_MM_S {
        return false;
    }
    let r = Fp::from_milli(sp * sp / crate::avoidance::turn_grip_mm_s2(&me.attributes).max(1));
    let vh = me.vel.normalize_or_zero();
    let left = Vec2::new(-vh.y, vh.x);
    let n = if left.dot(target - me.pos) >= Fp::ZERO { left } else { -left };
    (me.pos + n.scale(r)).dist(target) < r
}

fn chase_intent(state: &MatchState, side: TeamSide, idx: usize) -> AiMoveIntent {
    let p = &state.players[side.index()][idx];
    let tick = state.tick;
    let count = state.players[side.index()].len();
    let (prev_pt, prev_tick, prev_near) = {
        let mut mems = state.ai_memory.borrow_mut();
        let m = &mut mems[side.index()];
        m.ensure_len(count);
        (m.steer_chase_pt[idx], m.steer_chase_tick[idx], m.steer_chase_near[idx] != 0)
    };
    let chase_pt = if prev_tick == tick && tick != 0 {
        prev_pt
    } else {
        let continuous = prev_tick != 0 && prev_tick.wrapping_add(1) == tick;
        let near_lim = if continuous && prev_near {
            CHASE_NEAR_EXIT_MM
        } else {
            CHASE_NEAR_ENTER_MM
        };
        let near = p.pos.dist(state.ball.pos.xy()) <= Fp::from_milli(near_lim)
            && state.ball.pos.z <= Fp::from_milli(900);
        let raw = if near {
            predict_ball_xy_at_ticks(state, 3)
        } else {
            smooth_ball_intercept(p, &sample_ball_3d_waypoints(state))
        };
        let band = Fp::from_milli(CHASE_DEADBAND_MM)
            .min(raw.dist(p.pos).mul(Fp::from_milli(CHASE_DEADBAND_REL_MILLI)));
        let pt = if continuous && near == prev_near && raw.dist(prev_pt) <= band {
            prev_pt
        } else {
            raw
        };
        let mut mems = state.ai_memory.borrow_mut();
        let m = &mut mems[side.index()];
        m.steer_chase_pt[idx] = pt;
        m.steer_chase_tick[idx] = tick;
        m.steer_chase_near[idx] = u8::from(near);
        pt
    };
    // Arrival only in the near zone, where the target is the ball itself (not an intercept
    // point further along a pass): `loose_ball_inside_turn`.
    let near_now = state.ai_memory.borrow()[side.index()].steer_chase_near[idx] != 0;
    let brake = state.ball.owner.is_none() && near_now && loose_ball_inside_turn(p, chase_pt);
    let dir = (chase_pt - p.pos).normalize_or_zero();
    AiMoveIntent {
        move_dir: if brake { dir.scale(Fp::from_milli(ARRIVE_BRAKE_THROTTLE_PM)) } else { dir },
        sprint: !brake,
        jockey: false,
        trigger_dive: None,
    }
}

/// Closest point to `pt` on the segment `a..b`.
fn closest_on_segment(a: Vec2, b: Vec2, pt: Vec2) -> Vec2 {
    let ab = b - a;
    let len = ab.len();
    if len <= Fp::from_milli(5) {
        return a;
    }
    let dir = ab.normalize_or_zero();
    a + dir.scale((pt - a).dot(dir).clamp(Fp::ZERO, len))
}

/// Konami US 2010/0240429 teammate yield: a `target` within `r` of the reserved segment `a..b`
/// (the carrier's near-term path or the chaser's run) moves outward along the radial from the
/// nearest path point through the teammate's current position, to `r + l * (1 - d / r)` (continuous
/// at `d = r`, at least `r`). If that radial runs along the path (or off the pitch) the
/// perpendicular on the teammate's side is used instead (the patent's rotation by theta).
#[allow(clippy::too_many_arguments)]
pub fn yield_target(a: Vec2, b: Vec2, target: Vec2, mate_pos: Vec2, r: Fp, l: Fp, half_len: Fp, half_wid: Fp) -> Option<Vec2> {
    yield_target_sided(a, b, target, mate_pos, r, l, half_len, half_wid, 0).map(|(t, _)| t)
}

/// [`yield_target`] with a sticky side (round 4): `sticky` (`+1` / `-1`, `0` = free) is the side of
/// the path (sign of the left-hand perpendicular) chosen earlier in this yield episode; a radial
/// that now points to the other side (the teammate crossed the path line) is replaced by the
/// perpendicular on the sticky side, so the yield cannot flip sides mid-episode. Returns the target
/// and the side used.
#[allow(clippy::too_many_arguments)]
fn yield_target_sided(
    a: Vec2,
    b: Vec2,
    target: Vec2,
    mate_pos: Vec2,
    r: Fp,
    l: Fp,
    half_len: Fp,
    half_wid: Fp,
    sticky: i8,
) -> Option<(Vec2, i8)> {
    let closest = closest_on_segment(a, b, target);
    let d = target.dist(closest);
    if d >= r {
        return None;
    }
    let push = r + l.mul(Fp::ONE - d.div(r));
    let inside = |q: Vec2| q.x.abs() <= half_len - Fp::from_milli(1_500) && q.y.abs() <= half_wid - Fp::from_milli(1_500);
    let clear = |q: Vec2| closest_on_segment(a, b, q).dist(q) >= r - Fp::from_milli(2);
    let path = b - a;
    let path_dir = if path.len() > Fp::from_milli(5) {
        path.normalize_or_zero()
    } else {
        (target - a).normalize_or_zero()
    };
    let perp = Vec2::new(-path_dir.y, path_dir.x);
    let side_of = |v: Vec2| -> i8 { if perp.dot(v) >= Fp::ZERO { 1 } else { -1 } };
    let mut radial = mate_pos - closest;
    if radial.len() < Fp::from_milli(200) {
        radial = target - closest;
    }
    if radial.len() >= Fp::from_milli(200) && (sticky == 0 || side_of(radial) == sticky) {
        let cand = closest + radial.normalize_or_zero().scale(push);
        if clear(cand) && inside(cand) {
            return Some((cand, side_of(radial)));
        }
    }
    // Perpendicular to the path, on the side the teammate is on (lateral fallback), or the sticky side.
    let side_ref = if (mate_pos - a).len() > Fp::from_milli(50) { mate_pos - a } else { target - a };
    let sg = if sticky != 0 { sticky } else { side_of(side_ref) };
    let sgn = Fp::from_int(i32::from(sg));
    let c1 = closest + perp.scale(sgn.mul(push));
    if inside(c1) || perp == Vec2::ZERO {
        return Some((c1, sg));
    }
    Some((closest - perp.scale(sgn.mul(push)), -sg))
}

/// Re-target deadband of the committed target (m): one body radius [estimate].
const RETARGET_DEADBAND: Fp = Fp::from_milli(400);
/// Alpha-beta target filter beta (alpha is the role's low-pass gain, 0.12-0.32 for shape) [estimate].
const TARGET_BETA: Fp = Fp::from_milli(20);
/// A yielding player's filtered target is kept this far (m) beyond the yield radius, so the arrive
/// dead zone does not leave him inside it [estimate].
const YIELD_TARGET_MARGIN: Fp = Fp::from_milli(500);
/// Cap of the filter's target velocity estimate (m per tick; 7.2 m/s) [estimate].
const TARGET_VEL_CAP: Fp = Fp::from_milli(120);
/// The curved-run bend side holds for this many ticks after it was last applied [estimate].
const BEND_HOLD_TICKS: u32 = 30;

/// Cross-cutting target memory (round 4): every intent path that bypasses the shape low-pass (pass
/// receiver, non-open-play drift, teammate contain, loose-ball chase) records the point it moves
/// toward as the player's committed target, so returning to `outfield_shape_intent` continues the
/// low-pass from there instead of snapping, and `reserve_destination` sees a live reservation.
fn note_intent_target(state: &MatchState, side: TeamSide, idx: usize, pt: Vec2, sprint: bool) {
    let Ok(mut mems) = state.ai_memory.try_borrow_mut() else {
        return;
    };
    let m = &mut mems[side.index()];
    if idx < m.target.len() && idx < m.target_tick.len() && idx < m.flags.len() {
        m.target[idx] = pt;
        m.target_tick[idx] = state.tick;
        m.flags[idx] = u8::from(sprint) * FLAG_SPRINT;
    }
}

/// Per-player slice of the round-4 attacking-support memory (`TeamAiMemory::sup_*`, sticky side
/// signs, the alpha-beta target filter), read at the start of `outfield_shape_intent` and written
/// back together with the smoothed target. Run roles are written by the run arbiter only.
#[derive(Clone, Copy, Debug)]
struct UMem {
    sup_kind: u8,
    sup_since: u32,
    sup_eval: u32,
    sup_pt: Vec2,
    sup_carrier: u8,
    sup_nudge: i8,
    yield_sign: i8,
    gk_yield_sign: i8,
    bend_sign: i8,
    bend_tick: u32,
    res_yield: u8,
    tgt_vel: Vec2,
    tgt_raw: Vec2,
    /// The attacking branch ran this tick (otherwise the support commitment is dropped).
    touched: bool,
}

impl UMem {
    fn read(m: &TeamAiMemory, idx: usize) -> Self {
        Self {
            sup_kind: m.sup_kind.get(idx).copied().unwrap_or(AI_NONE),
            sup_since: m.sup_since.get(idx).copied().unwrap_or(0),
            sup_eval: m.sup_eval.get(idx).copied().unwrap_or(0),
            sup_pt: m.sup_pt.get(idx).copied().unwrap_or(Vec2::ZERO),
            sup_carrier: m.sup_carrier.get(idx).copied().unwrap_or(AI_NONE),
            sup_nudge: m.sup_nudge.get(idx).copied().unwrap_or(0),
            yield_sign: m.yield_sign.get(idx).copied().unwrap_or(0),
            gk_yield_sign: m.gk_yield_sign.get(idx).copied().unwrap_or(0),
            bend_sign: m.bend_sign.get(idx).copied().unwrap_or(0),
            bend_tick: m.bend_tick.get(idx).copied().unwrap_or(0),
            res_yield: m.res_yield.get(idx).copied().unwrap_or(AI_NONE),
            tgt_vel: m.tgt_vel.get(idx).copied().unwrap_or(Vec2::ZERO),
            tgt_raw: m.tgt_raw.get(idx).copied().unwrap_or(Vec2::ZERO),
            touched: false,
        }
    }

    /// Adopts support candidate `k` (restarting the dwell when it changes).
    fn set_kind(&mut self, k: u8, tick: u32) {
        self.touched = true;
        if k != self.sup_kind {
            self.sup_kind = k;
            self.sup_since = tick.wrapping_add(1);
        }
    }

    fn write(&self, m: &mut TeamAiMemory, idx: usize) {
        if idx >= m.sup_kind.len() || idx >= m.tgt_raw.len() || idx >= m.res_yield.len() || idx >= m.bend_tick.len() {
            return;
        }
        m.sup_kind[idx] = if self.touched { self.sup_kind } else { AI_NONE };
        m.sup_since[idx] = self.sup_since;
        m.sup_eval[idx] = self.sup_eval;
        m.sup_pt[idx] = self.sup_pt;
        m.sup_carrier[idx] = self.sup_carrier;
        m.sup_nudge[idx] = if self.touched { self.sup_nudge } else { 0 };
        m.yield_sign[idx] = self.yield_sign;
        m.gk_yield_sign[idx] = self.gk_yield_sign;
        m.bend_sign[idx] = self.bend_sign;
        m.bend_tick[idx] = self.bend_tick;
        m.res_yield[idx] = self.res_yield;
        m.tgt_vel[idx] = self.tgt_vel;
        m.tgt_raw[idx] = self.tgt_raw;
    }
}

// --- Scored support candidates (round 4 work area 3, `docs/attacking-support-and-runs.md`) ---

/// Candidate kinds stored in `TeamAiMemory::sup_kind`: the ball-attracted slot, eight PES ring
/// points (ahead, left, right, behind at `L`; the four diagonals at `L sqrt 2`), the nearest opponent
/// Voronoi vertex and the offside-line point.
const SUP_SLOT: u8 = 0;
const SUP_RING_FIRST: u8 = 1;
const SUP_RING_COUNT: u8 = 8;
const SUP_VORONOI: u8 = 9;
const SUP_OFFSIDE: u8 = 10;
/// A near-support point assigned by [`update_near_support`].
const SUP_NEAR: u8 = 11;
/// Ring points considered per supporter besides the incumbent: the four nearest his slot, so a
/// supporter weighs 6-8 candidates (slot + 4-5 ring + vertex + line point) [estimate].
const SUP_RING_PER_PLAYER: usize = 4;
/// A support candidate, once adopted, is held at least this long unless it becomes invalid
/// (rejected / zero score) [estimate; the report's 60-tick commitment].
const SUP_COMMIT_TICKS: u32 = 60;
/// Re-score cadence (ticks): half a lane lifetime of 0.9-1.3 s [peer-reviewed; 15-30 estimate].
pub const SUP_RESCORE_TICKS: u32 = 20;
/// Support Range `L` (mm): 14 m with ten outfielders on 105 x 68 m (the 13-24 m support band
/// [peer-reviewed]), scaled by the space per outfielder (`MatchFormat::spacing`). Diagonals sit
/// at `L sqrt 2`.
pub const SUP_RING_L_MM: i64 = 14_000;
/// sqrt 2 / 2 in permille (the diagonal components of a point at `L sqrt 2` are `L`).
const HALF_SQRT2_PM: i64 = 707;
/// Reject candidates within this distance (mm) of another teammate's reserved destination unless
/// it is the player's own slot: 10 m [peer-reviewed], scaled by the space per outfielder.
const SUP_RESERVE_EXCL_MM: i64 = 10_000;
/// A candidate may also not lie this close (mm) to where another teammate stands now (a teammate
/// whose target is elsewhere still occupies the space until he leaves) [estimate]. Absolute.
const SUP_MATE_POS_SEP_MM: i64 = 5_000;
/// Formation leash (mm): a candidate farther than this from the player's slot is not considered
/// (Konami US 9,180,371's base-position condition) [patent; distance estimate]. 18 m on the
/// reference pitch, scaled with the pitch (`MatchFormat::pitch_scaled`).
const SUP_LEASH_MM: i64 = 18_000;
/// Voronoi vertex search radius around the slot (mm): 25 m [code: Gliders2d] on the reference
/// pitch, scaled with the pitch.
const SUP_VORONOI_RANGE_MM: i64 = 25_000;
/// Pass-distance band of a ring / vertex / line candidate (mm): the analytics' option band 6-30 m.
const SUP_BALL_BAND_MM: (i64, i64) = (6_000, 30_000);
/// Average ground-pass speed for the ball's arrival time in the control race (m/s) [estimate; the
/// CPU pass scorer's 15.4 m/s].
const SUP_BALL_SPEED: Fp = Fp::from_int(15);
/// "Chance Creation passing risk" weight: a safe-option bias added to Value before the product;
/// lower values favour runs into dangerous space over safe options [official slider semantics;
/// value estimate].
pub const SUP_SAFE_BIAS: Fp = Fp::from_milli(50);
/// Final-lane check: an opponent within this distance (m) of the carrier -> target segment blocks it
/// (the analytics' open-lane test uses 1.5 m) [estimate].
const SUP_LANE_CLEAR: Fp = Fp::from_milli(1_600);
/// Score factor of a candidate whose straight lane from the carrier is blocked within
/// [`SUP_LANE_CLEAR`] [estimate].
const SUP_BLOCKED_LANE_FACTOR: Fp = Fp::from_milli(350);
/// Lateral step of the final-lane nudge (m) and the largest nudge (steps).
const SUP_NUDGE_STEP: Fp = Fp::from_milli(2_000);
const SUP_NUDGE_MAX: i8 = 2;


/// The opponents of `side` as space-race movers (keeper included).
fn opp_movers(state: &MatchState, side: TeamSide) -> Vec<crate::space::Mover> {
    state.players[side.opponent().index()]
        .iter()
        .filter(|o| !o.sent_off)
        .map(|o| crate::space::Mover::new(o.pos, o.vel))
        .collect()
}

/// Is `pt` beyond the true offside line? (`onside_x` already includes the 0.35 m margin.)
fn beyond_line(pt: Vec2, onside_x: Fp, attack_sign: i64) -> bool {
    (pt.x - onside_x).mul(Fp::from_int(attack_sign as i32)) > Fp::from_milli(350)
}

/// Geometry of support candidate `kind` for a player whose (ball-attracted) slot is `slot`, with
/// the carrier at `c`; `None` when the kind does not exist now or falls off the pitch. The Voronoi
/// vertex is recomputed only on re-score ticks (`stored` in between), so its point cannot jump
/// with the triangulation.
#[allow(clippy::too_many_arguments)]
fn sup_candidate_point(
    state: &MatchState,
    side: TeamSide,
    kind: u8,
    slot: Vec2,
    c: Vec2,
    stored: Vec2,
    fresh_vertex: bool,
) -> Option<Vec2> {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let hl = state.format.half_length() - Fp::from_milli(2_000);
    let hw = state.format.half_width() - Fp::from_milli(1_500);
    let pt = match kind {
        SUP_SLOT => slot,
        k if (SUP_RING_FIRST..SUP_RING_FIRST + SUP_RING_COUNT).contains(&k) => {
            let l = state.format.spacing(SUP_RING_L_MM);
            let s = attack_sign;
            let dg = l * HALF_SQRT2_PM * 1_414 / 1_000_000;
            let (dx, dy) = match k - SUP_RING_FIRST {
                0 => (s * l, 0),
                1 => (0, l),
                2 => (0, -l),
                3 => (-s * l, 0),
                4 => (s * dg, dg),
                5 => (s * dg, -dg),
                6 => (-s * dg, dg),
                _ => (-s * dg, -dg),
            };
            c + Vec2::from_milli(dx, dy)
        }
        SUP_VORONOI => {
            if fresh_vertex {
                let sites: Vec<Vec2> = state.players[side.opponent().index()]
                    .iter()
                    .filter(|o| !o.sent_off)
                    .map(|o| o.pos)
                    .collect();
                let range = Fp::from_milli(state.format.pitch_scaled(SUP_VORONOI_RANGE_MM));
                crate::space::nearest_voronoi_vertex(&sites, slot, range, hl, hw)?
            } else {
                stored
            }
        }
        SUP_OFFSIDE => {
            if !state.rules.offsides_enabled {
                return None;
            }
            crate::space::offside_line_point(compute_onside_limit_x(state, side), slot, hw)
        }
        _ => return None,
    };
    (pt.x.abs() <= hl && pt.y.abs() <= hw).then_some(pt)
}

/// Score of receiving at `pt` for supporter `idx` (0 = rejected): Control (his time-to-intercept
/// race against every opponent, the ball arriving at 15 m/s from the carrier) x LaneOpen (5 x 5
/// pass window) x (Value + safe bias) x pressure factor (4.6 m). Rejected: off the leash, outside
/// the 6-30 m pass band (the slot excepted), within the reservation exclusion of a teammate's live
/// destination (the slot excepted), or offside.
#[allow(clippy::too_many_arguments)]
fn sup_score(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
    kind: u8,
    pt: Vec2,
    slot: Vec2,
    c: Vec2,
    defs: &[crate::space::Mover],
    mate_targets: &[Vec2],
    mate_target_ticks: &[u32],
    chaser: u8,
) -> Fp {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let d_ball = pt.dist(c);
    if kind == SUP_SLOT {
        if d_ball < Fp::from_milli(3_000) {
            return Fp::ZERO;
        }
    } else {
        if pt.dist(slot) > Fp::from_milli(state.format.pitch_scaled(SUP_LEASH_MM)) {
            return Fp::ZERO;
        }
        if d_ball < Fp::from_milli(SUP_BALL_BAND_MM.0) || d_ball > Fp::from_milli(SUP_BALL_BAND_MM.1) {
            return Fp::ZERO;
        }
        let excl = Fp::from_milli(state.format.spacing(SUP_RESERVE_EXCL_MM));
        let carrier = state.ball.owner.and_then(|(os, oi)| (os == side).then_some(oi));
        for (j, mt) in mate_targets.iter().enumerate().skip(1) {
            if j == idx || Some(j) == carrier || j as u8 == chaser || state.players[side.index()].get(j).is_none_or(|m| m.sent_off) {
                continue;
            }
            // A teammate with no live reservation (the human-controlled player, a stale target)
            // reserves where he stands.
            let tt = mate_target_ticks.get(j).copied().unwrap_or(0);
            let live = tt != 0 && state.tick.wrapping_sub(tt) <= 1;
            let reserved = if live { *mt } else { state.players[side.index()][j].pos };
            if pt.dist(reserved) < excl
                || pt.dist(state.players[side.index()][j].pos) < Fp::from_milli(SUP_MATE_POS_SEP_MM)
            {
                return Fp::ZERO;
            }
        }
    }
    if state.rules.offsides_enabled && beyond_line(pt, compute_onside_limit_x(state, side), attack_sign) {
        return Fp::ZERO;
    }
    let p = &state.players[side.index()][idx];
    let me = crate::space::Mover::new(p.pos, p.vel);
    let ctl = crate::space::control(pt, d_ball.div(SUP_BALL_SPEED), &[me], defs);
    if ctl <= Fp::from_milli(20) {
        return Fp::ZERO;
    }
    let mut lane = crate::space::lane_open(c, pt, &crate::space::Mover::new(pt, Vec2::ZERO), defs);
    if !segment_clear(state, side, c, pt) {
        // A body in the straight lane: the pass needs a bend the window samples may not see.
        lane = lane.mul(SUP_BLOCKED_LANE_FACTOR);
    }
    let goal = Vec2::new(Fp::from_milli(attack_sign * state.format.half_length().to_milli()), Fp::ZERO);
    let value = crate::space::value_at(pt, goal) + SUP_SAFE_BIAS;
    ctl.mul(lane).mul(value).mul(crate::space::pressure_factor(pt, defs))
}

/// Scored support target for supporter `idx` while his side owns the ball (round 4). Re-scores
/// every [`SUP_RESCORE_TICKS`] (or at once when the carrier changes): the slot, the four ring
/// points nearest the slot (plus the incumbent), the nearest opponent Voronoi vertex and the
/// offside-line point; the incumbent stays for [`SUP_COMMIT_TICKS`] and then until a
/// challenger scores 1.15x higher (or at once when the incumbent is rejected). Between re-scores the committed
/// kind's geometry is followed. During our pass in flight the last committed point is held.
/// Positions are read as they stand when the player is processed (players stepped earlier this
/// tick have moved), which is fixed by the stepping order and therefore deterministic.
/// `None`: no scored candidate (GRF spacing fallback).
#[allow(clippy::too_many_arguments)]
fn support_candidate_target(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
    slot: Vec2,
    um: &mut UMem,
    mate_targets: &[Vec2],
    mate_target_ticks: &[u32],
    chaser: u8,
) -> Option<Vec2> {
    let stamp = state.tick.wrapping_add(1);
    um.touched = true;
    let Some((carrier, c)) = support_focus(state, side) else {
        // Loose ball (or the keeper on the ball): hold the last committed point for a while.
        let fresh = um.sup_kind != AI_NONE && stamp.wrapping_sub(um.sup_eval) <= 2 * SUP_RESCORE_TICKS;
        return fresh.then_some(um.sup_pt);
    };
    if carrier == idx {
        return None;
    }
    let due = um.sup_carrier != carrier as u8 || um.sup_kind == SUP_NEAR || stamp.wrapping_sub(um.sup_eval) >= SUP_RESCORE_TICKS;
    if !due {
        if um.sup_kind == AI_NONE {
            return None;
        }
        let pt = sup_candidate_point(state, side, um.sup_kind, slot, c, um.sup_pt, false);
        um.sup_pt = pt.unwrap_or(um.sup_pt);
        return pt;
    }
    // Re-score.
    let defs = opp_movers(state, side);
    let mut ring: Vec<(Fp, u8)> = (SUP_RING_FIRST..SUP_RING_FIRST + SUP_RING_COUNT)
        .filter_map(|k| sup_candidate_point(state, side, k, slot, c, Vec2::ZERO, false).map(|q| (q.dist(slot), k)))
        .collect();
    ring.sort_unstable();
    let mut kinds: Vec<u8> = vec![SUP_SLOT];
    kinds.extend(ring.iter().take(SUP_RING_PER_PLAYER).map(|&(_, k)| k));
    if (SUP_RING_FIRST..SUP_RING_FIRST + SUP_RING_COUNT).contains(&um.sup_kind) && !kinds.contains(&um.sup_kind) {
        kinds.push(um.sup_kind);
    }
    kinds.push(SUP_VORONOI);
    kinds.push(SUP_OFFSIDE);
    let same_carrier = um.sup_carrier == carrier as u8;
    let score = |k: u8, pt: Vec2| sup_score(state, side, idx, k, pt, slot, c, &defs, mate_targets, mate_target_ticks, chaser);
    let mut best: Option<(Fp, u8, Vec2)> = None;
    let mut inc: Option<(Fp, Vec2)> = None;
    for &k in &kinds {
        let Some(pt) = sup_candidate_point(state, side, k, slot, c, um.sup_pt, true) else {
            continue;
        };
        let sc = score(k, pt);
        if same_carrier && k == um.sup_kind {
            // The incumbent vertex is the stored one; the fresh vertex is its challenger.
            inc = Some(if k == SUP_VORONOI { (score(k, um.sup_pt), um.sup_pt) } else { (sc, pt) });
        }
        if sc > Fp::ZERO && best.is_none_or(|(bs, _, _)| sc > bs) {
            best = Some((sc, k, pt));
        }
    }
    um.sup_eval = stamp;
    um.sup_carrier = carrier as u8;
    let held = stamp.wrapping_sub(um.sup_since);
    let pick = match (inc, best) {
        (Some((isc, ipt)), Some((bs, bk, bpt))) if isc > Fp::ZERO => {
            let beats = bs > isc.mul(Fp::from_milli(INCUMBENT_BONUS_PM));
            let may_switch = held >= SUP_COMMIT_TICKS || bk == um.sup_kind;
            if may_switch && beats {
                (bk, bpt)
            } else {
                (um.sup_kind, ipt)
            }
        }
        (Some((isc, ipt)), None) if isc > Fp::ZERO => (um.sup_kind, ipt),
        (_, Some((_, bk, bpt))) => (bk, bpt),
        (_, None) => {
            um.set_kind(AI_NONE, state.tick);
            return None;
        }
    };
    um.set_kind(pick.0, state.tick);
    um.sup_pt = pick.1;
    Some(pick.1)
}

/// No opponent of `side` within [`SUP_LANE_CLEAR`] of the segment `c -> q` (past the first 0.5 m).
fn segment_clear(state: &MatchState, side: TeamSide, c: Vec2, q: Vec2) -> bool {
    let d = q - c;
    let len = d.len();
    let dir = d.normalize_or_zero();
    state.players[side.opponent().index()].iter().filter(|o| !o.sent_off).all(|o| {
        let rel = o.pos - c;
        let proj = rel.dot(dir);
        let perp = if proj >= len { o.pos.dist(q) } else { (rel - dir.scale(proj)).len() };
        proj <= Fp::from_milli(500) || perp >= SUP_LANE_CLEAR
    })
}

/// Final-lane check (round 4): the lane from the carrier to the FINAL target (after spacing,
/// reservation and run push) must be clear of opponents by [`SUP_LANE_CLEAR`]; on re-score ticks a
/// blocked lane is reopened by a lateral nudge of up to 4 m (2 m steps; the current nudge is tried
/// first, then none, then the others), and the nudge is held between re-scores (sticky).
fn final_lane_nudge(state: &MatchState, side: TeamSide, t: Vec2, um: &mut UMem) -> Vec2 {
    let Some((_, ci)) = state.ball.owner.filter(|&(os, _)| os == side) else {
        return t;
    };
    let c = state.players[side.index()][ci].pos;
    let lane = t - c;
    if lane.len() < Fp::from_milli(3_000) {
        um.sup_nudge = 0;
        return t;
    }
    let u = lane.normalize_or_zero();
    let perp = Vec2::new(-u.y, u.x);
    let at = |n: i8| t + perp.scale(SUP_NUDGE_STEP.mul(Fp::from_int(i32::from(n))));
    let hl = state.format.half_length() - Fp::from_milli(1_500);
    let hw = state.format.half_width() - Fp::from_milli(1_500);
    let clear = |q: Vec2| q.x.abs() <= hl && q.y.abs() <= hw && segment_clear(state, side, c, q);
    // Only on re-score ticks (the scorer just ran) may the nudge change.
    if um.sup_eval == state.tick.wrapping_add(1) {
        let cur = um.sup_nudge;
        let mut order: Vec<i8> = vec![cur, 0];
        for n in 1..=SUP_NUDGE_MAX {
            order.push(n);
            order.push(-n);
        }
        um.sup_nudge = order.into_iter().find(|&n| clear(at(n))).unwrap_or(0);
    }
    at(um.sup_nudge)
}

// --- Runs: one arbiter per team (round 4 work area 3, `docs/attacking-support-and-runs.md`) ---

/// Run roles stored in `TeamAiMemory::run_role` (`0` = none).
pub const RUN_NONE: u8 = 0;
/// The one run in behind (Queen in B-Human's role split): end-point beyond the offside line.
pub const RUN_PENETRATE: u8 = 1;
/// The one support-from-behind runner: arrives late a few metres behind the line.
pub const RUN_SUPPORT: u8 = 2;
/// Up to three box runners on a cross (near post, back post, centre).
pub const RUN_BOX: u8 = 3;
/// A decoy whose marker follows him and so frees space for a teammate.
pub const RUN_DECOY: u8 = 4;
/// A run called by the human carrier (`BTN_CALL_RUN`).
pub const RUN_CALLED: u8 = 5;
/// A call for support owns its destination but must never wait at the
/// offside line or take priority as a forward through-ball target.
pub const RUN_SHORT: u8 = 6;

/// The through ball to a committed runner is safe when the runner's control of the landing point
/// (he is moving toward it at the release) exceeds this [estimate].
const RUNNER_PASS_CONTROL_MIN: Fp = Fp::from_milli(700);
/// "Killer ball" bonus of a safe through ball to a committed runner when the carrier faces forward
/// and is not tight-pressed, so it beats a sideways recycle [estimate; FIFA CC passing [official]].
const RUNNER_KILLER_BONUS: Fp = Fp::from_milli(4_000);
/// Arbiter re-score cadence (ticks) [estimate; the support cadence].
const RUN_RESCORE_TICKS: u32 = 20;
/// Minimum commitment of a new run (ticks) [estimate; FIFA 13 "he sticks with it" [official]].
pub const RUN_COMMIT_TICKS: u32 = 60;
/// A committed run that is never released expires after this many ticks [estimate].
const RUN_MAX_TICKS: u32 = 240;
/// Commitment of a called run (ticks): the existing 1.5 s `BTN_CALL_RUN` burst.
pub const RUN_CALLED_TICKS: u32 = 90;
/// Carrier pressure gate of the run trigger (m): no defender within the sim's 1.85 m "tight"
/// radius [audit]. One value for every carrier: the run is the AI teammates' read of the carrier's
/// situation, and FIFA runs one AI-teammate logic for both teams, so whether a person or the CPU's
/// virtual user has the ball does not enter it. The human carrier's 4.6 m gate (the analytics
/// "under pressure" radius) made a person's teammates run in behind far less than the CPU's; 1.85 m
/// is the value every CPU-versus-CPU measurement and the difficulty calibration were made with
/// (`docs/human-cpu-parity.md`).
const RUN_PRESSURE_RADIUS: Fp = Fp::from_milli(1_850);
/// Run trigger: the runner's 1 s look-ahead point must have Control above 0.5 [estimate].
const RUN_CONTROL_MIN: Fp = Fp::HALF;
/// Look-ahead horizon (s) and the speed above which it is used (m/s) [peer-reviewed].
const LOOKAHEAD_S: Fp = Fp::ONE;
const LOOKAHEAD_MIN_SPEED: Fp = Fp::from_int(2);
/// A runner holding at the line "stutters" at no more than 3 m/s, as a fraction of the ~7 m/s top
/// speed the move vector is scaled to [official FIFA 13; speed estimate].
const RUN_STUTTER_FRAC: Fp = Fp::from_milli(430);
/// Within this distance (m) of the onside limit the held runner stutters.
const RUN_STUTTER_ZONE: Fp = Fp::from_milli(2_500);
/// The held runner goes when the CPU carrier's remaining pass charge is at most this many ticks
/// (offside is judged at the kick, so the runner may not cross the line before it) [estimate].
const RUN_RELEASE_LEAD_TICKS: u32 = 3;
/// A CPU release lasts this long (ticks) while the pass is charged [estimate].
const RUN_RELEASE_TTL: u32 = 40;
/// Forecast speed of a timed runner toward a candidate end-point (m/s): the run-up he has at the
/// release [estimate; EA forecast sites [patent]].
const RUN_FORECAST_SPEED: Fp = Fp::from_int(5);
/// Sprint speed used for the post-release look-ahead (m/s) [estimate].
const RUN_RELEASE_SPEED_MPS: i64 = 7;
/// The support-from-behind runner aims this far (mm, reference pitch, `MatchFormat::along`)
/// behind the onside limit [estimate].
const RUN_SUPPORT_DEPTH_MM: i64 = 6_000;
/// End-point search radius around the runner (mm) [code: Gliders2d 25 m] on the reference pitch,
/// scaled with the pitch (`MatchFormat::pitch_scaled`).
const RUN_END_RANGE_MM: i64 = 25_000;
/// Grid fallback end-points: depth beyond the true line (mm, along the pitch) and lateral offsets
/// (mm, across the pitch), reference-pitch values.
const RUN_END_DEPTHS_MM: [i64; 2] = [5_000, 9_000];
const RUN_END_LATERAL_MM: [i64; 3] = [-6_000, 0, 6_000];
/// Decoy: a marker within 3 m moving with the runner; the decoy is worth it when removing that
/// marker raises a teammate's Control by more than 0.1 [estimate].
const DECOY_MARKER_RADIUS: Fp = Fp::from_milli(3_000);
const DECOY_GAIN_MIN: Fp = Fp::from_milli(100);
/// Cross situation: carrier beyond 60% of the half, wider than the box half-width minus 2 m.
const CROSS_PROG_PM: i64 = 600;
/// Box runner spots `(depth from the goal line, y toward the ball side)` (mm): near post, back
/// post, centre (FIFA 09 Crossing slider [official]; positions estimate). Depths are penalty-area
/// depths (`MatchFormat::box_deep`), lateral offsets are around the goal mouth (the same 7.32 m
/// goal in every format).
const BOX_SPOTS_MM: [(i64, i64); 3] = [(5_500, 2_000), (6_000, -3_500), (8_500, 0)];
/// "Crossing" box-runner count (FIFA 09 slider: how many players get into the box) [official].
pub const BOX_RUNNERS_MAX: usize = 3;

/// `(rest_role, runner_role)` of the player in slot `slot_k`: the rest-defence player of the
/// attacking shape (the fixo) and the roles that make forward runs.
fn attack_roles(ctx: &ShapeCtx, slot_k: u8, p: &PlayerState) -> (bool, bool) {
    let slot = ctx.slot(slot_k);
    let role = slot.map(|s| s.role);
    // The fixo (a back line of one, `config::formation_shape`) is the rest-defence player; any
    // other back line holds rest defence through the block, as centre-backs do.
    let rest_role = matches!(role, Some(SlotRole::Fixo));
    let runner_role = matches!(
        role,
        Some(SlotRole::Striker | SlotRole::Pivo | SlotRole::Winger | SlotRole::Ala | SlotRole::WideMid)
    ) || p.role == PlayerRole::Forward;
    (rest_role, runner_role)
}

/// Attacking work-rate cadence: a High (>= 67) work rate considers a run every arbiter round,
/// Medium every second, Low (< 34) every fourth (FIFA's "how often the player considers making
/// forward runs" [official]; cadence [estimate]).
const fn work_rate_cadence(att: u8) -> u32 {
    if att >= 67 {
        1
    } else if att >= 34 {
        2
    } else {
        4
    }
}

/// The 1 s look-ahead position of `p` (his position when he moves at 2 m/s or less).
fn lookahead(p: &PlayerState) -> Vec2 {
    if p.vel.len() > LOOKAHEAD_MIN_SPEED {
        p.pos + p.vel.scale(LOOKAHEAD_S)
    } else {
        p.pos
    }
}

/// The owned point beyond the offside line for runner `p` (EA US 7,588,493: the Voronoi vertex
/// beyond the line the runner reaches first; Gliders2d grid points as a fallback): among the
/// points he reaches before every opponent (time-to-intercept), the one maximising Control (the
/// runner released, against every opponent) x Value. Returns `(point, control x value)`.
fn run_end_point(state: &MatchState, side: TeamSide, p: &PlayerState, c: Vec2, defs: &[crate::space::Mover]) -> Option<(Vec2, Fp)> {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let fmt = &state.format;
    let s = Fp::from_int(attack_sign as i32);
    let hl = state.format.half_length() - Fp::from_milli(3_000);
    // End-points stay infield, 6 m from the touchline: a through ball along the touchline runs
    // out of play or away from the runner (the ball's roll, the same in every format) [estimate].
    let hw = state.format.half_width() - Fp::from_milli(6_000);
    let line = compute_onside_limit_x(state, side) + s.mul(Fp::from_milli(350));
    let goal = Vec2::new(s.mul(state.format.half_length()), Fp::ZERO);
    let range = Fp::from_milli(fmt.pitch_scaled(RUN_END_RANGE_MM));
    let sites: Vec<Vec2> = defs.iter().map(|d| d.pos).collect();
    let mut cands = crate::space::opponent_voronoi_vertices(&sites, hl, hw);
    for &dd in &RUN_END_DEPTHS_MM {
        for &dy in &RUN_END_LATERAL_MM {
            let depth = fmt.along(dd);
            let lat = fmt.across(dy);
            cands.push(Vec2::new(line + s.mul(Fp::from_milli(depth)), p.pos.y + Fp::from_milli(lat)));
        }
    }
    let mut best: Option<(Vec2, Fp)> = None;
    for q in cands {
        let beyond = (q.x - line).mul(s);
        if beyond < Fp::from_milli(1_500) || q.x.abs() > hl || q.y.abs() > hw || q.dist(p.pos) > range {
            continue;
        }
        // The runner is forecast already moving toward the point at the timed-run speed (EA's
        // forecast sites: "offsetting the player's position forward ... in the direction of
        // motion, and in proportion to the player's speed" [patent]); defenders as they are.
        let me = crate::space::Mover::new(p.pos, (q - p.pos).normalize_or_zero().scale(RUN_FORECAST_SPEED));
        // The runner must reach the point first (EA's rule: "he can get to that piece of space
        // before anyone else"); Control then weights how securely.
        let t_me = crate::space::time_to_intercept(&me, q);
        if defs.iter().any(|d| crate::space::time_to_intercept(d, q) <= t_me) {
            continue;
        }
        let ctl = crate::space::control(q, q.dist(c).div(SUP_BALL_SPEED), &[me], defs);
        let sc = ctl.mul(crate::space::value_at(q, goal));
        if best.is_none_or(|(_, bs)| sc > bs) {
            best = Some((q, sc));
        }
    }
    best
}

/// Is the carrier of `side` (whoever controls him) free of tight pressure?
fn carrier_unpressured(state: &MatchState, side: TeamSide, c: Vec2) -> bool {
    state.players[side.opponent().index()]
        .iter()
        .filter(|o| !o.sent_off)
        .all(|o| o.pos.dist(c) > RUN_PRESSURE_RADIUS)
}

/// The team's run arbiter (round 4): one decision per team per tick, computed lazily by the first
/// supporter processed this tick (stamped `run_eval`, idempotent like the team plan), on positions
/// as they stand at that moment. Ends runs on possession loss or a stoppage, on expiry, and when a
/// runner receives the ball; every [`RUN_RESCORE_TICKS`] it re-assigns at most one penetrate runner
/// and one support-from-behind runner (highest and second score), up to three box runners on a
/// cross and one decoy, with a [`RUN_COMMIT_TICKS`] commitment and the 1.15x incumbent margin.
fn update_run_arbiter(state: &MatchState, side: TeamSide) {
    let stamp = state.tick.wrapping_add(1);
    {
        let Ok(mems) = state.ai_memory.try_borrow() else {
            return;
        };
        if mems[side.index()].run_eval == stamp {
            return;
        }
    }
    // Read-only inputs first (the Schmitt trigger and the plan borrow the memory themselves).
    let passer_ready = passer_ready_schmitt(state, side);
    let ctx = ShapeCtx::new(state, side);
    let fmt = &state.format;
    let attack_sign = ctx.sign;
    let s = Fp::from_int(attack_sign as i32);
    let players = &state.players[side.index()];
    let n = players.len();
    let open = matches!(state.phase, MatchPhase::OpenPlay);
    let carrier = state.ball.owner.and_then(|(os, oi)| (os == side).then_some(oi));
    let opp_owns = state.ball.owner.is_some_and(|(os, _)| os != side);
    let our_pass_to = state.ball.pass_in_flight.as_ref().filter(|pf| pf.team == side).map(|pf| pf.intended_receiver_idx);
    let Ok(mut mems) = state.ai_memory.try_borrow_mut() else {
        return;
    };
    let m = &mut mems[side.index()];
    m.ensure_len(n);
    m.run_eval = stamp;
    // 1. Ends: stoppage, possession loss (everyone); receiving the ball, sent off, expiry (one).
    for (j, pj) in players.iter().enumerate() {
        let role = m.run_role[j];
        if role == RUN_NONE {
            continue;
        }
        let age = stamp.wrapping_sub(m.run_since[j]);
        let limit = if matches!(role, RUN_CALLED | RUN_SHORT) { RUN_CALLED_TICKS } else { RUN_MAX_TICKS };
        // A loose ball (no owner, no pass of ours in flight) ends every run but a box run: the
        // pass to the runner failed or the carrier lost it; the chase and shape take over.
        let loose = state.ball.owner.is_none() && our_pass_to.is_none();
        let lost = !open || opp_owns || (loose && role != RUN_BOX);
        let received = carrier == Some(j);
        if lost || received || pj.sent_off || age >= limit {
            m.run_role[j] = RUN_NONE;
        }
    }
    if m.run_release != 0 && stamp.wrapping_sub(m.run_release_tick) > RUN_RELEASE_TTL {
        m.run_release = 0;
    }
    let Some(ci) = carrier.filter(|_| open) else {
        return;
    };
    // While our pass is in flight nothing is re-assigned (the receiver path owns the receiver).
    if our_pass_to.is_some() {
        return;
    }
    if !state.tick.is_multiple_of(RUN_RESCORE_TICKS) {
        return;
    }
    m.run_round = m.run_round.wrapping_add(1);
    let round = m.run_round;
    let c = players[ci].pos;
    let defs = opp_movers(state, side);
    let onside_x = compute_onside_limit_x(state, side);
    let half_len = state.format.half_length();
    let half_wid = state.format.half_width();
    let committed = |m: &TeamAiMemory, j: usize| m.run_role[j] != RUN_NONE && stamp.wrapping_sub(m.run_since[j]) < RUN_COMMIT_TICKS;
    // 2. Box runners on a cross.
    let cross = (c.x.mul(s)) > half_len.mul(Fp::from_milli(CROSS_PROG_PM))
        && c.y.abs() > state.format.penalty_box_half_width() - Fp::from_milli(2_000);
    for j in 0..n {
        if m.run_role[j] == RUN_BOX && !cross && !committed(m, j) {
            m.run_role[j] = RUN_NONE;
        }
    }
    if cross {
        let spots = BOX_SPOTS_MM;
        let ball_side = if c.y >= Fp::ZERO { 1 } else { -1 };
        let goal_x = s.mul(half_len);
        let mut taken: Vec<usize> = (0..n).filter(|&j| m.run_role[j] == RUN_BOX).collect();
        // With four outfielders, leave one behind the two runners. Reassign
        // the posts by lateral position as the ball switches wings, so the
        // runners do not cross each other or chase an obsolete offside line.
        let limit = if state.directed_five { 2 } else { BOX_RUNNERS_MAX };
        if state.directed_five {
            taken.sort_by_key(|&j| -players[j].pos.y.to_milli() * ball_side);
        }
        for (slot, &(depth, lat)) in spots.iter().take(limit).enumerate() {
            if !state.directed_five && taken.len() >= limit {
                break;
            }
            let spot = Vec2::new(goal_x - s.mul(Fp::from_milli(fmt.box_deep(depth))), Fp::from_milli(lat * ball_side));
            let spot = Vec2::new(if attack_sign > 0 { spot.x.min(onside_x) } else { spot.x.max(onside_x) }, spot.y);
            if state.directed_five && slot < taken.len() {
                m.run_end[taken[slot]] = spot;
                continue;
            }
            if taken.iter().any(|&j| m.run_end[j].dist(spot) < Fp::from_milli(1_000)) {
                continue;
            }
            let mut best: Option<(Fp, usize)> = None;
            for (j, p) in players.iter().enumerate().skip(1) {
                if j == ci || p.sent_off || m.run_role[j] != RUN_NONE {
                    continue;
                }
                let (rest, runner) = attack_roles(&ctx, m.slot_of.get(j).copied().unwrap_or(AI_NONE), p);
                let mid = p.role == PlayerRole::Midfielder;
                if rest || !(runner || mid) {
                    continue;
                }
                let d = p.pos.dist(spot);
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, j));
                }
            }
            if let Some((_, j)) = best {
                m.run_role[j] = RUN_BOX;
                m.run_since[j] = stamp;
                m.run_end[j] = spot;
                taken.push(j);
            }
        }
        return;
    }
    // 3. Penetrate and support-from-behind runners.
    let incumbent_pen = (0..n).find(|&j| m.run_role[j] == RUN_PENETRATE);
    let incumbent_sup = (0..n).find(|&j| m.run_role[j] == RUN_SUPPORT);
    let trigger = passer_ready && carrier_unpressured(state, side, c);
    let mut scored: Vec<(Fp, usize, Vec2)> = Vec::new();
    if trigger {
        for (j, p) in players.iter().enumerate().skip(1) {
            if j == ci || p.sent_off || matches!(m.run_role[j], RUN_BOX | RUN_CALLED | RUN_SHORT | RUN_DECOY) {
                continue;
            }
            let (rest, runner) = attack_roles(&ctx, m.slot_of.get(j).copied().unwrap_or(AI_NONE), p);
            if rest || !runner {
                continue;
            }
            let incumbent = Some(j) == incumbent_pen || Some(j) == incumbent_sup;
            let cadence = work_rate_cadence(p.attributes.work_rates(p.role).0)
                * level_profile(side_ai_level(state, side)).run_cadence_mult;
            if !incumbent && !(round.wrapping_add(j as u32)).is_multiple_of(cadence) {
                continue;
            }
            // Onside (judged against the true line), and Control > 0.5 at his 1 s look-ahead.
            if state.rules.offsides_enabled && beyond_line(p.pos, onside_x, attack_sign) {
                continue;
            }
            let la = lookahead(p);
            let me = crate::space::Mover::new(p.pos, p.vel);
            if crate::space::control(la, la.dist(c).div(SUP_BALL_SPEED), &[me], &defs) <= RUN_CONTROL_MIN {
                continue;
            }
            if let Some((end, sc)) = run_end_point(state, side, p, c, &defs) {
                scored.push((sc, j, end));
            }
        }
    }
    scored.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let assign = |m: &mut TeamAiMemory, role: u8, incumbent: Option<usize>, pick: Option<(Fp, usize, Vec2)>| -> Option<usize> {
        if let Some(ij) = incumbent {
            let inc_sc = scored.iter().find(|e| e.1 == ij).map(|e| e.0);
            let keep = committed(m, ij)
                || match (inc_sc, pick) {
                    (Some(isc), Some((bs, bj, _))) => bj == ij || bs <= isc.mul(Fp::from_milli(INCUMBENT_BONUS_PM)),
                    (Some(_), None) => true,
                    (None, _) => false,
                };
            if keep {
                if let Some(e) = scored.iter().find(|e| e.1 == ij) {
                    if role == RUN_PENETRATE {
                        m.run_end[ij] = e.2;
                    }
                }
                return Some(ij);
            }
            m.run_role[ij] = RUN_NONE;
        }
        let (_, j, end) = pick?;
        m.run_role[j] = role;
        m.run_since[j] = stamp;
        m.run_end[j] = end;
        Some(j)
    };
    let pen = assign(m, RUN_PENETRATE, incumbent_pen, scored.first().copied());
    let sup_pick = scored.iter().find(|e| Some(e.1) != pen).copied().map(|(sc, j, end)| {
        let depth = Fp::from_milli(fmt.along(RUN_SUPPORT_DEPTH_MM));
        // Stagger the second runner on the other shoulder of the carrier
        // when both would otherwise occupy the same passing lane.
        let x = onside_x - s.mul(depth);
        let mut y = end.y.mul(Fp::from_milli(600));
        if let Some(first) = pen {
            let primary = m.run_end[first] - c;
            let lane = Vec2::new(x, y) - c;
            if primary.normalize_or_zero().dot(lane.normalize_or_zero()) > Fp::from_milli(920) {
                let width = Fp::from_milli(fmt.across(7_000));
                let alt_y = if primary.y >= Fp::ZERO { c.y - width } else { c.y + width };
                let alt = Vec2::new(x, alt_y);
                if alt_y.abs() < half_wid - Fp::from_int(2) && segment_clear(state, side, c, alt) {
                    y = alt_y;
                }
            }
        }
        (sc, j, Vec2::new(x, y))
    });
    let incumbent_sup = incumbent_sup.filter(|&j| Some(j) != pen && m.run_role[j] == RUN_SUPPORT);
    let _sup = assign(m, RUN_SUPPORT, incumbent_sup, sup_pick);
    // 4. Decoy: a forward whose marker moves with him and whose drag frees a teammate's target.
    if !trigger || (0..n).any(|j| m.run_role[j] == RUN_DECOY) {
        return;
    }
    let mut decoy: Option<(usize, Vec2)> = None;
    'cand: for (j, p) in players.iter().enumerate().skip(1) {
        if j == ci || p.sent_off || m.run_role[j] != RUN_NONE {
            continue;
        }
        let (rest, runner) = attack_roles(&ctx, m.slot_of.get(j).copied().unwrap_or(AI_NONE), p);
        if rest || !runner || (state.rules.offsides_enabled && beyond_line(p.pos, onside_x, attack_sign)) {
            continue;
        }
        let Some(mk) = defs.iter().position(|d| d.pos.dist(p.pos) < DECOY_MARKER_RADIUS && d.vel.dot(p.vel) >= Fp::ZERO) else {
            continue;
        };
        let end = Vec2::new(onside_x, (p.pos.y + s.mul(Fp::from_milli(2_000))).clamp(-half_wid, half_wid));
        let mut dragged = defs.clone();
        dragged[mk].pos += end - p.pos;
        for (k, mate) in players.iter().enumerate().skip(1) {
            if k == j || k == ci || mate.sent_off {
                continue;
            }
            let tgt = m.target.get(k).copied().unwrap_or(mate.pos);
            let mm = crate::space::Mover::new(mate.pos, mate.vel);
            let bt = tgt.dist(c).div(SUP_BALL_SPEED);
            let before = crate::space::control(tgt, bt, &[mm], &defs);
            let after = crate::space::control(tgt, bt, &[mm], &dragged);
            if after - before > DECOY_GAIN_MIN {
                decoy = Some((j, end));
                break 'cand;
            }
        }
    }
    if let Some((j, end)) = decoy {
        m.run_role[j] = RUN_DECOY;
        m.run_since[j] = stamp;
        m.run_end[j] = end;
    }
}

/// Is runner `idx` released? Our pass launched toward him (step 1 of the intent already meets it),
/// or the CPU carrier's pass decision selected him and the pass charge is nearly complete.
fn run_released(state: &MatchState, side: TeamSide, idx: usize, release: u8) -> bool {
    if state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == side && pf.intended_receiver_idx == idx) {
        return true;
    }
    if release as usize != idx || idx == 0 {
        return false;
    }
    let Some((_, ci)) = state.ball.owner.filter(|&(os, _)| os == side) else {
        return false;
    };
    match state.players[side.index()][ci].action {
        PlayerActionState::Charging { button, ticks, .. } => {
            let planned = state.cpu_target_charge[side.index()] as u16;
            let target = charge_units_to_ticks(if planned >= 4 { planned } else { 9 }, button);
            u32::from(target.saturating_sub(ticks)) <= RUN_RELEASE_LEAD_TICKS
        }
        _ => false,
    }
}

/// The carrier's facing cone for a called run: within 45 degrees of his facing (FIFA's L1 "the
/// teammate you are facing" [official]; cone estimate).
const CALL_RUN_CONE_COS: Fp = Fp::from_milli(707);

/// Bring the most aligned teammate into a short passing lane. Never send
/// someone already close to the ball farther away.
pub(crate) fn call_short(state: &MatchState, side: TeamSide, stick: Vec2) {
    let players = &state.players[side.index()];
    let ctrl = state.controlled_idx[side.index()];
    let carrier = &players[ctrl];
    let aim = if stick.len() > Fp::ZERO {
        stick.normalize_or_zero()
    } else {
        Vec2::from_bam(carrier.facing_bam, Fp::ONE)
    };
    let gap = Fp::from_milli(state.format.along(6_000));
    let mut best = None;
    for (i, mate) in players.iter().enumerate().skip(1) {
        let offset = mate.pos - carrier.pos;
        if i == ctrl || mate.sent_off || offset.len() <= gap {
            continue;
        }
        let dir = offset.normalize_or_zero();
        let score = dir.dot(aim).mul(Fp::from_int(20)) - offset.len();
        if dir.dot(aim) > Fp::ZERO && best.is_none_or(|(old, _, _)| score > old) {
            best = Some((score, i, carrier.pos + dir.scale(gap)));
        }
    }
    if let Some((_, i, end)) = best {
        commit_manual_run(state, side, i, RUN_SHORT, end);
    }
}

fn commit_manual_run(state: &MatchState, side: TeamSide, idx: usize, role: u8, end: Vec2) {
    let mut mems = state.ai_memory.borrow_mut();
    let m = &mut mems[side.index()];
    m.ensure_len(state.players[side.index()].len());
    m.run_role[idx] = role;
    m.run_since[idx] = state.tick.wrapping_add(1);
    m.run_end[idx] = end;
}

/// The passer breaks forward in his own lane. Use the same onside hold,
/// turnover cancellation and expiry as a manually triggered teammate run.
pub(crate) fn start_return_run(state: &MatchState, side: TeamSide, passer: usize) {
    let players = &state.players[side.index()];
    let pos = players[passer].pos;
    let sign = side.attack_sign(state.second_half_swapped());
    let limit = state.format.half_length() - Fp::from_int(1);
    let x = (pos.x + Fp::from_milli(sign * state.format.along(12_000))).clamp(-limit, limit);
    commit_manual_run(state, side, passer, RUN_CALLED, Vec2::new(x, pos.y));
}

pub(crate) fn direct_return_run(state: &MatchState, side: TeamSide, passer: usize, stick: Vec2) {
    let pos = state.players[side.index()][passer].pos;
    let target = pos + stick.normalize_or_zero().scale(Fp::from_milli(state.format.along(12_000)));
    let x = state.format.half_length() - Fp::from_int(1);
    let y = state.format.half_width() - Fp::from_int(1);
    let end = Vec2::new(target.x.clamp(-x, x), target.y.clamp(-y, y));
    commit_manual_run(state, side, passer, RUN_CALLED, end);
}

/// `BTN_CALL_RUN` (round 4): among the outfielders other than the keeper and the controlled
/// carrier, the teammate inside the carrier's facing cone with the best Control at his 1 s
/// look-ahead (onside players first; if nobody is inside the cone, the one most in line with the
/// facing) becomes a [`RUN_CALLED`] runner with an end-point beyond the offside line (or, with no
/// owned point there, 9 m ahead of him toward goal), committed for [`RUN_CALLED_TICKS`] with the
/// same hold-and-release as an arbiter run. Writes the run into the team memory and returns the
/// runner, for the caller to set his `run_boost_ticks`.
pub(crate) fn assign_called_run(state: &MatchState, side: TeamSide, stick: Vec2) -> Option<usize> {
    let s_idx = side.index();
    let ctrl = state.controlled_idx[s_idx];
    let players = &state.players[s_idx];
    let carrier = players.get(ctrl)?;
    let directed = stick.len() > Fp::from_milli(300);
    let facing = if directed {
        stick.normalize_or_zero()
    } else {
        Vec2::from_bam(carrier.facing_bam, Fp::ONE)
    };
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let onside_x = compute_onside_limit_x(state, side);
    let defs = opp_movers(state, side);
    let c = carrier.pos;
    // Prefer onside teammates. Explicit stick direction wins over a more open neighbour.
    let mut best: Option<((bool, bool, Fp), usize)> = None;
    for (j, p) in players.iter().enumerate() {
        if j == 0 || j == ctrl || p.sent_off {
            continue;
        }
        let dir = (p.pos - c).normalize_or_zero();
        let align = dir.dot(facing);
        let in_cone = align >= CALL_RUN_CONE_COS;
        let onside = !state.rules.offsides_enabled || !beyond_line(p.pos, onside_x, attack_sign);
        let la = lookahead(p);
        let me = crate::space::Mover::new(p.pos, p.vel);
        let ctl = crate::space::control(la, la.dist(c).div(SUP_BALL_SPEED), &[me], &defs);
        let key = (onside, in_cone, if in_cone && !directed { ctl } else { align });
        if best.is_none_or(|(bk, _)| key > bk) {
            best = Some((key, j));
        }
    }
    let (_, j) = best?;
    let p = &players[j];
    let s = Fp::from_int(attack_sign as i32);
    let end = run_end_point(state, side, p, c, &defs).map_or_else(
        || {
            let hl = state.format.half_length() - Fp::from_milli(3_000);
            let x = (p.pos.x + s.mul(Fp::from_int(9))).clamp(-hl, hl);
            Vec2::new(x, p.pos.y.mul(Fp::from_milli(850)))
        },
        |(e, _)| e,
    );
    let mut mems = state.ai_memory.try_borrow_mut().ok()?;
    let m = &mut mems[s_idx];
    m.ensure_len(players.len());
    for r in m.run_role.iter_mut() {
        if *r == RUN_CALLED {
            *r = RUN_NONE;
        }
    }
    m.run_role[j] = RUN_CALLED;
    m.run_since[j] = state.tick.wrapping_add(1);
    m.run_end[j] = end;
    Some(j)
}

// --- Near support: "players closest to the ball will come to support" (FIFA build-up [official]) ---

/// Near-support candidate radii around the carrier (mm): 9-17 m with ten outfielders on 105 x 68 m,
/// scaled by the space per outfielder (`MatchFormat::spacing`) [estimate].
const NEAR_RADII_MM: [i64; 3] = [9_000, 13_000, 17_000];
/// Bearings sampled around the carrier (30 degrees apart): `(cos, sin)` in permille.
const NEAR_BEARINGS_PM: [(i64, i64); 12] = [
    (1_000, 0), (866, 500), (500, 866), (0, 1_000), (-500, 866), (-866, 500),
    (-1_000, 0), (-866, -500), (-500, -866), (0, -1_000), (500, -866), (866, -500),
];
/// A near-support point needs LaneOpen of at least 0.6 [estimate].
const NEAR_LANE_MIN: Fp = Fp::from_milli(600);
/// The two near supporters' points are at least 30 degrees apart around the carrier (cos 30).
const NEAR_ANGLE_COS: Fp = Fp::from_milli(866);
/// Slot leash of a near supporter (mm): midfielders 25 m on the reference pitch, scaled with the
/// pitch (`MatchFormat::pitch_scaled`), others the candidate leash [estimate].
const NEAR_LEASH_MID_MM: i64 = 25_000;
/// The near-support assignment is made when the carrier has fewer than 2 open options, held at
/// least 60 ticks, and dropped once he has 3 or more [estimate].
const NEAR_NEED_BELOW: usize = 2;
const NEAR_DROP_AT: usize = 3;
const NEAR_COMMIT_TICKS: u32 = 60;
/// Travel scale of the near-support score (m): the score falls as `1 / (1 + d / 4 m)^2` with the
/// supporter's distance to the point [estimate].
const NEAR_TRAVEL_SCALE: Fp = Fp::from_int(4);
/// Only supporters within this distance of the carrier (mm) are recruited for near support
/// [estimate]; 24 m with ten outfielders on 105 x 68 m, scaled by the space per outfielder.
const NEAR_RECRUIT_MM: i64 = 24_000;
/// Keep near points this far (mm) from the other teammates and from each other: 5 m with ten
/// outfielders on 105 x 68 m, scaled by the space per outfielder [estimate].
const NEAR_MATE_SEP_MM: i64 = 5_000;

/// The carrier support is organised around (round 4 second pass): our carrier at his position, or,
/// while our pass is in flight, its intended receiver at the pass target (support anticipates the
/// reception instead of waiting for it). `None` for the keeper or without either.
fn support_focus(state: &MatchState, side: TeamSide) -> Option<(usize, Vec2)> {
    if let Some((os, oi)) = state.ball.owner {
        return (os == side && oi != 0).then(|| (oi, state.players[side.index()][oi].pos));
    }
    let pf = state.ball.pass_in_flight.as_ref().filter(|pf| pf.team == side && pf.intended_receiver_idx != 0)?;
    Some((pf.intended_receiver_idx, pf.target_pos))
}

/// Open options of `side`'s carrier as the analytics count them: an outfielder 6-30 m away, no
/// opponent within 1.5 m of the straight lane, not beyond the second-last defender and the ball.
fn carrier_open_options(state: &MatchState, side: TeamSide, ci: usize, c: Vec2) -> usize {
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let onside_x = compute_onside_limit_x(state, side);
    let mut n = 0;
    for (j, p) in state.players[side.index()].iter().enumerate().skip(1) {
        if j == ci || p.sent_off {
            continue;
        }
        let d = p.pos.dist(c);
        if d < Fp::from_int(6) || d > Fp::from_int(30) {
            continue;
        }
        if state.rules.offsides_enabled && beyond_line(p.pos, onside_x, attack_sign) {
            continue;
        }
        let dir = (p.pos - c).normalize_or_zero();
        let blocked = state.players[side.opponent().index()].iter().filter(|o| !o.sent_off).any(|o| {
            let rel = o.pos - c;
            let proj = rel.dot(dir).clamp(Fp::ZERO, d);
            (rel - dir.scale(proj)).len() < Fp::from_milli(1_500)
        });
        if !blocked {
            n += 1;
        }
    }
    n
}

/// Near-support assignment of the team (lazy, stamped `near_eval`, once per tick): when the
/// carrier has fewer than [`NEAR_NEED_BELOW`] open options, the two outfielders nearest him (no
/// run role, not the rest-defence player) get support points 8-18 m from him with LaneOpen >= 0.6,
/// at least 30 degrees apart, scored Control x LaneOpen^2 x (Value + safe bias) (the lane weighted
/// over value); re-scored every [`SUP_RESCORE_TICKS`], held [`NEAR_COMMIT_TICKS`], dropped when the
/// carrier changes or has [`NEAR_DROP_AT`] or more open options.
fn update_near_support(state: &MatchState, side: TeamSide) {
    let stamp = state.tick.wrapping_add(1);
    {
        let Ok(mems) = state.ai_memory.try_borrow() else {
            return;
        };
        if mems[side.index()].near_eval == stamp {
            return;
        }
    }
    let focus = support_focus(state, side);
    let carrier = focus.map(|(ci, _)| ci);
    let n_open = focus.map_or(0, |(ci, c)| carrier_open_options(state, side, ci, c));
    let ctx = ShapeCtx::new(state, side);
    let fmt = &state.format;
    let Ok(mut mems) = state.ai_memory.try_borrow_mut() else {
        return;
    };
    let m = &mut mems[side.index()];
    m.ensure_len(state.players[side.index()].len());
    m.near_eval = stamp;
    let Some(ci) = carrier.filter(|_| matches!(state.phase, MatchPhase::OpenPlay)) else {
        m.near_idx.fill(AI_NONE);
        return;
    };
    let active = m.near_idx.iter().any(|&j| j != AI_NONE) && m.near_carrier == ci as u8;
    let held = stamp.wrapping_sub(m.near_since);
    if active && held >= NEAR_COMMIT_TICKS && n_open >= NEAR_DROP_AT {
        m.near_idx.fill(AI_NONE);
        return;
    }
    if !active && n_open >= NEAR_NEED_BELOW {
        m.near_idx.fill(AI_NONE);
        return;
    }
    if active && !held.is_multiple_of(SUP_RESCORE_TICKS) {
        return;
    }
    // (Re-)assign: the two nearest eligible supporters.
    let players = &state.players[side.index()];
    let c = focus.map_or(players[ci].pos, |(_, c)| c);
    let mut near: Vec<(Fp, usize)> = players
        .iter()
        .enumerate()
        .skip(1)
        .filter(|&(j, p)| {
            j != ci
                && !p.sent_off
                && m.run_role.get(j).copied().unwrap_or(RUN_NONE) == RUN_NONE
                && !attack_roles(&ctx, m.slot_of.get(j).copied().unwrap_or(AI_NONE), p).0
        })
        .map(|(j, p)| (p.pos.dist(c), j))
        .filter(|&(d, _)| d <= Fp::from_milli(fmt.spacing(NEAR_RECRUIT_MM)))
        .collect();
    if near.is_empty() {
        m.near_idx.fill(AI_NONE);
        return;
    }
    near.sort_unstable();
    let pair: Vec<usize> = near.iter().take(2).map(|&(_, j)| j).collect();
    let defs = opp_movers(state, side);
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let onside_x = compute_onside_limit_x(state, side);
    let hl = state.format.half_length() - Fp::from_milli(2_000);
    let hw = state.format.half_width() - Fp::from_milli(1_500);
    let goal = Vec2::new(Fp::from_milli(attack_sign * state.format.half_length().to_milli()), Fp::ZERO);
    // Candidate points with their lane (receiver-independent).
    let mut pts: Vec<(Vec2, Fp)> = Vec::new();
    let mate_sep = Fp::from_milli(fmt.spacing(NEAR_MATE_SEP_MM));
    for &r_ref in &NEAR_RADII_MM {
        let r = fmt.spacing(r_ref);
        for &(cx, sy) in &NEAR_BEARINGS_PM {
            let q = c + Vec2::from_milli(r * cx / 1_000, r * sy / 1_000);
            if q.x.abs() > hl || q.y.abs() > hw {
                continue;
            }
            if state.rules.offsides_enabled && beyond_line(q, onside_x, attack_sign) {
                continue;
            }
            let crowded = players.iter().enumerate().skip(1).any(|(k, mate)| {
                k != ci
                    && !pair.contains(&k)
                    && !mate.sent_off
                    && (mate.pos.dist(q) < mate_sep || m.target.get(k).is_some_and(|t| t.dist(q) < mate_sep))
            });
            if crowded {
                continue;
            }
            let lane = crate::space::lane_open(c, q, &crate::space::Mover::new(q, Vec2::ZERO), &defs);
            if lane >= NEAR_LANE_MIN && segment_clear(state, side, c, q) {
                pts.push((q, lane));
            }
        }
    }
    let score = |j: usize, q: Vec2, lane: Fp| -> Fp {
        let p = &players[j];
        let leash = if p.role == PlayerRole::Midfielder {
            fmt.pitch_scaled(NEAR_LEASH_MID_MM)
        } else {
            fmt.pitch_scaled(SUP_LEASH_MM)
        };
        let home = m.target.get(j).copied().unwrap_or(p.pos);
        if q.dist(home) > Fp::from_milli(leash) {
            return Fp::ZERO;
        }
        let me = crate::space::Mover::new(p.pos, p.vel);
        let ctl = crate::space::control(q, q.dist(c).div(SUP_BALL_SPEED), &[me], &defs);
        // The nearest open lane wins unless a farther one is much better: possessions are short,
        // so a point the supporter reaches in time beats a better one he does not (EA's "teammates
        // move towards these lines" [patent]).
        let travel = Fp::ONE + lookahead(p).dist(q).div(NEAR_TRAVEL_SCALE);
        ctl.mul(lane).mul(lane).mul(crate::space::value_at(q, goal) + SUP_SAFE_BIAS).div(travel.mul(travel))
    };
    let mut idx_out = vec![AI_NONE; 2];
    let mut off_out = vec![Vec2::ZERO; 2];
    let mut first_dir: Option<Vec2> = None;
    let mut first_pt: Option<Vec2> = None;
    for (slot, &j) in pair.iter().enumerate() {
        let mut best: Option<(Fp, Vec2)> = None;
        for &(q, lane) in &pts {
            if let (Some(fd), Some(fp)) = (first_dir, first_pt) {
                if (q - c).normalize_or_zero().dot(fd) > NEAR_ANGLE_COS || q.dist(fp) < mate_sep {
                    continue;
                }
            }
            let sc = score(j, q, lane);
            if sc > Fp::ZERO && best.is_none_or(|(bs, _)| sc > bs) {
                best = Some((sc, q));
            }
        }
        if let Some((_, q)) = best {
            idx_out[slot] = j as u8;
            off_out[slot] = q - c;
            first_dir.get_or_insert((q - c).normalize_or_zero());
            first_pt.get_or_insert(q);
        }
    }
    if !active || m.near_idx != idx_out {
        m.near_since = stamp;
    }
    m.near_carrier = ci as u8;
    m.near_idx = idx_out;
    m.near_off = off_out;
}

/// Assisted pass receiver override (round 4): the called runner of `side`, or the penetrate runner
/// the CPU pass decision released (other than the kicker), onside now, whose post-release look-ahead lies inside the kick's aim
/// cone (`aim . dir >= min_align`); the best-aligned one with that lead point. Offside is judged
/// at the kick from his current position, so leading him beyond the line is legal.
pub(crate) fn released_runner_target(
    state: &MatchState,
    side: TeamSide,
    kicker_idx: usize,
    kicker_pos: Vec2,
    aim: Vec2,
    min_align: Fp,
) -> Option<(usize, Vec2)> {
    let mems = state.ai_memory.try_borrow().ok()?;
    let m = &mems[side.index()];
    let attack_sign = side.attack_sign(state.second_half_swapped());
    let onside_x = compute_onside_limit_x(state, side);
    let mut best: Option<(Fp, usize, Vec2)> = None;
    for (j, p) in state.players[side.index()].iter().enumerate().skip(1) {
        let role = m.run_role.get(j).copied().unwrap_or(RUN_NONE);
        // A called run is the human's own request; a penetrate runner only once the CPU pass
        // decision released him (every other pass keeps the cone's default pick).
        let released = role == RUN_CALLED
            || (role == RUN_PENETRATE
                && m.run_release as usize == j
                && state.tick.wrapping_add(1).wrapping_sub(m.run_release_tick) <= RUN_RELEASE_TTL);
        if j == kicker_idx || p.sent_off || !released {
            continue;
        }
        if state.rules.offsides_enabled && beyond_line(p.pos, onside_x, attack_sign) {
            continue;
        }
        let lead = runner_release_point(p, m.run_end.get(j).copied().unwrap_or(p.pos));
        let to = lead - kicker_pos;
        if to.len() < Fp::from_milli(4_000) {
            continue;
        }
        let align = to.normalize_or_zero().dot(aim);
        if align >= min_align && best.is_none_or(|(ba, _, _)| align > ba) {
            best = Some((align, j, lead));
        }
    }
    best.map(|(_, j, lead)| (j, lead))
}

/// Post-release look-ahead of a committed runner: where he is 1 s after the release, sprinting
/// from his position toward his end-point.
pub(crate) fn runner_release_point(p: &PlayerState, end: Vec2) -> Vec2 {
    let to = end - p.pos;
    let reach = Fp::from_int(RUN_RELEASE_SPEED_MPS as i32).mul(LOOKAHEAD_S);
    p.pos + to.normalize_or_zero().scale(to.len().min(reach))
}


/// Shape, role behaviours and committed movement for an AI outfielder in open play.
fn outfield_shape_intent(state: &MatchState, side: TeamSide, idx: usize) -> AiMoveIntent {
    update_team_plan(state, side);
    let ctx = ShapeCtx::new(state, side);
    let diff = diff_profile(side_difficulty(state, side));
    let p = &state.players[side.index()][idx];
    let style = player_style(p);
    let fmt = &state.format;
    let attack_sign = ctx.sign;
    let half_len = state.format.half_length();
    let ball_xy = state.ball.pos.xy();
    let goal_half_w = state.format.goal_half_width();
    let own_goal_x = Fp::from_milli(-attack_sign * half_len.to_milli());
    let own_goal = Vec2::new(own_goal_x, Fp::ZERO);
    let my_dist = p.pos.dist(ball_xy);

    let (phase, presser, second, cover, slot_k, mark, ref_ball, prev_target, prev_tick, prev_flags) = {
        let mems = state.ai_memory.borrow();
        let m = &mems[side.index()];
        (
            m.phase,
            m.presser,
            m.second_presser,
            m.cover,
            m.slot_of.get(idx).copied().unwrap_or(AI_NONE),
            m.mark_of.get(idx).copied().unwrap_or(AI_NONE),
            m.ref_ball,
            m.target.get(idx).copied().unwrap_or(p.pos),
            m.target_tick.get(idx).copied().unwrap_or(0),
            m.flags.get(idx).copied().unwrap_or(0),
        )
    };
    let (chaser, chaser_pt, mate_targets, mate_target_ticks, mate_res_yield) = {
        let mems = state.ai_memory.borrow();
        let m = &mems[side.index()];
        (m.chaser, m.chaser_pt, m.target.clone(), m.target_tick.clone(), m.res_yield.clone())
    };
    // Attacking support, runs and decision hysteresis memory (round 4 work area 3).
    let mut um = {
        let mems = state.ai_memory.borrow();
        UMem::read(&mems[side.index()], idx)
    };
    // Round 4, area T plan read-outs.
    let (third, closer_lane, rest_offence, line_prog, press_trigger, rec_prev, burst_prev, hi_dist, slot_of) = {
        let mems = state.ai_memory.borrow();
        let m = &mems[side.index()];
        (
            m.third_presser,
            m.closer_lane,
            m.rest_offence,
            m.line_prog,
            m.press_trigger_ticks,
            m.rec_flags.get(idx).copied().unwrap_or(0),
            m.burst_ticks.get(idx).copied().unwrap_or(0),
            m.hi_dist_mm.get(idx).copied().unwrap_or(0),
            m.slot_of.clone(),
        )
    };
    let me = idx as u8;
    let slot = ctx.slot(slot_k);
    let role = slot.map(|s| s.role);
    let opp_carrier = state.ball.owner.and_then(|(os, oi)| (os != side).then_some(oi));
    let opp_owns = opp_carrier.is_some();
    let we_own = state.ball.owner.is_some_and(|(os, _)| os == side);
    let (blk, attacking) = phase_block(&ctx, state, ref_ball, phase);
    let anchor = match slot {
        Some(s) => slot_pos(&ctx, &blk, &s, attacking, front_mode(&ctx, state, &slot_of, rest_offence, slot_k as usize)),
        None => world_anchor_for_player(state, side, idx, Fp::ZERO),
    };

    let mut raw: Vec2;
    let mut press_role = false;
    let mut force_sprint = false;
    let mut counter_run = false;
    let mut reserved_run = false;
    // Showing for the ball beside the carrier: a priority move (class 2) at a run, never a sprint.
    let mut near_support = false;
    let mut yielding = false;
    let mut alpha_pm = 120 + style.discipline / 5;
    // A committed runner holding at the onside limit (stutter, never reversing while onside).
    let mut run_hold = false;
    // Round 4, area T: recovery urgency (high-speed band, latched recovery sprint and its burst).
    let mut high_band = false;
    let mut rec_now = false;
    let mut burst_now: u16 = 0;
    let mut trigger_sprint = false;
    let fatigue_pm = if hi_dist > HI_PEAK_MM { FATIGUE_PM } else { 1_000 };
    let continuous_prev = prev_tick != 0 && prev_tick.wrapping_add(1) == state.tick;
    let opp_side = side.opponent().index();

    if is_defensive_phase(phase) && !we_own {
        let pred_ball = predict_ball_xy_at_ticks(state, 5);
        let goal_dir = (own_goal - pred_ball).normalize_or_zero();
        // Most dangerous receiver lane from the carrier (cover shadows and lane blocks): the receiver
        // with the best value (closeness to our goal of his 1 s look-ahead) x reach (near the carrier).
        let lanes: Vec<(i64, Vec2, Vec2)> = match opp_carrier {
            Some(ci) => {
                let c_pos = state.players[opp_side][ci].pos;
                let mut v: Vec<(i64, Vec2, Vec2)> = state.players[opp_side]
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|&(o, op)| o != ci && !op.sent_off && op.pos.dist(c_pos) <= Fp::from_milli(30_000))
                    .map(|(_, op)| {
                        let look = op.pos + op.vel;
                        let value = (1_000 - ctx.prog(look.x) * 1_000 / ctx.len).clamp(0, 1_000) + 200;
                        let reach = 15_000_000 / (15_000 + look.dist(c_pos).to_milli());
                        (-(value * reach / 1_000), c_pos, op.pos)
                    })
                    .collect();
                v.sort_by_key(|l| l.0);
                v
            }
            None => Vec::new(),
        };
        let shadow_shift = |base: Vec2| -> Vec2 {
            // Cover shadow: shift the contain point up to 0.75 m toward the best lane's side.
            match lanes.first() {
                Some(&(_, c, r)) => {
                    let perp = Vec2::new(-goal_dir.y, goal_dir.x);
                    let sgn = if perp.dot(r - c) >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE };
                    base + perp.scale(sgn.mul(Fp::from_milli(SHADOW_SHIFT_MM)))
                }
                None => base,
            }
        };
        if phase == AI_PHASE_COUNTER_PRESS && me == presser {
            // Counter-press: hunt the ball tight while the window lasts.
            let gap = 950 + (1_000 - p.stamina_permille as i64).max(0) / 3;
            raw = shadow_shift(pred_ball + goal_dir.scale(Fp::from_milli(gap)));
            press_role = true;
            force_sprint = true;
            alpha_pm = 650;
        } else if phase == AI_PHASE_COUNTER_PRESS && (me == second || me == third) {
            // Lane-closers shut the two best receiver lanes (nearest point on the lane, at least 3 m
            // from the carrier and no more than 70% along it), at the high-speed band.
            let k = usize::from(me == third);
            let mut lane = pred_ball + goal_dir.scale(Fp::from_milli(3_000));
            if let (Some(ci), Some(o)) = (opp_carrier, plan_idx(closer_lane[k])) {
                let c_pos = state.players[opp_side][ci].pos;
                let r_pos = state.players[opp_side].get(o).map_or(c_pos, |r| r.pos);
                let len = c_pos.dist(r_pos);
                let lo = Fp::from_milli(3_000).min(len);
                let hi = len.mul(Fp::from_milli(700)).max(lo);
                let dir = (r_pos - c_pos).normalize_or_zero();
                let along = (p.pos - c_pos).dot(dir).clamp(lo, hi);
                lane = c_pos + dir.scale(along);
            }
            raw = lane;
            high_band = p.pos.dist(raw) > Fp::from_milli(2_500);
            alpha_pm = 500;
        } else if me == second && phase != AI_PHASE_COUNTER_PRESS {
            // Second man on a press trigger: shadow 3.5 m behind-side of the presser, toward the best
            // lane, never a tackler and never inside 3 m of the carrier.
            let presser_pos = if presser != AI_NONE {
                state.players[side.index()][presser as usize].pos
            } else {
                state.players[side.index()][state.controlled_idx[side.index()]].pos
            };
            let perp = Vec2::new(-goal_dir.y, goal_dir.x);
            let sgn = match lanes.first() {
                Some(&(_, c, r)) if perp.dot(r - c) < Fp::ZERO => Fp::NEG_ONE,
                _ => Fp::ONE,
            };
            let off = (goal_dir.scale(Fp::from_milli(700)) + perp.scale(sgn.mul(Fp::from_milli(700)))).normalize_or_zero();
            raw = presser_pos + off.scale(Fp::from_milli(SECOND_MAN_MM));
            high_band = p.pos.dist(raw) > Fp::from_milli(2_500);
            alpha_pm = 500;
        } else if me == presser && phase != AI_PHASE_COUNTER_PRESS {
            // ONE presser contains goal-side; gap set by aggression, stamina decay & difficulty.
            let diff_adj = level_profile(side_difficulty(state, side)).presser_gap_adj_mm;
            let gap = (1_550 - (style.aggression - 500) * 3 / 5
                + (1_000 - p.stamina_permille as i64).max(0) / 2
                + diff_adj)
                .clamp(1_050, 2_100);
            raw = shadow_shift(pred_ball + goal_dir.scale(Fp::from_milli(gap)));
            press_role = true;
            alpha_pm = 600;
            trigger_sprint = press_trigger > 0;
        } else if me == cover {
            // Cover: goal-side behind whoever presses, never higher than the back line + 2 m.
            let depth = Fp::from_milli(fmt.spacing(COVER_DEPTH_MM));
            let presser_pos = if presser != AI_NONE {
                state.players[side.index()][presser as usize].pos
            } else if chaser != 0 {
                state.players[side.index()][chaser as usize].pos
            } else {
                state.players[side.index()][state.controlled_idx[side.index()]].pos
            };
            let mut c = ref_ball.lerp(presser_pos, Fp::HALF) + (own_goal - ref_ball).normalize_or_zero().scale(depth);
            if phase != AI_PHASE_COUNTER_PRESS {
                let def_line = defend_block(&ctx, state, ref_ball, phase == AI_PHASE_RETREAT).line;
                let cp = ctx.prog(c.x).min(def_line + 2_000);
                c = ctx.world(cp, ctx.yf(c.y));
            }
            raw = c;
            alpha_pm = 380;
        } else {
            // Every other defender, in every defensive phase (the counter-press included).
            let back_line = role.is_some_and(|r| r.is_back_line());
            let back_or_screen = back_line || role == Some(SlotRole::Holding);
            let is_front = role.is_some_and(|r| matches!(r, SlotRole::Striker | SlotRole::Pivo | SlotRole::Winger))
                || p.role == PlayerRole::Forward;
            let is_rest = plan_idx(rest_offence) == Some(idx);
            let band = dwr_band(style.def_work_rate);
            let ball_p = ctx.prog(ball_xy.x);
            let opp_wide_cutback_threat = opp_owns
                && (ball_xy.x - own_goal_x).abs() <= Fp::from_milli(18_000)
                && ball_xy.y.abs() > goal_half_w + Fp::from_milli(1_600);
            // Back-liners hold the defend-block slot on the shared line in every defensive phase (the
            // rest-defence core never joins the counter-press).
            let (anchor, blk) = match (back_line && phase == AI_PHASE_COUNTER_PRESS, slot) {
                (true, Some(s)) => {
                    let dblk = defend_block(&ctx, state, ref_ball, false);
                    (slot_pos(&ctx, &dblk, &s, false, FrontMode::Plain), dblk)
                }
                _ => (anchor, blk),
            };
            let anchor_p = ctx.prog(anchor.x);
            let mut tgt_p = if back_line && line_prog != 0 {
                // Shared line: one team value, the same judgement error for the whole back line.
                let err_mm = smooth_noise_pm(state.tick, 150, side.index() as u32 * 31 + 7, 0)
                    * (100 - avg_positioning_pm(state, side) / 10).max(0)
                    * 30
                    / 1_000
                    * diff.err_pm
                    / 1_000;
                line_prog + (anchor_p - blk.line) + err_mm
            } else {
                // Judgement error on stepping: positioning x difficulty, drifting smoothly (60%).
                let err_mm = smooth_noise_pm(state.tick, 150, side.index() as u32 * 31 + 7, idx as u32)
                    * (100 - p.attributes.positioning as i64).max(0)
                    * 30
                    / 1_000
                    * diff.err_pm
                    / 1_000;
                anchor_p + if back_or_screen { err_mm } else { err_mm * 6 / 10 }
            };
            if phase == AI_PHASE_COUNTER_PRESS && !is_rest {
                // Counter-press: whoever is ahead of the ball gets goal-side of it (forwards to their
                // work-rate holding line).
                let hold = if is_front { fmt.along(FWD_HOLD_MM[band]) } else { RECOVERY_EXIT_MM };
                tgt_p = tgt_p.min(ball_p - hold);
            }
            let mut tgt_yf = ctx.yf(anchor.y);
            // Cover tuck: the ball-far full-back tucks in once the carrier is at or past our line.
            if role == Some(SlotRole::FullBack)
                && opp_owns
                && line_prog != 0
                && ball_p <= line_prog + 1_000
                && (tgt_yf >= 0) != (ctx.yf(ball_xy.y) >= 0)
            {
                tgt_yf = tgt_yf * 6 / 10;
            }
            raw = ctx.world(tgt_p, tgt_yf);
            let zonal_pt = raw;
            if opp_wide_cutback_threat && back_or_screen {
                // Inside-box cutback zone marking: drop into the penalty-spot lane, mark box receivers.
                let cutback_hub = Vec2::new(
                    own_goal_x + Fp::from_milli(attack_sign * fmt.box_deep(7_800)),
                    ball_xy.y.mul(Fp::from_milli(220)),
                );
                let mut cutback_mark: Option<Vec2> = None;
                let mut best_d = Fp::from_milli(11_000);
                for (o_idx, opp) in state.players[opp_side].iter().enumerate().skip(1) {
                    if Some(o_idx) == opp_carrier || opp.sent_off {
                        continue;
                    }
                    if (opp.pos.x - own_goal_x).abs() <= Fp::from_milli(15_000)
                        && opp.pos.y.abs() <= state.format.penalty_box_half_width()
                    {
                        if state.directed_five && plan_idx(mark) != Some(o_idx) {
                            if state.box_handoffs && plan_idx(mark)
                                .is_some_and(|o| box_lane(&ctx, state.players[opp_side][o].pos))
                            {
                                continue;
                            }
                            // Respect the team's one-to-one marking plan. A
                            // second defender covers a different passing lane.
                            let mem = state.ai_memory.borrow();
                            if mem[side.index()].mark_of.iter().enumerate().any(|(j, &o)|
                                j != idx && plan_idx(o) == Some(o_idx) && !state.players[side.index()][j].sent_off
                            ) {
                                continue;
                            }
                        }
                        let d = p.pos.dist(opp.pos);
                        if d < best_d {
                            best_d = d;
                            let pass_lane = (ball_xy - opp.pos).normalize_or_zero();
                            let goal_side = (own_goal - opp.pos).normalize_or_zero();
                            let shade = (pass_lane.scale(Fp::from_milli(580)) + goal_side.scale(Fp::from_milli(420)))
                                .normalize_or_zero();
                            cutback_mark = Some(opp.pos + shade.scale(Fp::from_milli(1_100)));
                        }
                    }
                }
                raw = cutback_mark.unwrap_or(cutback_hub);
            } else if let Some(mo) = plan_idx(mark).filter(|&o| o < state.players[opp_side].len()) {
                let opp = &state.players[opp_side][mo];
                let to_goal = (own_goal - opp.pos).normalize_or_zero();
                let to_ball = (ball_xy - opp.pos).normalize_or_zero();
                // Konami intercept line: only when the carrier faces the marked man within theta_a and
                // a teammate covers the marked man's line to goal; otherwise the goal-side shadow.
                let covered = state.players[side.index()].iter().enumerate().skip(1).any(|(j, t)| {
                    j != idx
                        && !t.sent_off
                        && (!state.five_outlets_and_cover || available_for_shape(t))
                        && ctx.prog(t.pos.x) < ctx.prog(opp.pos.x)
                        && closest_on_segment(opp.pos, own_goal, t.pos).dist(t.pos) <= Fp::from_milli(COVER_LA_MM)
                });
                let faced = opp_carrier.is_some_and(|ci| {
                    let c = &state.players[opp_side][ci];
                    let f = Vec2::from_bam(c.facing_bam, Fp::ONE);
                    f.dot((opp.pos - c.pos).normalize_or_zero()) > Fp::from_milli(COS_THETA_A_PM)
                });
                let shadow = if faced && covered {
                    to_ball
                } else {
                    (to_goal.scale(Fp::from_milli(650)) + to_ball.scale(Fp::from_milli(350))).normalize_or_zero()
                };
                // Marking and space: the level sets how tight the marker stands and how hard he
                // follows his man away from the zone (FIFA 12 Marking slider: "how tightly the
                // defenders mark their opponents").
                let lp = level_profile(side_difficulty(state, side));
                // Read a goal-bound run before the attacker crosses the line. Better
                // positioning and faster decisions extend anticipation, never reach.
                let closing = opp.vel.dot(to_goal).max(Fp::ZERO);
                let read_ms = (i64::from(p.attributes.positioning) * 3
                    - i64::from(lp.cp_react_ticks) * 10).clamp(0, 270);
                let lead = closing.mul(Fp::from_milli(read_ms)).min(Fp::from_milli(1_650));
                let mut mark_pt = opp.pos + shadow.scale(Fp::from_milli(lp.mark_dist_mm)) + to_goal.scale(lead);
                if state.directed_five {
                    // Track a crossing run perpendicular to the goal line of
                    // sight. Do not count the forward lead twice or follow a
                    // retreating striker away from goal.
                    mark_pt += marking_shift(opp.vel, to_goal, read_ms);
                }
                let runner = back_line && line_prog != 0 && ctx.prog(opp.pos.x) < line_prog;
                let w = if runner {
                    // A runner in behind is tracked regardless of the block anchor.
                    900
                } else {
                    (match role {
                        Some(SlotRole::CentreBack | SlotRole::Fixo | SlotRole::Holding) => 520,
                        _ => 600,
                    } + lp.mark_pull_pm)
                        .clamp(300, 900)
                };
                // Close the central cutback lane instead of staying near a
                // wide formation slot. Preserve the level's cushion and lead.
                let w = if state.box_handoffs && box_lane(&ctx, opp.pos) {
                    w.max((820 + lp.mark_pull_pm).min(950))
                } else { w };
                let mut t = raw.lerp(mark_pt, Fp::from_milli(w));
                if back_or_screen && !runner {
                    // The back line holds its shared height: marking may not drag it more than
                    // 2.5 m deep / 1.2 m high (holding screen: 4 m / 3 m).
                    let line = ctx.prog(raw.x);
                    let (lo, hi) = if back_line { (2_500, 1_200) } else { (4_000, 3_000) };
                    t = ctx.world(ctx.prog(t.x).clamp(line - lo, line + hi), ctx.yf(t.y));
                }
                raw = t;
            } else if !back_line && !is_rest && zonal_pt.dist(ball_xy) <= Fp::from_milli(LANE_BLOCK_BALL_MM) {
                // Zonal holder near the ball: stand on the best lane within a 3 m leash of the slot.
                let leash = Fp::from_milli(level_profile(side_difficulty(state, side)).lane_block_leash_mm);
                if let Some(pt) = lanes
                    .iter()
                    .map(|&(_, c, r)| closest_on_segment(c, r, zonal_pt))
                    .find(|q| q.dist(zonal_pt) <= leash && q.dist(ball_xy) >= Fp::from_milli(NON_ENGAGER_GAP_MM))
                {
                    raw = pt;
                }
            }
            // Urgency by deficit d = progress ahead of the ball: ahead and more than 30 ticks from the
            // target (or the ball runs at our goal > 4 m/s) -> latched recovery sprint until 3 m
            // goal-side, kept in the high-speed band while the counter runs; bursts capped by work
            // rate and fatigue (back line uncapped), then the band; far from the target -> the
            // `dist_sprint` rule below; goal-side near the slot -> 70% cruise (class 3).
            let d = ctx.prog(p.pos.x) - ball_p;
            let threatened = !is_rest && (band > 0 || d <= LOW_DWR_REACH_MM);
            let exit = -RECOVERY_EXIT_MM;
            let was_rec = (rec_prev & 1) != 0 && continuous_prev;
            let ball_to_goal = -state.ball.vel.x.to_milli() * attack_sign;
            // On a loose ball (a pass in flight) only players more than 15 m from it latch on the
            // counter: nearer, a run along the ball path is a second chaser (exclusivity layer).
            let counter_on = ball_to_goal > COUNTER_BALL_MM_S && (opp_owns || my_dist > Fp::from_milli(15_000));
            let rec = threatened
                && if was_rec {
                    // While the ball still travels at our goal the run is kept (goal-side tracking).
                    d > exit || counter_on
                } else {
                    // A counter running at us also catches players not yet 3 m goal-side.
                    (counter_on && d > exit)
                        || (d > 1_000 && estimate_ticks_to_point(p, raw) > RECOVERY_TRIGGER_TICKS)
                };
            // Back-liners caught upfield are exempt from the burst cap: full-backs sprint the most in
            // defensive transitions (Bortnik et al. 2024) and a capped one leaves the line uneven.
            let cap = if back_line { u16::MAX / 2 } else { (BURST_CAP_TICKS[band] as i64 * fatigue_pm / 1_000) as u16 };
            if rec && d <= exit {
                // Goal-side already: track the counter in the high-speed band, no sprint.
                rec_now = true;
                burst_now = burst_prev;
                high_band = true;
            } else if rec {
                rec_now = true;
                burst_now = if was_rec { burst_prev.saturating_add(1) } else { 1 };
                if burst_now > cap.saturating_add(BURST_REST_TICKS) {
                    burst_now = 1;
                }
                if burst_now <= cap {
                    force_sprint = true;
                } else {
                    high_band = true;
                }
            }
        }
    } else {
        // --- Attacking shape refinements (rest-defence fixo, support triangle, pockets, runs) ---
        um.touched = true;
        let mut att_target = anchor;
        let (rest_role, runner_role) = attack_roles(&ctx, slot_k, p);
        // One run decision per team per tick (lazily, by the first supporter processed).
        update_run_arbiter(state, side);
        update_near_support(state, side);
        let (run_role, run_end, run_release, near_off) = {
            let mems = state.ai_memory.borrow();
            let m = &mems[side.index()];
            (
                m.run_role.get(idx).copied().unwrap_or(RUN_NONE),
                m.run_end.get(idx).copied().unwrap_or(anchor),
                m.run_release,
                m.near_idx.iter().position(|&j| j == idx as u8).and_then(|k| m.near_off.get(k).copied()),
            )
        };
        if rest_role && p.run_boost_ticks == 0 {
            // The fixo holds a pivot behind the ball: 14.5 m behind it on the reference pitch,
            // within 12.4 m of our goal line and 10.7 m of halfway (fractions of the pitch length).
            let pivot_proj = (ball_xy.x.to_milli() * attack_sign - fmt.along(14_500))
                .clamp(-(half_len.to_milli() - fmt.along(12_400)), fmt.along(10_700));
            let cur_proj = att_target.x.to_milli() * attack_sign;
            att_target = Vec2::new(
                Fp::from_milli(attack_sign * pivot_proj.min(cur_proj)),
                att_target.y.lerp(ball_xy.y.mul(Fp::from_milli(340)), Fp::HALF),
            );
        }
        if we_own && designated_support_triangle_idx(state, side) == Some(idx) && !rest_role {
            let to_me = att_target - ball_xy;
            let dist_b = to_me.len();
            if dist_b > Fp::from_milli(fmt.spacing(14_500)) {
                let check_dir = to_me.normalize_or_zero();
                att_target = ball_xy + check_dir.scale(Fp::from_milli(fmt.spacing(11_800)));
            }
        }
        // Scored support candidates (round 4 work area 3; replaces the five fixed pockets): the
        // slot, the PES ring around the carrier, the nearest opponent Voronoi vertex and the
        // offside-line point, scored Control x Value x LaneOpen and committed with hysteresis.
        let mut scored = false;
        let near_focus = support_focus(state, side).filter(|&(ci, _)| ci != idx);
        if let (Some(off), Some((_, c))) = (near_off, near_focus) {
            // Near support: one of the two players closest to the carrier comes to an open lane
            // (a support run: class 2, he may sprint to it).
            att_target = c + off;
            um.set_kind(SUP_NEAR, state.tick);
            um.sup_pt = att_target;
            scored = true;
            near_support = true;
        } else if !rest_role {
            if let Some(t) = support_candidate_target(
                state,
                side,
                idx,
                att_target,
                &mut um,
                &mate_targets,
                &mate_target_ticks,
                chaser,
            ) {
                att_target = t;
                scored = true;
            }
        }
        // Onside channel runs: strikers lead the line and pin the last defender; counter-attacks
        // send every forward/wide player in behind without waiting for the passer.
        let passer_ready = passer_ready_schmitt(state, side);
        // Exclusivity: GRF support-field spacing and one runner per destination (possession only).
        let in_possession = we_own
            || (state.ball.owner.is_none() && state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == side));
        if in_possession && !scored {
            // GRF spacing is the fallback for players without a scored candidate.
            att_target = support_spacing(state, side, idx, att_target);
        }
        let counter = phase == AI_PHASE_COUNTER_ATTACK;
        if p.run_boost_ticks > 0 || (runner_role && !rest_role && !scored && (passer_ready || counter) && !opp_owns) {
            let onside_limit_x = compute_onside_limit_x(state, side);
            // Run push ahead of the slot: a length along the pitch (reference-pitch values).
            let run_push = Fp::from_milli(fmt.along(if p.run_boost_ticks > 0 {
                11_500
            } else if matches!(role, Some(SlotRole::Striker | SlotRole::Pivo)) {
                7_800
            } else if counter {
                8_000
            } else {
                5_600
            }));
            let desired_x = att_target.x + Fp::from_int(attack_sign as i32).mul(run_push);
            att_target.x = if attack_sign > 0 {
                desired_x.min(onside_limit_x)
            } else {
                desired_x.max(onside_limit_x)
            };
            if counter {
                counter_run = true;
            }
            reserved_run = true;
        }
        // Committed runs (arbiter roles): the end-point beyond the line, held at the onside limit
        // until released (our pass toward him, or the CPU pass decision that selected him).
        let is_runner = run_role != RUN_NONE && !opp_owns;
        // A near supporter keeps his destination too (the others yield to him).
        let holds_destination = is_runner || um.sup_kind == SUP_NEAR;
        if is_runner {
            let onside_x = compute_onside_limit_x(state, side);
            let on = |x: Fp| if attack_sign > 0 { x.min(onside_x) } else { x.max(onside_x) };
            let released = matches!(run_role, RUN_PENETRATE | RUN_CALLED) && run_released(state, side, idx, run_release);
            let pass_to_me = state.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == side && pf.intended_receiver_idx == idx);
            let recv = pass_to_me.then(|| receive_point(state, side, idx));
            let recv_settle = recv.is_some_and(|(_, how)| how == Receive::Settle);
            att_target = if let Some((pt, _)) = recv {
                // The CPU-controlled receiver reaches this path (not the receive intent): meet the
                // ball by the receive rule, do not keep running to the end-point.
                pt
            } else if released || !state.rules.offsides_enabled {
                run_end
            } else {
                Vec2::new(on(run_end.x), run_end.y)
            };
            run_hold = !released && matches!(run_role, RUN_PENETRATE | RUN_CALLED | RUN_DECOY);
            // An uncontested receiver settles to take the ball (the arrive below), no forced sprint.
            force_sprint = force_sprint || (released && !recv_settle);
            reserved_run = true;
        }
        if state.directed_five && we_own && !reserved_run && !rest_role {
            att_target = open_passing_lane(state, side, idx, ball_xy, att_target);
        }
        um.res_yield = AI_NONE;
        if in_possession && !holds_destination {
            let (t, yielded_to) = reserve_destination(
                state,
                side,
                idx,
                att_target,
                &mate_targets,
                &mate_target_ticks,
                &mate_res_yield,
                chaser,
            );
            att_target = t;
            um.res_yield = yielded_to;
        }
        if we_own && scored && !is_runner {
            // Re-check the lane on the FINAL target (after spacing, reservation and the run push).
            att_target = final_lane_nudge(state, side, att_target, &mut um);
        }
        raw = att_target;
    }

    // Anti-swarm spacing (engager cap): only the committed presser engages inside the contain gap;
    // everyone else (the lane-closers, the second man and the cover included) keeps a goal-side gap
    // of 2.9 m (3 m for the cover and the second man) from the carrier, outside the 2.5 m engager
    // radius, so at most two players (presser or human plus the contain mate) ever engage him.
    if let Some(ci) = opp_carrier {
        if !press_role {
            let c_pos = state.players[side.opponent().index()][ci].pos;
            let min_gap = Fp::from_milli(if me == cover || me == second || me == third {
                3_000
            } else {
                NON_ENGAGER_GAP_MM
            });
            let off = raw - c_pos;
            if me == cover && p.pos.dist(c_pos) < Fp::from_milli(4_500) {
                alpha_pm = alpha_pm.max(650);
            }
            if off.len() < min_gap {
                let away = (off.normalize_or_zero().scale(Fp::from_milli(400))
                    + (own_goal - c_pos).normalize_or_zero().scale(Fp::from_milli(600)))
                .normalize_or_zero();
                raw = c_pos + away.scale(min_gap);
            }
            // Recovery line: the cover or a second man still behind the carrier, whose straight
            // run to his goal-side point would cross the 2.5 m engager radius, goes round the
            // carrier on his own side first, so the cap holds on the way and not only at the end.
            let to_goal = (own_goal - c_pos).normalize_or_zero();
            if (me == cover || me == second || me == third)
                && (p.pos - c_pos).dot(to_goal) < Fp::ZERO
                && p.pos.dist(c_pos) < Fp::from_milli(4_500)
                && closest_on_segment(p.pos, raw, c_pos).dist(c_pos) < Fp::from_milli(ENGAGER_RADIUS_MM)
            {
                let flank = Vec2::new(-to_goal.y, to_goal.x);
                let rel = (p.pos - c_pos).dot(flank);
                let side_sign = if rel > Fp::ZERO || (rel == Fp::ZERO && idx.is_multiple_of(2)) { Fp::ONE } else { Fp::NEG_ONE };
                raw = c_pos + flank.scale(side_sign.mul(min_gap));
            }
        }
    }

    let half_len_fp = state.format.half_length();
    let half_wid_fp = state.format.half_width();

    // Teammate yield radius (Konami US 2010/0240429): clear the class-0 teammate's near-term path
    // (our carrier's next 0.5 s, the elected chaser's run to his intercept point, or on a loose ball
    // nobody is elected for, the presser's run to his contain point). A teammate already standing
    // inside the radius steps out from where he is, so he does not cut across the reserved path.
    let loose = state.ball.owner.is_none() && !keeper_committed(state, side);
    let path = if let Some((os, oi)) = state.ball.owner.filter(|&(os, oi)| os == side && oi != idx) {
        let c = &state.players[os.index()][oi];
        Some((c.pos, c.pos + c.vel.scale(Fp::from_milli(500))))
    } else if loose && chaser != 0 && chaser != me {
        Some((state.players[side.index()][chaser as usize].pos, chaser_pt))
    } else if loose && chaser == 0 && presser != AI_NONE && presser != me {
        let pi = presser as usize;
        Some((state.players[side.index()][pi].pos, mate_targets.get(pi).copied().unwrap_or(ball_xy)))
    } else {
        None
    };
    if let Some((a, b)) = path {
        let (r, l) = (YIELD_RADIUS, YIELD_DISPLACEMENT);
        // Back-line players hold the line height while defending: they yield only by target, and
        // sideways (same depth) whenever that clears the radius.
        let holds_line = is_defensive_phase(phase) && role.is_some_and(|r| r.is_back_line());
        let sticky = um.yield_sign;
        let yielded = yield_target_sided(a, b, raw, p.pos, r, l, half_len_fp, half_wid_fp, sticky).or_else(|| {
            (!holds_line)
                .then(|| yield_target_sided(a, b, p.pos, p.pos, r, l, half_len_fp, half_wid_fp, sticky))
                .flatten()
        });
        if let Some((t, sg)) = yielded {
            let sideways = Vec2::new(raw.x, t.y);
            raw = if holds_line && closest_on_segment(a, b, sideways).dist(sideways) >= r { sideways } else { t };
            yielding = true;
            um.yield_sign = sg;
        } else {
            um.yield_sign = 0;
        }
    } else {
        um.yield_sign = 0;
    }
    // Keeper-defender arbitration: while the keeper is committed to the loose ball, his line to the
    // claim point is reserved; defenders inside the corridor step aside laterally.
    if keeper_committed(state, side) {
        let gk = &state.players[side.index()][0];
        let brain = &state.gk_brain[side.index()];
        let claim = if brain.target == Vec2::ZERO { ball_xy } else { brain.target };
        if let Some((t, sg)) = keeper_corridor_yield(gk.pos, claim, raw, p.pos, um.gk_yield_sign) {
            raw = t;
            yielding = true;
            um.gk_yield_sign = sg;
        } else {
            um.gk_yield_sign = 0;
        }
    } else {
        um.gk_yield_sign = 0;
    }

    raw.x = raw.x.clamp(-(half_len_fp - Fp::from_milli(1_500)), half_len_fp - Fp::from_milli(1_500));
    raw.y = raw.y.clamp(-(half_wid_fp - Fp::from_milli(1_500)), half_wid_fp - Fp::from_milli(1_500));

    // Commit: filter the target so it cannot flip tick to tick (discipline -> faster tracking).
    // Round 4: a 0.4 m re-target deadband (a raw target that moves by less than a body radius does
    // not move the player) and an alpha-beta filter (role alpha, beta 0.02 ~ critically damped)
    // that tracks a moving slot without the first-order lag [peer-reviewed stability region; estimate].
    let continuous = prev_tick != 0 && prev_tick.wrapping_add(1) == state.tick;
    // The rest-offence outlet waits for a counter: he re-targets only when his point has moved by
    // half his outlet distance (3 m on the reference pitch), not with every touch of the ball.
    let outlet_now = is_defensive_phase(phase) && plan_idx(rest_offence) == Some(idx);
    let deadband = if outlet_now { Fp::from_milli(ctx.fmt.along(OUTLET_DEADBAND_MM)) } else { RETARGET_DEADBAND };
    let raw = if continuous && raw.dist(um.tgt_raw) < deadband { um.tgt_raw } else { raw };
    um.tgt_raw = raw;
    let target = if continuous {
        let pred = prev_target + um.tgt_vel;
        let resid = raw - pred;
        um.tgt_vel = (um.tgt_vel + resid.scale(TARGET_BETA)).clamp_len(TARGET_VEL_CAP);
        pred + resid.scale(Fp::from_milli(alpha_pm.clamp(80, 900)))
    } else {
        um.tgt_vel = Vec2::ZERO;
        raw
    };
    // A yielder's filtered target may not cut back inside the yield radius: the low-pass follows a
    // raw yield point that moves round the radius as he moves (a chord through the circle), so the
    // filtered target is projected out to R + margin from the reserved path, and the filter's
    // velocity is reset so it does not pull the target back in.
    let mut target = target;
    if let (true, Some((a, b))) = (yielding, path) {
        let r = YIELD_RADIUS;
        let floor = r + YIELD_TARGET_MARGIN;
        let cl = closest_on_segment(a, b, target);
        let d = target.dist(cl);
        if d < floor {
            let out = if d > Fp::from_milli(5) { target - cl } else { p.pos - cl };
            let out = if out.len() > Fp::from_milli(5) { out.normalize_or_zero() } else { Vec2::new(Fp::ZERO, Fp::ONE) };
            target = cl + out.scale(floor);
            um.tgt_vel = Vec2::ZERO;
        }
    }

    // When the user calls a second defender, a displaced presser must
    // clear the challenge before tracking his next mark across the ball.
    if state.five_defensive_reads && !press_role {
        if let (Some(ci), Some(mate)) = (opp_carrier, state.teammate_contain_idx[side.index()]) {
            let carrier = state.players[side.opponent().index()][ci].pos;
            let away = p.pos - carrier;
            if idx != mate && idx != state.controlled_idx[side.index()]
                && away.len() < Fp::from_milli(ENGAGER_RADIUS_MM)
            {
                target = carrier + away.normalize_or_zero().scale(Fp::from_milli(NON_ENGAGER_GAP_MM));
                um.tgt_vel = Vec2::ZERO;
                force_sprint = true;
            }
        }
    }

    // Arrive: proportional speed inside the slow radius (braking-consistent, d_slow = v^2 / 2a),
    // dead-zone set by positioning (160-510 mm, already the report's 0.4-0.5 m target radius band
    // for an average player; a hard 0.4 m floor left yielders short of the yield radius).
    let delta = target - p.pos;
    let dist = delta.len();
    // Routine repositioning: no trigger asks this player to hurry (he is not pressing, chasing,
    // covering, closing a lane, on a run or recovering).
    let routine = !press_role
        && me != chaser
        && me != cover
        && me != second
        && me != third
        && !reserved_run
        && !counter_run
        && !force_sprint
        && !high_band
        && p.run_boost_ticks == 0;
    let dead = Fp::from_milli(160 + (1_000 - style.discipline) * 35 / 100);
    let speed_now = p.vel.len();
    let mut move_vec = if press_role {
        let r = Fp::from_milli(450);
        if dist <= Fp::from_milli(120) {
            Vec2::ZERO
        } else {
            delta.normalize_or_zero().scale(dist.div(r).min(Fp::ONE))
        }
    } else if dist <= dead || (speed_now < Fp::from_milli(400) && dist <= dead.mul(Fp::from_int(2))) {
        Vec2::ZERO
    } else {
        // Braking-consistent arrive: command the speed from which a ~9 m/s^2 stop (with margin)
        // ends at the target, v = 0.75 * sqrt(2 * 9 * d), as a fraction of a ~7 m/s top speed.
        // Routine repositioning (not pressing, chasing, covering or on a run) jogs instead: the
        // speed from which a comfortable ~5 m/s^2 stop ends there, v = 0.75 * sqrt(2 * 5 * d)
        // (3 m away: 4.1 m/s instead of 5.5 m/s). Off-ball players jog into position and sprint
        // when a trigger asks for it [estimate].
        let stop_x2 = if routine { ROUTINE_ARRIVE_STOP_X2 } else { ARRIVE_STOP_X2 };
        let v_ok = (dist - dead).mul(Fp::from_int(stop_x2)).sqrt().mul(Fp::from_milli(750));
        delta.normalize_or_zero().scale(v_ok.div(Fp::from_int(7)).min(Fp::ONE))
    };

    // Curved run around a blocker directly in the path (attacking phases only, decisive side).
    if !is_defensive_phase(phase) && move_vec.len() > Fp::from_milli(500) {
        let mv_n = move_vec.normalize_or_zero();
        for opp in state.players[side.opponent().index()].iter().skip(1) {
            if opp.sent_off {
                continue;
            }
            let rel = opp.pos - p.pos;
            let along = rel.dot(mv_n);
            if along > Fp::from_milli(150) && along < Fp::from_milli(2_200) {
                let perp_vec = rel - mv_n.scale(along);
                if perp_vec.len() < Fp::from_milli(1_050) {
                    let bend = Vec2::new(-mv_n.y, mv_n.x);
                    let side_dot = perp_vec.dot(bend);
                    // Sticky bend for the run (round 4): a bend chosen within the last
                    // BEND_HOLD_TICKS keeps its side, so a blocker almost dead ahead cannot flip it.
                    let fresh: i8 = if side_dot >= Fp::ZERO { -1 } else { 1 };
                    let held = um.bend_sign != 0 && state.tick.wrapping_sub(um.bend_tick) <= BEND_HOLD_TICKS;
                    let sg = if held { um.bend_sign } else { fresh };
                    um.bend_sign = sg;
                    um.bend_tick = state.tick;
                    let bend_sign = Fp::from_int(i32::from(sg));
                    move_vec = (mv_n.scale(Fp::from_milli(700)) + bend.scale(bend_sign.mul(Fp::from_milli(520))))
                        .normalize_or_zero()
                        .scale(move_vec.len());
                    break;
                }
            }
        }
    }

    // Held runner at the line: stutter at <= 3 m/s and never step back while onside (FIFA 13's fix
    // of runners reversing to stay onside [official]); an offside runner may drift back onside.
    if run_hold && !yielding {
        let onside_x = compute_onside_limit_x(state, side);
        let gap = (onside_x - p.pos.x).mul(Fp::from_int(attack_sign as i32));
        if gap < RUN_STUTTER_ZONE {
            move_vec = move_vec.clamp_len(RUN_STUTTER_FRAC);
            if gap > Fp::ZERO && move_vec.x.mul(Fp::from_int(attack_sign as i32)) < Fp::ZERO {
                move_vec.x = Fp::ZERO;
            }
        }
    }

    // Sprint & jockey decisions with hysteresis (no on/off toggling at a threshold).
    // Sprint to a target more than 5.2 m away: a body decision, the same in every format.
    let sprint_hi = Fp::from_milli(5_200);
    let was_sprint = (prev_flags & FLAG_SPRINT) != 0 && continuous;
    let dist_sprint = if was_sprint { dist > sprint_hi.mul(Fp::from_milli(550)) } else { dist > sprint_hi };
    let press_sprint = press_role
        && dist > Fp::from_milli(1_400)
        && (trigger_sprint || (p.stamina_permille as i64) > 400 + (1_000 - style.work_rate) / 4);
    let counter_sprint = counter_run && dist > Fp::from_milli(3_000);
    // Round 4, area T: the report's high-speed band for defenders behind the ball but 10-12 m from
    // their slot was measured to slow the re-forming (11v11, 8 seeds: line_x_std 7.45 vs 6.67 m,
    // behind-ball at 6 s -1.5 pt), so far-from-target players keep sprinting (`dist_sprint`, the
    // pre-round-4 rule); the band is used after a capped recovery burst and by the lane-closers.
    // In possession, distance alone sprints only a player with a task (a run, cover, a lane to
    // close); a routine mover and a near supporter get there at a run. Out of possession a player
    // far from his place sprints back to it whoever he is: capping defenders at a jog was measured
    // to concede more (5v5, 32 matches: goals 2.88 -> 2.67 per team per 10 min with the cap removed).
    let defending = is_defensive_phase(phase) && !we_own;
    let tasked = defending || (!near_support && !routine);
    let dist_sprint = dist_sprint && tasked;
    let mut sprint = (p.run_boost_ticks > 0 && !opp_owns) || force_sprint || press_sprint || counter_sprint || dist_sprint;
    let was_jockey = (prev_flags & FLAG_JOCKEY) != 0 && continuous;
    let jockey_r = Fp::from_milli(if was_jockey { 3_200 } else { 2_600 });
    let jockey = opp_owns && is_defensive_phase(phase) && my_dist < jockey_r && !force_sprint;

    // Movement priority class and off-ball cruise speed: an uninvolved (class 3) player moves at
    // <= 70% of his top (sprint) speed and never sprints; only engagers and triggered runs sprint.
    // A recovery sprinter or a high-speed-band runner is class 2 (triggered), never class 3, even
    // while yielding (round 4, area T).
    let engaged = press_role || me == cover || me == second || me == third;
    let triggered = force_sprint
        || high_band
        || counter_run
        || reserved_run
        || near_support
        || p.run_boost_ticks > 0
        || (mark != AI_NONE && is_defensive_phase(phase))
        // Holding the defensive line is a tactical task, not idle cruising.
        || (is_defensive_phase(phase) && role.is_some_and(|r| r.is_back_line() || r == SlotRole::Holding))
        || dist_sprint;
    let class = if engaged {
        1
    } else if force_sprint || high_band || (!yielding && triggered) {
        2
    } else {
        3
    };
    if class == 3 || (!defending && routine && !sprint) || near_support {
        // Off-ball pace in possession by distance: a jog to a point nearby, the 70% cruise only for
        // a long way (futsal players spend about 5% of the time above 5.1 m/s and 12% above
        // 4.3 m/s, Castagna et al. 2009; FIFA 10-12 teammates jog into shape and sprint on a
        // trigger). An uninvolved defender keeps the 70% cruise.
        sprint = false;
        let sprint_mult = 1_000 + crate::avoidance::MAX_SPRINT_BONUS_PM;
        let far = ((dist.to_milli() - JOG_NEAR_MM) * 1_000 / (JOG_FAR_MM - JOG_NEAR_MM)).clamp(0, 1_000);
        let top_pm = if near_support || defending { CRUISE_TOP_SPEED_PM } else { JOG_SPEED_PM + (CRUISE_TOP_SPEED_PM - JOG_SPEED_PM) * far / 1_000 };
        move_vec = move_vec.clamp_len(Fp::from_milli(top_pm * sprint_mult / 1_000));
    } else if high_band && !force_sprint && !press_sprint {
        // High-speed band: sprint gait capped at a real 7 m/s (x 0.8 after a high-intensity peak),
        // relative to the stamina-scaled sprint top speed of sim.rs step_all_players, so a tired
        // player still reaches the band where his legs allow it.
        sprint = true;
        let sprint_mult = 1_000 + crate::avoidance::MAX_SPRINT_BONUS_PM;
        let top_mm_s = (5_450 + (p.attributes.pace as i64) * 26) * (760 + (p.stamina_permille as i64) * 240 / 1_000) / 1_000
            * sprint_mult
            / 1_000;
        let band_fat = if fatigue_pm < 1_000 { FATIGUE_BAND_PM } else { 1_000 };
        let band_pm = (HIGH_BAND_MM_S * band_fat / top_mm_s.max(1)).min(1_000);
        move_vec = move_vec.clamp_len(Fp::from_milli(band_pm));
    }
    if rec_now
        && state.ball.owner.is_none()
        && me != chaser
        && my_dist <= Fp::from_milli(LOOSE_STANDOFF_MM)
        && plan_idx(chaser).is_some_and(|c| {
            // Only a plausible second chaser: intercept within 40 ticks of the elected chaser.
            let wp = sample_ball_3d_waypoints(state);
            let mine = best_intercept_from_waypoints(p, &wp, false).1;
            mine <= best_intercept_from_waypoints(&state.players[side.index()][c], &wp, false).1 + LOOSE_STANDOFF_TICKS
        })
    {
        // Exclusivity on a loose ball (a pass or clearance in flight): a recovery runner near it
        // stands off at a jog instead of sprinting along its path, so only the elected chaser
        // runs at the ball (round 4 merge fix; the run stays latched and resumes on possession).
        sprint = false;
        let pace_mm_s = (5_450 + (p.attributes.pace as i64) * 26) * (760 + (p.stamina_permille as i64) * 240 / 1_000) / 1_000;
        move_vec = move_vec.clamp_len(Fp::from_milli((LOOSE_STANDOFF_MM_S * 1_000 / pace_mm_s.max(1)).min(1_000)));
    }

    {
        let mut mems = state.ai_memory.borrow_mut();
        let m = &mut mems[side.index()];
        if idx < m.target.len() {
            m.target[idx] = target;
            m.target_tick[idx] = state.tick;
            m.flags[idx] = (u8::from(sprint) * FLAG_SPRINT) | (u8::from(jockey) * FLAG_JOCKEY);
        }
        if let Some(c) = m.move_class.get_mut(idx) {
            *c = class;
        }
        um.write(m, idx);
        if let Some(r) = m.rec_flags.get_mut(idx) {
            *r = u8::from(rec_now);
        }
        if let Some(b) = m.burst_ticks.get_mut(idx) {
            *b = burst_now;
        }
    }

    AiMoveIntent {
        move_dir: move_vec,
        sprint,
        jockey,
        trigger_dive: None,
    }
}


/// Teammate yield radius `R` and displacement `L` (metres, estimate on Konami's unspecified
/// values): body clearance on a teammate's path, the same in every format.
const YIELD_RADIUS: Fp = Fp::from_milli(3_000);
const YIELD_DISPLACEMENT: Fp = Fp::from_milli(2_000);

fn marking_shift(velocity: Vec2, to_goal: Vec2, read_ms: i64) -> Vec2 {
    let across = Vec2::new(-to_goal.y, to_goal.x);
    let lead = velocity.dot(across).mul(Fp::from_milli(read_ms));
    let cap = Fp::from_milli(950);
    across.scale(lead.clamp(-cap, cap))
}

// A committed slide or recovery cannot cover a runner or receive a rollout.
fn available_for_shape(p: &PlayerState) -> bool {
    p.can_control_ball() && !matches!(p.action, PlayerActionState::Sliding { .. })
}

// Check out of a defender's shadow before the pass. Never advance beyond
// the original target and leave committed runs to the arbiter.
fn open_passing_lane(state: &MatchState, side: TeamSide, idx: usize, ball: Vec2, target: Vec2) -> Vec2 {
    let range = ball.dist(target);
    if range < Fp::from_int(3) || range > Fp::from_int(16) {
        return target;
    }
    let clearance = |end: Vec2| {
        let mut gap = Fp::from_milli(1_400);
        for opp in &state.players[side.opponent().index()] {
            if !opp.sent_off {
                gap = gap.min(closest_on_segment(ball, end, opp.pos).dist(opp.pos));
            }
        }
        gap
    };
    let initial = clearance(target);
    if initial >= Fp::from_milli(850) {
        return target;
    }
    let mates = &state.players[side.index()];
    let offset = Fp::from_milli(if mates[idx].pos.y < target.y { -1_850 } else { 1_850 });
    let mut best = target;
    let mut best_gap = initial + Fp::from_milli(300);
    // On a square pass both lateral steps stay in the same shadow.
    // Check towards our own end, never farther beyond the offside line.
    let square = state.five_outlets_and_cover && (target.x - ball.x).abs() < (target.y - ball.y).abs();
    let back = Fp::from_milli(-1_850 * side.attack_sign(state.second_half_swapped()));
    for option in [Vec2::new(target.x, target.y + offset), Vec2::new(target.x, target.y - offset),
                   Vec2::new(target.x + back, target.y)].into_iter().take(if square { 3 } else { 2 }) {
        if option.x != target.x && option.x.abs() > state.format.half_length() - Fp::from_milli(1_500) {
            continue;
        }
        if option.y.abs() > state.format.half_width() - Fp::from_milli(1_500)
            || mates.iter().enumerate().any(|(j, m)| j != idx && !m.sent_off && m.pos.dist(option) < Fp::from_int(2))
        {
            continue;
        }
        let gap = clearance(option);
        if gap > best_gap {
            best = option;
            best_gap = gap;
        }
    }
    best
}

/// GRF `GetSupportPosition_ForceField` teammate term, in possession only: the six nearest teammates
/// repel the target with weight 0.4 over a 10.5 m scale, total shift capped at 3 m (ten
/// outfielders on 105 x 68 m; both scaled by the space per outfielder, `MatchFormat::spacing`).
fn support_spacing(state: &MatchState, side: TeamSide, idx: usize, target: Vec2) -> Vec2 {
    let scale = Fp::from_milli(state.format.spacing(10_500));
    let cap = Fp::from_milli(state.format.spacing(3_000));
    let mut near: Vec<(Fp, usize)> = state.players[side.index()]
        .iter()
        .enumerate()
        .skip(1)
        .filter(|&(j, m)| j != idx && !m.sent_off)
        .map(|(j, m)| (m.pos.dist(target), j))
        .collect();
    near.sort_unstable();
    let mut push = Vec2::ZERO;
    for &(d, j) in near.iter().take(6) {
        if d >= scale {
            break;
        }
        let away = target - state.players[side.index()][j].pos;
        let dir = if away.len() > Fp::from_milli(150) {
            away.normalize_or_zero()
        } else if idx > j {
            Vec2::new(Fp::ZERO, Fp::ONE)
        } else {
            Vec2::new(Fp::ZERO, Fp::NEG_ONE)
        };
        push += dir.scale((scale - d).mul(Fp::from_milli(400)));
    }
    target + push.clamp_len(cap)
}

/// Hysteresis of the destination reservation: the pair's stored assignment holds unless the
/// player keeping the destination becomes 1.5 m farther from it than the yielder [estimate].
const RES_YIELD_MARGIN: Fp = Fp::from_milli(1_500);

/// One runner per destination (Konami US 8,616,946): if a teammate's committed target lies within
/// 6 m of ours (ten outfielders on 105 x 68 m, scaled by the space per outfielder), the player who
/// is farther from that destination (ties: higher index)
/// moves his target out to that distance. The carrier and the chaser hold no destination.
/// Round 4: an assignment with memory (`res_yield`, who yielded to whom last tick): whoever
/// yielded last tick keeps yielding unless the other is farther by [`RES_YIELD_MARGIN`], so a
/// near-tie no longer swaps who moves. Returns the target and the teammate yielded to (`AI_NONE`).
#[allow(clippy::too_many_arguments)]
fn reserve_destination(
    state: &MatchState,
    side: TeamSide,
    idx: usize,
    mut target: Vec2,
    mate_targets: &[Vec2],
    mate_target_ticks: &[u32],
    res_yield: &[u8],
    chaser: u8,
) -> (Vec2, u8) {
    let mut yielded_to = AI_NONE;
    let res = Fp::from_milli(state.format.spacing(6_000));
    let players = &state.players[side.index()];
    let me = &players[idx];
    let carrier = state.ball.owner.and_then(|(os, oi)| (os == side).then_some(oi));
    for _ in 0..2 {
        let mut moved = false;
        for (j, mate) in players.iter().enumerate().skip(1) {
            if j == idx || mate.sent_off || Some(j) == carrier || j as u8 == chaser || j >= mate_targets.len() {
                continue;
            }
            // Only live reservations (refreshed this tick or the previous one).
            let tt = mate_target_ticks.get(j).copied().unwrap_or(0);
            if tt == 0 || state.tick.wrapping_sub(tt) > 1 {
                continue;
            }
            let rj = mate_targets[j];
            let d = target.dist(rj);
            if d >= res {
                continue;
            }
            let d_mate = mate.pos.dist(rj);
            let d_me = me.pos.dist(rj);
            let i_yielded = res_yield.get(idx).copied() == Some(j as u8);
            let mate_yielded = res_yield.get(j).copied() == Some(idx as u8);
            let keep = if i_yielded {
                // I yielded last tick: keep yielding unless I am clearly (1.5 m) nearer.
                d_me + RES_YIELD_MARGIN < d_mate
            } else if mate_yielded {
                // He yielded to me last tick: I keep the destination unless clearly farther.
                d_me <= d_mate + RES_YIELD_MARGIN
            } else {
                d_me < d_mate || (d_me == d_mate && idx < j)
            };
            if keep {
                continue;
            }
            yielded_to = j as u8;
            let away = target - rj;
            let dir = if away.len() > Fp::from_milli(200) {
                away.normalize_or_zero()
            } else {
                let lat = Vec2::new(Fp::ZERO, if idx > j { Fp::ONE } else { Fp::NEG_ONE });
                if (rj + lat.scale(res)).y.abs() > state.format.half_width() - Fp::from_milli(1_500) {
                    lat.scale(Fp::NEG_ONE)
                } else {
                    lat
                }
            };
            target = rj + dir.scale(res);
            moved = true;
        }
        if !moved {
            break;
        }
    }
    (target, yielded_to)
}

/// While the keeper is committed, the corridor from the keeper to his claim point (extended 1.5 m
/// past it, half-width 1.8 m, the same in every format) is reserved: a defender whose target or position is
/// inside steps aside laterally to 1.2 m outside the corridor, on the side he is already on.
/// Round 4: the side is sticky for the episode (`sticky` = the sign chosen earlier, `0` = free),
/// so a defender near the keeper->claim line cannot flip sides; returns the target and the side.
fn keeper_corridor_yield(gk: Vec2, claim: Vec2, target: Vec2, me: Vec2, sticky: i8) -> Option<(Vec2, i8)> {
    let half_w = Fp::from_milli(1_800);
    let dir = (claim - gk).normalize_or_zero();
    if dir == Vec2::ZERO {
        return None;
    }
    let end = claim + dir.scale(Fp::from_milli(1_500));
    let len = end.dist(gk);
    let perp = Vec2::new(-dir.y, dir.x);
    let inside = |q: Vec2| {
        let along = (q - gk).dot(dir);
        along > Fp::from_milli(-1_000) && along < len && (q - gk).dot(perp).abs() < half_w
    };
    if !inside(target) && !inside(me) {
        return None;
    }
    let lat_me = (me - gk).dot(perp);
    let sg: i8 = if sticky != 0 {
        sticky
    } else if lat_me >= Fp::ZERO {
        1
    } else {
        -1
    };
    let sgn = Fp::from_int(i32::from(sg));
    let base = if inside(target) { target } else { me };
    let along = (base - gk).dot(dir).clamp(Fp::ZERO, len);
    Some((gk + dir.scale(along) + perp.scale(sgn.mul(half_w + Fp::from_milli(1_200))), sg))
}

/// Continuous loose-ball intercept for an outfield chaser: linearly interpolates the zero crossing
/// of `(ticks needed - ticks available)` between consecutive 4-tick waypoints, so the chase target
/// slides along the ball path instead of snapping between waypoints (a major source of flicker).
pub fn smooth_ball_intercept(p: &PlayerState, waypoints: &[Vec3; 21]) -> Vec2 {
    let mut prev: Option<(i64, Vec2)> = None;
    for (i, pt3) in waypoints.iter().enumerate() {
        let t = ((i as u32 + 1) * 4) as i64;
        let pt = pt3.xy();
        let slack = estimate_ticks_to_point(p, pt) as i64 - t;
        if slack <= 0 && pt3.z <= Fp::from_milli(2_250) {
            return match prev {
                Some((ps, ppt)) if ps > 0 => {
                    let frac = Fp::from_ratio(ps, (ps - slack).max(1));
                    ppt.lerp(pt, frac)
                }
                _ => pt,
            };
        }
        prev = Some((slack, pt));
    }
    waypoints[20].xy()
}

/// CPU carrier evade-side hysteresis (WA1 decision side): once the carrier steps to one side of
/// the nearest opponent he keeps that side for at least `EVADE_DWELL_TICKS` (0.3 s, the WA1
/// incumbent dwell), and afterwards switches only when the other side scores `EVADE_MARGIN`
/// better (hysteresis band, control practice; values [estimate]). Memory lapses after
/// `EVADE_FORGET_TICKS` without an evade, or when the carrier changes.
const EVADE_DWELL_TICKS: u32 = 18;
const EVADE_MARGIN_MILLI: i64 = 200;
const EVADE_FORGET_TICKS: u32 = 10;

/// `true` = evade on the `a` side. Idempotent within a tick (a second call returns the same side).
fn evade_side(state: &MatchState, side: TeamSide, carrier: usize, score_a: Fp, score_b: Fp) -> bool {
    let tick = state.tick;
    let mut mems = state.ai_memory.borrow_mut();
    let m = &mut mems[side.index()];
    let fresh = m.steer_evade_sign != 0
        && m.steer_evade_idx as usize == carrier
        && m.steer_evade_tick != 0
        && tick.wrapping_sub(m.steer_evade_tick) <= EVADE_FORGET_TICKS;
    let raw_a = score_a >= score_b;
    let pick_a = if !fresh {
        raw_a
    } else if m.steer_evade_tick == tick {
        m.steer_evade_sign > 0
    } else {
        let held_a = m.steer_evade_sign > 0;
        let held_for = tick.wrapping_sub(m.steer_evade_since);
        let (held, other) = if held_a { (score_a, score_b) } else { (score_b, score_a) };
        if held_for < EVADE_DWELL_TICKS || other < held + Fp::from_milli(EVADE_MARGIN_MILLI) {
            held_a
        } else {
            !held_a
        }
    };
    let sign: i8 = if pick_a { 1 } else { -1 };
    if !fresh || sign != m.steer_evade_sign {
        m.steer_evade_since = tick;
    }
    m.steer_evade_sign = sign;
    m.steer_evade_idx = carrier as u8;
    m.steer_evade_tick = tick;
    pick_a
}

// -------------------------------------------------------------------------------------------------
// Movement model helpers used by the motion integration in `sim.rs`.
// -------------------------------------------------------------------------------------------------

/// Agility `0..=99` = mean of `acceleration` and `dribbling`.
#[inline]
pub fn agility(a: &crate::snapshot::PlayerAttributes) -> i64 {
    (a.acceleration as i64 + a.dribbling as i64) / 2
}

/// Closed-form per-tick coefficients of a critically damped spring (Juckett "Damped Springs";
/// charmbracelet/harmonica `spring.go`), precomputed offline for `dt = 1/60 s` so no `exp` runs
/// at 60 Hz. With smoothing time `T` (= the lag when tracking constant motion), `w = 2 / T`:
///
/// ```text
/// e = exp(-w dt)    te = dt e    tew = te w
/// pos_pos = tew + e    pos_vel = te    vel_pos = -w tew    vel_vel = e - tew
/// ```
///
/// - `T = 0.20 s` (off-ball movers since the one-body round): `w = 10`, `e = 0.846482` ->
///   `0.987562, 0.014108 s, -1.410803 /s, 0.705401`.
/// - `T = 0.09 s` (CPU ball carrier, receiver, avoidance steering): `w = 22.2222`,
///   `e = 0.690479` -> `0.946211, 0.011508 s, -5.682951 /s, 0.434746`.
///
/// `dt < 0.5 T` holds for both, the validity bound of the critically damped approximation.
struct SpringCoefs {
    pos_pos: Fp,
    pos_vel: Fp,
    vel_pos: Fp,
    vel_vel: Fp,
}

/// The intended receiver of a pass is not filtered at all within this distance of the ball (he
/// must meet its line exactly); farther out he gets the short smoothing time [estimate].
pub const RECEIVER_UNFILTERED_MM: i64 = 5_000;
const STEER_SPRING_T200: SpringCoefs = SpringCoefs {
    pos_pos: Fp::from_ratio(987_562, 1_000_000),
    pos_vel: Fp::from_ratio(14_108, 1_000_000),
    vel_pos: Fp::from_ratio(-1_410_803, 1_000_000),
    vel_vel: Fp::from_ratio(705_401, 1_000_000),
};
const STEER_SPRING_T090: SpringCoefs = SpringCoefs {
    pos_pos: Fp::from_ratio(946_211, 1_000_000),
    pos_vel: Fp::from_ratio(11_508, 1_000_000),
    vel_pos: Fp::from_ratio(-5_682_951, 1_000_000),
    vel_vel: Fp::from_ratio(434_746, 1_000_000),
};

/// Steering-command filter of an AI/CPU-driven player (WA1). The command is split into direction
/// and speed:
///
/// - DIRECTION: a critically damped second-order filter (unit vector `x` with rate `r`,
///   equilibrium = the desired unit direction `u`), smoothing time `T = 0.20 s`; `0.09 s` for the
///   CPU ball carrier, the intended receiver of a pass and while the avoidance stage is steering
///   [code for the closed form; T estimate]. It never overshoots its equilibrium, and its rate
///   state absorbs a one-tick reversal of the desired direction that a first-order low-pass would
///   pass on. One-body round: `T` was 0.15 s (0.09 s below 2.5 m/s) while the CPU bodies carried
///   their own heavy low-pass (8.8 m/s^2, a 13 m/s^2 heading cap); on the shared responsive body
///   the AI's target weave showed through (side flips +5 %, Schmitt-band weaving +19 % in 5v5
///   World Class). `T = 0.20 s` brings raw side flips under the old CPU values and Schmitt-band
///   weaving to within about 5 % of them, while a 90-degree re-target still completes in about
///   0.4 s (0.25 s left forwards late on a turnover, `tests/transition.rs`;
///   `docs/body-contact-and-jostling.md`, "Steering"). The stick is never filtered. A sustained
///   reversal (below) snaps instead.
///   While the filtered direction vector is shorter than 0.2 (mid-reversal) the speed is scaled
///   down with it, so a reversal brakes through zero instead of swinging.
/// - SPEED: the previous first-order low-pass, `k = 0.25 + 0.002 * agility` per tick (~2-tick time
///   constant), which keeps arrive-ramp speed noise out of the speed profile.
///
/// The acceleration and turn-rate caps after it stay the hard limits. Resets to the raw command
/// whenever the filter was not run on the previous tick; a (near-)zero command keeps the direction
/// state and only ramps the speed down.
pub fn filter_velocity_command(
    mem: &mut TeamAiMemory,
    count: usize,
    idx: usize,
    tick: u32,
    attrs: &crate::snapshot::PlayerAttributes,
    fast: bool,
    desired: Vec2,
) -> Vec2 {
    mem.ensure_len(count);
    if idx >= mem.cmd_vel.len() {
        return desired;
    }
    let continuous = mem.cmd_tick[idx] != 0 && mem.cmd_tick[idx].wrapping_add(1) == tick;
    mem.cmd_tick[idx] = tick;
    let speed = desired.len();
    let moving = speed >= Fp::from_milli(50);
    let u = desired.normalize_or_zero();
    if !continuous {
        mem.cmd_vel[idx] = if moving { u } else { Vec2::ZERO };
        mem.steer_cmd_rate[idx] = Vec2::ZERO;
        mem.steer_cmd_speed[idx] = speed;
        return desired;
    }
    let k = Fp::from_milli((250 + agility(attrs) * 2).clamp(250, 450));
    let sp = mem.steer_cmd_speed[idx].lerp(speed, k);
    mem.steer_cmd_speed[idx] = sp;
    if mem.cmd_vel[idx] == Vec2::ZERO {
        if moving {
            mem.cmd_vel[idx] = u;
            mem.steer_cmd_rate[idx] = Vec2::ZERO;
        }
        return u.scale(sp);
    }
    // Sustained reversal (one-body round): the smoothed direction is still more than 90 deg from
    // where the AI wants to go and the filter has already been turning toward it since the
    // previous tick, so this is intent, not one-tick noise. The command then snaps to the wanted
    // direction and the shared locomotion model brakes through zero and re-accelerates, exactly as
    // it does for a reversed stick; before, the spring swept the command round a 150-170 deg arc at
    // nearly full speed (the old AI-only motion step hid that by braking any command more than
    // 90 deg off). Re-targets up to 90 deg and one-tick reversals are smoothed as before.
    if moving && mem.cmd_vel[idx].dot(u) < Fp::ZERO && mem.steer_cmd_rate[idx].dot(u) > Fp::ONE {
        mem.cmd_vel[idx] = u;
        mem.steer_cmd_rate[idx] = Vec2::ZERO;
        return u.scale(sp);
    }
    if moving {
        let c = if fast { &STEER_SPRING_T090 } else { &STEER_SPRING_T200 };
        let e = mem.cmd_vel[idx] - u;
        let r = mem.steer_cmd_rate[idx];
        mem.cmd_vel[idx] = u + e.scale(c.pos_pos) + r.scale(c.pos_vel);
        mem.steer_cmd_rate[idx] = e.scale(c.vel_pos) + r.scale(c.vel_vel);
    } else {
        mem.steer_cmd_rate[idx] = Vec2::ZERO;
    }
    let x = mem.cmd_vel[idx];
    let m = x.len();
    if m < Fp::from_milli(1) {
        return Vec2::ZERO;
    }
    let keep = m.mul(Fp::from_int(5)).min(Fp::ONE);
    x.normalize_or_zero().scale(sp.mul(keep))
}

/// Turn limit of every outfield body (one locomotion model, `docs/body-contact-and-jostling.md`,
/// "One body"): caps the per-tick heading change of a moving body to the lateral grip
/// `avoidance::turn_grip_mm_s2` (`17.6 + 0.128 * agility` m/s^2), i.e. `max_turn = a_lat / v`.
/// Applies only above `avoidance::TURN_FREE_BELOW_MM_S` (4.5 m/s), so walking and jogging follow the
/// command immediately (FIFA 10 360-degree movement) and the first tick from rest and straight-line
/// braking are never limited; a turn beyond the cap bleeds up to 30% speed (dropping out of a
/// sprint to turn sharply, FIFA 10-13). The same for the human-controlled player and CPU bodies:
/// the round-5 1.6x grip that only the human had is now everyone's grip.
pub fn limit_turn_rate(old_vel: Vec2, new_vel: Vec2, attrs: &crate::snapshot::PlayerAttributes) -> Vec2 {
    let old_sp = old_vel.len().to_milli();
    let new_sp = new_vel.len().to_milli();
    if old_sp <= crate::avoidance::TURN_FREE_BELOW_MM_S || new_sp <= 300 {
        return new_vel;
    }
    let a_lat = crate::avoidance::turn_grip_mm_s2(attrs);
    // 1 rad/tick == 60 rad/s; BAM16 per rad = 65536 / (2 pi) ~= 10430.4 -> per (rad/s) = 173.84.
    let max_bam = ((a_lat * 174) / old_sp).clamp(150, 4_000) as i32;
    let oh = old_vel.to_bam();
    let nh = new_vel.to_bam();
    let diff = (crate::math::angle_diff_bam(oh, nh) as i32).abs();
    if diff <= max_bam {
        return new_vel;
    }
    let h = crate::math::turn_toward_bam(oh, nh, max_bam as u16);
    let excess = (diff - max_bam) as i64;
    let bleed = (1_000 - excess * 300 / 16_384).clamp(700, 1_000);
    let sp = new_sp.min(old_sp) * bleed / 1_000;
    Vec2::from_bam(h, Fp::from_milli(sp))
}

/// LEGACY polar velocity step (not used by the sim since the one-body locomotion model,
/// `avoidance::locomotion_step`; kept for tools and its unit test), in polar form so it cannot
/// overshoot: speed changes by at most `6 + 0.03 * acceleration` m/s^2 when speeding up (6-9) and
/// `9 + 0.03 * acceleration` m/s^2 when braking (9-12); heading turns toward the command by at most
/// `a_lat / v` with `a_lat = 8 + 0.06 * agility` m/s^2 (the turn-rate limit). Asking for more than
/// a 90 degree turn brakes while turning. From (near) rest the change uses the accelerate cap.
pub fn realistic_velocity_step(
    old_vel: Vec2,
    desired: Vec2,
    attrs: &crate::snapshot::PlayerAttributes,
) -> Vec2 {
    let acc = attrs.acceleration as i64;
    let acc_cap = 6_000 + acc * 30; // mm/s^2
    let dec_cap = 9_000 + acc * 30;
    let lat_cap = 8_000 + agility(attrs) * 60;
    let s = old_vel.len().to_milli();
    let sd = desired.len().to_milli();
    if s < 500 {
        return old_vel + (desired - old_vel).clamp_len(Fp::from_milli(acc_cap / 60));
    }
    let oh = old_vel.to_bam();
    if sd < 300 {
        return Vec2::from_bam(oh, Fp::from_milli((s - dec_cap / 60).max(sd)));
    }
    let dh = desired.to_bam();
    let diff = (crate::math::angle_diff_bam(oh, dh) as i32).abs();
    // a_lat / v [rad/s] -> per tick in BAM16: * 65536 / (2 pi) / 60 = * 173.84
    let max_turn = ((lat_cap * 174) / s).clamp(120, 6_000) as u16;
    let h = crate::math::turn_toward_bam(oh, dh, max_turn);
    let target_sp = if diff > 16_384 { 0 } else { sd };
    let ns = if target_sp >= s {
        (s + acc_cap / 60).min(target_sp)
    } else {
        (s - dec_cap / 60).max(target_sp)
    };
    Vec2::from_bam(h, Fp::from_milli(ns))
}

/// Body-facing turn of every outfield body (one model, whoever controls it, in every format).
/// Moving (`>= 0.5 m/s`): `21.4 deg/tick` falling linearly to `11.5 deg/tick` at 8.5 m/s, the
/// controlled player's long-standing 11v11 pivot (1280 deg/s at a jog, about twice a real pivot),
/// now every body's; the human's faster 5v5-only pivot (29.7 deg/tick) is dropped, since the format
/// does not change the body. Standing: a deliberate pivot of at most 3.5 deg/tick (210 deg/s; a
/// stick push from rest passes 0.5 m/s within two ticks, so a moving body never waits on it). A
/// change under 4 deg while standing or under 1 deg while moving is ignored, so facing never
/// twitches or dithers in place.
pub fn limit_facing_turn(cur: u16, target: u16, vel: Vec2) -> u16 {
    const PIVOT_BAM: i64 = 3_900;
    const SPRINT_MIN_BAM: i64 = 2_100;
    let spd = vel.len().to_milli().clamp(0, 8_500);
    let diff = (crate::math::angle_diff_bam(cur, target) as i32).abs();
    let dead = if spd < 500 { 728 } else { 182 };
    if diff < dead {
        return cur;
    }
    if spd < 500 {
        return crate::math::turn_toward_bam(cur, target, 637);
    }
    let max_bam = (PIVOT_BAM - (spd * (PIVOT_BAM - SPRINT_MIN_BAM)) / 8_500).clamp(SPRINT_MIN_BAM, PIVOT_BAM) as u16;
    crate::math::turn_toward_bam(cur, target, max_bam)
}

#[cfg(test)]
mod difficulty_tests {
    use super::*;
    use crate::config::SideController;
    use crate::snapshot::FixtureSnapshot;
    use crate::MatchSimulation;

    #[test]
    fn five_plans_keep_formations_separate() {
        for (formation, count) in [
            ("1-2-1", 5), ("2-2", 5), ("1-1-2", 5), ("2-1-1", 5),
            ("1-2-1", 11), ("unknown", 5), ("1-2-1", 5),
        ] {
            assert_eq!(planning_slots(formation, count).as_ref(), formation_shape(formation, count));
        }
    }

    #[test]
    fn five_valid_slots_hold_for_thirty_ticks_then_reassign() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.teams[0].formation = "1-2-1".into();
        let anchors = [-15000, -5000, 5000, 15000].map(|x| Vec2::from_milli(x, 0));
        for (p, pos) in state.players[0][1..].iter_mut().zip(anchors) {
            p.role = PlayerRole::Midfielder;
            p.pos = pos;
        }
        let ctx = ShapeCtx::new(&state, TeamSide::Home);
        let mut mem = TeamAiMemory::default();
        mem.ensure_len(5);
        mem.slot_of[1..].copy_from_slice(&[0, 2, 1, 3]);
        for tick in 1..=30 {
            assign_slots(&ctx, &state, &mut mem, &anchors);
            assert_eq!(mem.slot_ticks, tick);
            assert_eq!(&mem.slot_of[1..], &[0, 2, 1, 3]);
        }
        assign_slots(&ctx, &state, &mut mem, &anchors);
        assert_eq!(&mem.slot_of[1..], &[0, 1, 2, 3]);
        assert_eq!(mem.slot_ticks, 0);
    }

    #[test]
    fn five_slot_hold_never_preserves_a_duplicate_or_vacant_back_line() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.teams[0].formation = "1-2-1".into();
        let mut mem = TeamAiMemory::default();
        mem.ensure_len(5);
        let anchors = [Vec2::ZERO; 4];
        // Equal costs leave the first permutation in place, even on a tie.
        for player in &mut state.players[0][1..] {
            player.pos = Vec2::ZERO;
            player.role = PlayerRole::Midfielder;
        }
        let ctx = ShapeCtx::new(&state, TeamSide::Home);
        assign_slots(&ctx, &state, &mut mem, &anchors);
        assert_eq!(&mem.slot_of[1..], &[0, 1, 2, 3]);
        mem.slot_of[2] = 0;
        assign_slots(&ctx, &state, &mut mem, &anchors);
        assert_eq!(mem.slot_ticks, 0);
        let mut assigned = mem.slot_of[1..].to_vec();
        assigned.sort_unstable();
        assert_eq!(assigned, [0, 1, 2, 3]);
        let back = mem.slot_of.iter().position(|&slot| slot == 0).unwrap();
        state.players[0][back].sent_off = true;
        let ctx = ShapeCtx::new(&state, TeamSide::Home);
        assign_slots(&ctx, &state, &mut mem, &anchors);
        let mut remaining: Vec<_> = (1..5).filter(|&i| i != back).map(|i| mem.slot_of[i]).collect();
        remaining.sort_unstable();
        assert_eq!(remaining, [0, 1, 2]);
        assert_eq!(mem.slot_ticks, 0);
    }

    fn monotone(name: &str, v: [i64; 5], rising: bool) {
        for w in v.windows(2) {
            assert!(if rising { w[1] >= w[0] } else { w[1] <= w[0] }, "{name} not monotone: {v:?}");
        }
    }

    fn wide_pass() -> MatchState {
        let snap = FixtureSnapshot::sample_five_a_side(17);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.phase = MatchPhase::OpenPlay;
        state.tick = 40;
        state.controlled_idx = [4, 4];
        state.ball.owner = None;
        state.ball.pos = Vec3::from_milli(-22_000, 9_000, 0);
        state.ball.vel = Vec3::from_milli(-9_000, 0, 0);
        state.ball.pass_in_flight = Some(crate::state::PassInFlight {
            team: TeamSide::Away, passer_idx: 4, passer_id: String::new(),
            passer_name: String::new(), intended_receiver_idx: 2,
            target_pos: Vec2::from_milli(-26_000, 9_000), launched_tick: 39,
            receiver_was_offside: false,
        });
        for team in &mut state.players {
            for player in team {
                player.pos = Vec2::from_milli(5_000, -10_000);
                player.vel = Vec2::ZERO;
            }
        }
        state.players[0][0].pos = Vec2::from_milli(-31_000, 0);
        state.players[0][2].pos = Vec2::from_milli(-23_000, 9_000);
        state.players[1][2].pos = Vec2::from_milli(-25_000, 9_000);
        state
    }

    #[test]
    fn blind_side_pass_requires_a_read_before_leaving_shape() {
        let mut state = wide_pass();
        let home = TeamSide::Home;
        let chase = |state: &MatchState, controlled| {
            let mut mem = TeamAiMemory::default();
            elect_chaser(state, home, &mut mem, controlled, |_| 0);
            mem.chaser
        };
        // The pass comes from behind. The defender is two metres away
        // and has no prior pursuit to continue.
        state.players[0][2].pos = Vec2::from_milli(-24_000, 9_000);
        state.players[0][2].facing_bam = 32768;
        state.players[0][2].attributes.reactions = 40;
        state.rules.home_controller = SideController::Cpu(CpuDifficulty::Amateur);
        assert_eq!(chase(&state, 4), 0);
        state.five_defensive_reads = false;
        assert_eq!(chase(&state, 4), 2);
        state.five_defensive_reads = true;
        state.players[0][2].pos = Vec2::from_milli(-23_000, 9_000);
        assert_eq!(chase(&state, 4), 2);
        state.players[0][2].pos = Vec2::from_milli(-24_000, 9_000);
        state.players[0][2].facing_bam = 0;
        assert_eq!(chase(&state, 4), 2);
        state.players[0][2].facing_bam = 32768;
        state.rules.home_controller = SideController::Human;
        assert_eq!(chase(&state, 2), 2);
        state.tick = 45;
        state.rules.home_controller = SideController::Cpu(CpuDifficulty::Legendary);
        assert_eq!(chase(&state, 4), 2);
        state.rules.home_controller = SideController::Cpu(CpuDifficulty::Amateur);
        assert_eq!(chase(&state, 4), 0);
        state.tick = 49;
        state.players[0][2].attributes.reactions = 99;
        assert_eq!(chase(&state, 4), 2);
        state.players[0][2].attributes.reactions = 40;
        assert_eq!(chase(&state, 4), 0);
        state.tick = 54;
        assert_eq!(chase(&state, 4), 2);
    }

    #[test]
    fn five_interception_reassigns_a_lost_race_immediately() {
        let mut state = wide_pass();
        let mut mem = TeamAiMemory { chaser: 1, chaser_eval_tick: state.tick, ..Default::default() };
        elect_chaser(&state, TeamSide::Home, &mut mem, 4, |_| 0);
        assert_eq!(mem.chaser, 2);
        state.players[0][2].sent_off = true;
        elect_chaser(&state, TeamSide::Home, &mut mem, 4, |_| 0);
        assert_eq!(mem.chaser, 0);
    }

    #[test]
    fn five_interception_does_not_reverse_a_handoff_on_the_next_tick() {
        let mut state = wide_pass();
        let mut mem = TeamAiMemory { chaser: 1, ..Default::default() };
        elect_chaser(&state, TeamSide::Home, &mut mem, 4, |_| 0);
        assert_eq!(mem.chaser, 2);
        state.tick += 1;
        state.players[0][1].pos = state.players[0][2].pos;
        state.players[0][2].pos = Vec2::from_milli(5_000, -10_000);
        elect_chaser(&state, TeamSide::Home, &mut mem, 4, |_| 0);
        assert_eq!(mem.chaser, 2);
        state.tick += 15;
        elect_chaser(&state, TeamSide::Home, &mut mem, 4, |_| 0);
        assert_eq!(mem.chaser, 1);
    }

    #[test]
    fn five_interception_replacement_respects_the_difficulty_window() {
        let mut state = wide_pass();
        // The attacker can take it at tick four. A recovering defender
        // can challenge the first touch, but cannot reach the ball first.
        state.ball.vel = Vec3::from_milli(-2_000, 0, 0);
        state.players[1][2].pos = state.ball.pos.xy();
        state.players[0][2].pos = Vec2::from_milli(-22_500, 11_500);
        for level in CpuDifficulty::ALL {
            state.rules.home_controller = SideController::Cpu(level);
            let mut fresh = TeamAiMemory::default();
            let mut lost = TeamAiMemory { chaser: 1, ..Default::default() };
            elect_chaser(&state, TeamSide::Home, &mut fresh, 4, |_| 0);
            elect_chaser(&state, TeamSide::Home, &mut lost, 4, |_| 0);
            assert_eq!(lost.chaser, fresh.chaser, "{level:?}");
            match level {
                CpuDifficulty::Amateur | CpuDifficulty::SemiPro => assert_eq!(lost.chaser, 0),
                CpuDifficulty::WorldClass | CpuDifficulty::Legendary => assert_eq!(lost.chaser, 2),
                _ => {}
            }
        }
    }

    #[test]
    fn five_interception_rush_does_not_wave_a_closer_defender_away() {
        let mut state = wide_pass();
        let (intent, brain) = decide_goalkeeper(&state, TeamSide::Home, true);
        assert_eq!(brain.scenario, GkScenario::HumanRush);
        assert!(intent.sprint);
        state.gk_brain[0] = brain;
        update_team_plan(&state, TeamSide::Home);
        assert_eq!(elected_chaser(&state, TeamSide::Home), Some(2));
        assert_eq!(move_priority(&state, TeamSide::Home, 2), 0);
        let step = compute_outfield_ai_intent(&state, TeamSide::Home, 2);
        let to_ball = state.ball.pos.xy() - state.players[0][2].pos;
        assert!(step.move_dir.dot(to_ball) > Fp::ZERO);
        state.tick += 1;
        state.players[0][0].pos = Vec2::from_milli(-23_000, 9_000);
        update_team_plan(&state, TeamSide::Home);
        assert_eq!(elected_chaser(&state, TeamSide::Home), None);
        assert_eq!(move_priority(&state, TeamSide::Home, 0), 0);
    }

    #[test]
    fn five_square_outlet_checks_back_without_running_offside_or_into_a_teammate() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        for side in [TeamSide::Home, TeamSide::Away] {
            for team in &mut state.players {
                for p in team { p.pos = Vec2::from_milli(12_000, -8_000); }
            }
            let target = Vec2::from_milli(0, 8_000);
            let outlet = |s: &MatchState| open_passing_lane(s, side, 2, Vec2::ZERO, target);
            state.players[side.opponent().index()][1].pos = Vec2::from_milli(0, 4_000);
            let check = outlet(&state);
            assert!(check.x.to_milli() * side.attack_sign(false) < -1_000);
            assert_eq!(check.y, target.y);
            state.players[side.index()][3].pos = check;
            assert_eq!(outlet(&state), target);
        }
    }

    #[test]
    fn five_keeper_avoids_incoming_press_and_backwards_outlet() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        for side in [TeamSide::Home, TeamSide::Away] {
            let sign = side.attack_sign(false);
            let team = side.index();
            let other = side.opponent().index();
            for players in &mut state.players {
                for p in players { p.sent_off = true; p.vel = Vec2::ZERO; }
            }
            for i in 0..=2 { state.players[team][i].sent_off = false; }
            state.players[team][0].pos = Vec2::from_milli(-22_000 * sign, 0);
            state.players[team][1].pos = Vec2::from_milli(-10_000 * sign, 0);
            state.players[team][2].pos = Vec2::from_milli(-24_000 * sign, 6_000);
            state.players[other][3].sent_off = false;
            state.players[other][3].pos = Vec2::from_milli(-14_000 * sign, 3_000);
            let choose = |s: &MatchState| choose_safe_gk_distribution(s, side);
            assert_eq!(choose(&state).2.y, Fp::ZERO);
            state.players[other][3].vel = Vec2::from_milli(0, -6_000);
            assert_eq!(choose(&state).0, BTN_LOB);
            state.players[team][2].pos = Vec2::from_milli(-16_000 * sign, -9_000);
            let (button, _, aim) = choose(&state);
            assert_eq!(button, BTN_PASS);
            assert!(aim.y < Fp::ZERO);
        }
    }

    #[test]
    fn five_keeper_steps_out_when_cover_goes_to_ground() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        for side in [TeamSide::Home, TeamSide::Away] {
            let geo = GkGeo::new(&state, side);
            let ball = geo.point(Fp::from_int(6), Fp::ZERO);
            state.ball.owner = Some((side.opponent(), 4));
            state.ball.pos = Vec3::new(ball.x, ball.y, Fp::from_milli(110));
            for p in state.players[side.index()].iter_mut().skip(1) { p.pos = Vec2::ZERO; }
            state.players[side.index()][2].pos = geo.point(Fp::from_int(3), Fp::ZERO);
            let reads_break = |s: &MatchState| gk_one_v_one_carrier(s, side, &geo, false).is_some();
            assert!(!reads_break(&state));
            state.players[side.index()][2].action = PlayerActionState::Stumbled { ticks_left: 15 };
            assert!(reads_break(&state));
            state.players[side.index()][2].action = PlayerActionState::Normal;
            assert!(!reads_break(&state));
        }
    }

    #[test]
    fn five_fallen_marker_releases_his_runner() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.ball.owner = Some((TeamSide::Away, 4));
        state.controlled_idx[0] = 4;
        state.ball.pos = Vec3::from_milli(-21_000, 12_000, 110);
        for (i, y) in [(1, 10_000), (2, 2_000), (3, 7_000), (4, 12_000)] {
            state.players[0][i].pos = Vec2::from_milli(-22_000, y);
            state.players[1][i].pos = Vec2::from_milli(-21_000, y);
        }
        state.players[1][1].pos.x = Fp::from_milli(14_000);
        state.players[1][3].pos.x = Fp::from_milli(14_000);
        state.tick = 1;
        update_team_plan(&state, TeamSide::Home);
        assert_eq!(state.ai_memory.borrow()[0].mark_of[2], 2);
        state.players[0][2].action = PlayerActionState::Stumbled { ticks_left: 15 };
        state.tick += 1;
        update_team_plan(&state, TeamSide::Home);
        let mem = &state.ai_memory.borrow()[0];
        assert_eq!(mem.mark_of[2], AI_NONE);
        assert_eq!(mem.mark_of[3], 2);
    }

    #[test]
    fn five_support_avoids_the_shadow_without_stealing_an_occupied_lane() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        let target = Vec2::from_milli(8_000, 0);
        for team in &mut state.players {
            for p in team { p.pos = Vec2::from_milli(-9_000, 0); }
        }
        let outlet = |s: &MatchState| open_passing_lane(s, TeamSide::Home, 2, Vec2::ZERO, target);
        assert_eq!(outlet(&state), target);
        state.players[1][3].pos = Vec2::from_milli(4_000, 0);
        state.players[0][3].pos = Vec2::from_milli(8_000, 1_850);
        assert_eq!(outlet(&state), Vec2::from_milli(8_000, -1_850));
        state.players[0][4].pos = Vec2::from_milli(8_000, -1_850);
        assert_eq!(outlet(&state), target);
    }

    #[test]
    fn five_crossing_runners_do_not_pull_markers_across_each_other() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.ball.owner = Some((TeamSide::Away, 4));
        state.controlled_idx[0] = 4;
        for (i, y) in [(1, 10_000), (2, 2_000), (3, 7_000), (4, 12_000)] {
            state.players[0][i].pos = Vec2::from_milli(-22_000, y);
            state.players[1][i].pos = Vec2::from_milli(-21_000, y);
        }
        state.players[1][1].pos.x = Fp::from_milli(14_000);
        state.ball.pos = Vec3::from_milli(-21_000, 12_000, 110);
        for tick in 1..=100 {
            state.tick = tick;
            let offset = i64::from(tick.saturating_sub(10)) * 100;
            state.players[1][2].pos.y = Fp::from_milli(offset);
            state.players[1][3].pos.y = Fp::from_milli(9_000 - offset);
            update_team_plan(&state, TeamSide::Home);
            for idx in [2, 3] { outfield_shape_intent(&state, TeamSide::Home, idx); }
            let m = &state.ai_memory.borrow()[0];
            let pair = &m.mark_of[2..4];
            // The movement targets must follow the handoff too. Remaining
            // at the wide slot leaves the centre open despite a valid mark.
            if tick == 55 {
                for idx in [2, 3] {
                    assert!((m.target[idx].y - Fp::from_milli(4_500)).abs() < Fp::from_int(3));
                }
            }
            assert!(m.target[2].y < m.target[3].y);
            assert!(pair == [2, 3] || pair == [3, 2], "lost a runner at {tick}: {pair:?}");
            if tick <= 55 { assert_eq!(pair, &[2, 3]); }
            if tick == 80 { assert_eq!(pair, &[3, 2]); }
        }
    }

    #[test]
    fn five_marks_crossing_runs_and_keeper_reads_only_possessed_dribbles() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        let goal = Vec2::from_milli(-1_000, 0);
        assert_eq!(marking_shift(Vec2::from_milli(6_000, 0), goal, 250), Vec2::ZERO);
        for sign in [-1, 1] {
            let cut = Vec2::from_milli(0, sign * 7_000);
            assert_eq!(marking_shift(cut, goal, 250), Vec2::from_milli(0, sign * 950));
            state.players[1][1].vel = cut;
            state.ball.owner = Some((TeamSide::Away, 1));
            let read = set_ball_reference(&state, TeamSide::Home, Vec2::ZERO);
            assert!(read.y.to_milli() * sign > 0 && read.y.abs() <= Fp::from_milli(550));
            state.ball.owner = None;
            assert_eq!(set_ball_reference(&state, TeamSide::Home, Vec2::ZERO), Vec2::ZERO);
        }
    }

    #[test]
    fn five_wide_runners_react_to_switch_without_losing_cover_or_crossing_paths() {
        let snap = FixtureSnapshot::sample_five_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.phase = MatchPhase::OpenPlay;
        state.ball.owner = Some((TeamSide::Home, 1));
        state.players[0][2].pos = Vec2::from_milli(23_000, -2_000);
        state.players[0][3].pos = Vec2::from_milli(23_000, 2_000);
        state.players[0][4].pos = Vec2::from_milli(12_000, 0);
        {
            let mut mem = state.ai_memory.borrow_mut();
            mem[0].ensure_len(5);
            for j in [2, 3] {
                mem[0].run_role[j] = RUN_BOX;
                mem[0].run_end[j] = Vec2::from_milli(30_000, 0);
            }
        }
        for wing in [-1, 1] {
            state.tick += RUN_RESCORE_TICKS;
            state.players[0][1].pos = Vec2::from_milli(24_000, wing * 17_000);
            state.ball.pos = Vec3::from_milli(24_200, wing * 17_000, 0);
            update_run_arbiter(&state, TeamSide::Home);
            let m = &state.ai_memory.borrow()[0];
            assert!(m.run_end[2].y < Fp::ZERO && m.run_end[3].y > Fp::ZERO);
            assert!(m.run_end[2].x <= compute_onside_limit_x(&state, TeamSide::Home));
            assert_ne!(m.run_role[4], RUN_BOX);
        }
    }

    #[test]
    fn onside_limit_counts_level_defenders_and_excludes_dismissed_players() {
        let snap = FixtureSnapshot::sample_eleven_a_side(7);
        let mut state = MatchSimulation::new(&snap).unwrap().state().clone();
        state.rules.offsides_enabled = true;
        state.ball.pos = Vec3::ZERO;
        for side in [TeamSide::Home, TeamSide::Away] {
            let sign = side.attack_sign(state.second_half_swapped());
            let opp = side.opponent().index();
            for (i, player) in state.players[opp].iter_mut().enumerate() {
                player.sent_off = i > 2;
                let distance = [20_000, 30_000, 30_000].get(i).copied().unwrap_or(40_000);
                player.pos.x = Fp::from_milli(sign * distance);
            }
            assert_eq!(compute_onside_limit_x(&state, side), Fp::from_milli(sign * 29_650));
            state.players[opp][2].sent_off = true;
            assert_eq!(compute_onside_limit_x(&state, side), Fp::from_milli(sign * 19_650));
            state.players[opp][1].sent_off = true;
            let fallback = state.format.half_length().to_milli() - 350;
            assert_eq!(compute_onside_limit_x(&state, side), Fp::from_milli(sign * fallback));
        }
    }

    #[test]
    fn changing_flight_inputs_without_advancing_time_cannot_reuse_stale_predictions() {
        let f = Flight {
            pos: Vec3::from_milli(9_000, 7_000, 1_200),
            vel: Vec3::from_milli(18_000, 10_000, 2_000),
            spin_side: Fp::ONE,
            spin_top: Fp::ONE,
            half_len: Fp::from_int(52),
            half_wid: Fp::from_int(34),
        };
        let original = f.waypoints();
        for changed in [
            Flight { pos: Vec3::ZERO, ..f },
            Flight { vel: Vec3::ZERO, ..f },
            Flight { spin_side: -Fp::ONE, ..f },
            Flight { spin_top: -Fp::ONE, ..f },
            Flight { half_len: Fp::from_int(10), ..f },
            Flight { half_wid: Fp::from_int(8), ..f },
        ] {
            let expected = integrate_flight(changed);
            assert_ne!(original, expected);
            assert_eq!(changed.waypoints(), expected);
            assert_eq!(changed.waypoints(), expected);
            assert_eq!(f.waypoints(), original);
        }
    }

    /// The arrive rule's turning circle (`loose_ball_inside_turn`): at 6 m/s along +x a ball
    /// 1 m to the side lies inside the 1.35 m circle (Agility 70 grip 26.6 m/s^2), one 3 m ahead
    /// does not, and below the 4.5 m/s free-turn speed no target is inside.
    #[test]
    fn arrive_rule_turning_circle() {
        let snap = FixtureSnapshot::sample_five_a_side(1);
        let sim = MatchSimulation::new(&snap).unwrap();
        let mut p = sim.state().players[0][2].clone();
        p.attributes.acceleration = 70;
        p.attributes.dribbling = 70;
        p.pos = Vec2::ZERO;
        p.vel = Vec2::from_milli(6_000, 0);
        let grip = crate::avoidance::turn_grip_mm_s2(&p.attributes);
        let r_mm = 6_000 * 6_000 / grip;
        assert!((1_300..=1_400).contains(&r_mm), "turning radius {r_mm} mm");
        assert!(loose_ball_inside_turn(&p, Vec2::from_milli(0, 1_000)));
        assert!(loose_ball_inside_turn(&p, Vec2::from_milli(300, -1_200)));
        assert!(!loose_ball_inside_turn(&p, Vec2::from_milli(3_000, 0)));
        assert!(!loose_ball_inside_turn(&p, Vec2::from_milli(0, 3_000)));
        p.vel = Vec2::from_milli(4_000, 0);
        assert!(!loose_ball_inside_turn(&p, Vec2::from_milli(0, 1_000)));
    }

    #[test]
    fn level_profiles_are_indexed_by_level_and_monotone_on_every_axis() {
        for d in CpuDifficulty::ALL {
            assert_eq!(level_profile(d).level, d);
        }
        let k = |f: fn(&LevelProfile) -> i64| -> [i64; 5] { core::array::from_fn(|i| f(&LEVEL_PROFILES[i])) };
        // Reaction speed: faster with level.
        monotone("decision_cadence", k(|p| i64::from(p.decision_cadence)), false);
        monotone("cp_react_ticks", k(|p| i64::from(p.cp_react_ticks)), false);
        monotone("shape_react_pm", k(|p| p.shape_react_pm), true);
        monotone("gk_react_extra_ticks", k(|p| p.gk_react_extra_ticks), false);
        // Attacking intelligence: safer reads, more inventive options, better chances only.
        monotone("pass_safety_ticks", k(|p| i64::from(p.pass_safety_ticks)), true);
        monotone("pass_read_err_ticks", k(|p| i64::from(p.pass_read_err_ticks)), false);
        monotone("see_options_pm", k(|p| p.see_options_pm), true);
        monotone("shot_min_quality_pm", k(|p| p.shot_min_quality_pm), true);
        monotone("shot_take_at_gate_pm", k(|p| p.shot_take_at_gate_pm), false);
        monotone("shot_aim_pm", k(|p| p.shot_aim_pm), true);
        // Defending intelligence: tighter contain, quicker and better-timed tackles, more reads.
        monotone("contain_mm", k(|p| p.contain_mm), false);
        monotone("tackle_cadence", k(|p| p.tackle_cadence), false);
        monotone("tackle_window_mm", k(|p| p.tackle_window_mm), true);
        monotone("intercept_contest_ticks", k(|p| i64::from(p.intercept_contest_ticks)), true);
        monotone("shape_err_pm", k(|p| p.shape_err_pm), false);
        // Marking: tighter, longer-held.
        monotone("mark_dist_mm", k(|p| p.mark_dist_mm), false);
        monotone("mark_hold", k(|p| i64::from(p.mark_hold)), false);
        monotone("teammate_contain_zone_pm", k(|p| p.teammate_contain_zone_pm), true);
        // Execution error falls with level.
        monotone("shot_err_pm", k(|p| p.shot_err_pm), false);
        monotone("shot_sky_pm", k(|p| p.shot_sky_pm), false);
        monotone("pass_err_pm", k(|p| p.pass_err_pm), false);
        monotone("charge_err_units", k(|p| p.charge_err_units), false);
    }

    #[test]
    fn professional_and_world_class_keep_the_old_normal_and_hard_values() {
        let pro = level_profile(CpuDifficulty::Professional);
        let wc = level_profile(CpuDifficulty::WorldClass);
        assert_eq!((pro.decision_cadence, wc.decision_cadence), (9, 5));
        assert_eq!((pro.cp_react_ticks, wc.cp_react_ticks), (9, 6));
        assert_eq!((pro.shape_react_pm, wc.shape_react_pm), (230, 360));
        assert_eq!((pro.shape_err_pm, wc.shape_err_pm), (1_000, 550));
        assert_eq!((pro.mark_hold, wc.mark_hold), (28, 20));
        assert_eq!((pro.contain_mm, wc.contain_mm), (1_020, 780));
        assert_eq!((pro.presser_gap_adj_mm, wc.presser_gap_adj_mm), (0, -100));
        assert_eq!((pro.tackle_cadence, pro.tackle_reach_mm), (20, 1_100));
        assert_eq!((wc.tackle_cadence, wc.tackle_reach_mm), (12, 1_180));
        assert_eq!((pro.gk_claim_base, pro.gk_sweep_base, pro.gk_judgement_err_ticks), (6, 9, 2));
        assert_eq!((wc.gk_claim_base, wc.gk_sweep_base, wc.gk_judgement_err_ticks), (4, 7, 0));
        assert_eq!((pro.pass_safety_ticks, wc.pass_safety_ticks), (4, 5));
        assert_eq!((pro.pass_safety_weight, wc.pass_safety_weight), (150, 230));
    }

    #[test]
    fn human_side_ai_plays_the_fixed_level_and_carries_no_cpu_execution_error() {
        let mut snap = FixtureSnapshot::sample_five_a_side(5);
        for d in CpuDifficulty::ALL {
            snap.rules.home_controller = SideController::Human;
            snap.rules.away_controller = SideController::Cpu(d);
            let sim = MatchSimulation::new(&snap).unwrap();
            let st = sim.state();
            assert_eq!(side_ai_level(st, TeamSide::Home), HUMAN_SIDE_AI_LEVEL);
            assert_eq!(side_gk_difficulty(st, TeamSide::Home), HUMAN_SIDE_AI_LEVEL);
            assert_eq!(side_ai_level(st, TeamSide::Away), d);
            assert_eq!(cpu_shot_error_pm(st, TeamSide::Home), 1_000);
            assert_eq!(cpu_pass_error_pm(st, TeamSide::Home), 1_000);
            assert_eq!(cpu_shot_sky_pm(st, TeamSide::Home), 0);
            assert_eq!(cpu_touch_adjust_mm_s(st, TeamSide::Home), 0);
            assert_eq!(cpu_shot_error_pm(st, TeamSide::Away), level_profile(d).shot_err_pm);
            // A person's kick on the human side carries none; the CPU's virtual user driving the
            // human side (the auto-pilot) carries the human side's AI level; a CPU side carries its
            // own level whichever frame drives it.
            assert!(execution_profile(st, TeamSide::Home, false).is_none());
            let auto = execution_profile(st, TeamSide::Home, true).expect("auto-pilot profile");
            assert_eq!(auto, level_profile(HUMAN_SIDE_AI_LEVEL));
            assert_eq!(shot_error_pm(Some(auto)), auto.shot_err_pm);
            for vu in [false, true] {
                let away = execution_profile(st, TeamSide::Away, vu).expect("CPU side profile");
                assert_eq!(away, level_profile(d));
            }
        }
    }

    #[test]
    fn shot_quality_follows_distance_angle_and_pressure() {
        let mut snap = FixtureSnapshot::sample_eleven_a_side(7);
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Professional);
        let sim = MatchSimulation::new(&snap).unwrap();
        let mut st = sim.state().clone();
        let side = TeamSide::Home;
        let sign = side.attack_sign(st.second_half_swapped());
        let gx = st.format.half_length().to_milli() * sign;
        // Clear the opponents out of the way (deep in their own half, far behind the shooter) and
        // face the shooter at goal.
        for (i, o) in st.players[1].iter_mut().enumerate().skip(1) {
            o.pos = Vec2::from_milli(-gx * 9 / 10, (i as i64 - 5) * 3_000);
        }
        // Their keeper set on his line, centred.
        st.players[1][0].pos = Vec2::from_milli(gx - sign * 500, 0);
        st.players[0][9].facing_bam = Vec2::new(Fp::from_int(sign as i32), Fp::ZERO).to_bam();
        st.players[0][9].vel = Vec2::ZERO;
        let at = |st: &MatchState, d_mm: i64, y_mm: i64| shot_quality_pm(st, side, 9, Vec2::from_milli(gx - sign * d_mm, y_mm));
        let q6 = at(&st, 6_000, 0);
        let q11 = at(&st, 11_000, 0);
        let q18 = at(&st, 18_000, 0);
        let q25 = at(&st, 25_000, 0);
        assert!(q6 > q11 && q11 > q18 && q18 > q25, "{q6} {q11} {q18} {q25}");
        // Penalty-spot open play is about 0.15-0.2 xG, 18 m about 0.07.
        assert!((150..=230).contains(&q11), "q11 = {q11}");
        assert!((50..=100).contains(&q18), "q18 = {q18}");
        // A tight angle is worth less than the same distance central.
        assert!(at(&st, 6_000, 9_000) < q11);
        // A defender at the shooter's side lowers the chance.
        st.players[1][5].pos = Vec2::from_milli(gx - sign * 11_000, 900);
        assert!(at(&st, 11_000, 0) < q11);
    }
}
