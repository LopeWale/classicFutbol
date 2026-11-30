#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic, clippy::float_cmp)]

//! `psfc-sim`: Pure deterministic fixed-point football simulation core for Parallel Season FC.
//!
//! Default Phase 1 match format is **5v5** (`4` outfield players + `1` goalkeeper per side) on a
//! `56m × 36m` outdoor pitch, parameterized via [`config::MatchFormat`] to expand cleanly to `11v11`.

pub mod ai;
pub mod avoidance;
pub mod config;
pub mod events;
pub mod input;
pub mod math;
pub mod referee;
pub mod rng;
pub mod sim;
pub mod snapshot;
pub mod space;
pub mod state;

pub use config::{CpuDifficulty, MatchFormat, RuleSet, SideController, TeamSide, TICKS_PER_SECOND};
pub use events::{MatchEvent, MatchEventType, PlayerMatchStats};
pub use input::{
    AssistLevel, AutoSwitchMode, AutoSwitchMoveAssist, ControlSettings, DefendingMode, InputFrame,
    BTN_CONTAIN, BTN_FINESSE, BTN_GK_RUSH, BTN_PACE_CONTROL, BTN_SKILL, BTN_TEAMMATE_CONTAIN,
};
pub use math::{Fp, Vec2, Vec3};
pub use referee::{
    RefereeCall, RefereeProfile, RulesProfile, RulesProfileChoice, Strictness, AdvantageTendency, FUTSAL_LAWS_EDITION,
    LAWS_EDITION, RUSH_RULES,
};
pub use sim::{MatchSimulation, SimError};
pub use snapshot::{
    sample_arsenal, sample_manchester_united, FixtureSnapshot, PlayerAttributes, PlayerRole,
    PlayerSnapshot, TeamSnapshot, GAMEPLAY_VERSION,
};
pub use state::{
    BallState, ContactInfo, GkScenario, GoalkeeperBrain, MatchPhase, MatchState, PlayerActionState,
    PlayerState, PossessionContext, RestartKind, DIVE_CONTACT_TICKS, DIVE_GROUND_TICKS,
    DIVE_KIND_FULL, DIVE_KIND_LOW, DIVE_KIND_MID, DIVE_KIND_REFLEX, DIVE_LAUNCH_END_TICKS,
    DIVE_TOTAL_TICKS, GETUP_TOTAL_TICKS, GkRecovery, GK_BRANCH_DEAD_BALL, GK_BRANCH_GATHER,
    GK_BRANCH_REDIVE, GK_BRANCH_SCRAMBLE, GK_MAX_CHAIN,
};
