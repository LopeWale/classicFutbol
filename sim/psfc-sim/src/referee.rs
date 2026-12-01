//! The referee: one function that applies the Laws of the Game to every contact the physics
//! produces, the same way for all 22 players (FIFA 12: "one referee for every point of contact",
//! strictness per referee, a disciplined CPU through AI tackle choice, never through the referee).
//!
//! Edition: [`LAWS_EDITION`] for 11-a-side, EA SPORTS FC Rush ([`RUSH_RULES`]) for 5-a-side
//! (see [`RulesProfile`] and `docs/referee-and-laws.md`). Law 5 leaves every judgement to "the
//! opinion of the referee" and Law 12 gives no numeric threshold for careless, reckless or
//! excessive force, so every speed below is a design choice, one choice for every body.
//!
//! The referee does not move anybody. It reads positions, velocities, facings, actions and the
//! ball once per open-play tick (after the contact resolver has run) and from the tackle
//! resolver, and returns calls; `sim.rs` turns a call into a restart, a card and advantage.

use crate::config::{MatchFormat, RuleSet, TeamSide};
use crate::math::{Fp, Vec2};
use crate::rng::DeterministicRng;
use crate::state::{MatchState, PlayerActionState};
use serde::{Deserialize, Serialize};

/// Laws edition the 11-a-side referee applies.
pub const LAWS_EDITION: &str = "IFAB Laws of the Game 2026/27 (in force from 1 July 2026)";
/// Futsal edition checked for the 5-a-side decision (contact test identical to Law 12; the 5v5
/// mode does not play futsal rules, see [`RulesProfile::Rush`]).
pub const FUTSAL_LAWS_EDITION: &str = "FIFA Futsal Laws of the Game 2026/27 (in force from 22 October 2026)";
/// Rule set the 5-a-side mode follows.
pub const RUSH_RULES: &str = "EA SPORTS FC 25/26 Rush (EA Pitch Notes: FC 25 Rush deep dive)";

/// Law 12.3 (2025/26 onward): the keeper may control the ball with his hands for 8 s.
pub const KEEPER_HAND_LIMIT_TICKS: u16 = 8 * 60;
/// Rush blue card: sidelined for one minute of running clock.
pub const SIN_BIN_TICKS: u16 = 60 * 60;
/// Rush: the sin-bin timer drops 15 s for every goal the sidelined player's team concedes.
pub const SIN_BIN_GOAL_CREDIT_TICKS: u16 = 15 * 60;
/// Advantage window ("at that time or within a few seconds", Law 5), Normal tendency.
pub const ADVANTAGE_TICKS: u8 = 150;
/// Advantage window inside the penalty area: the referee waits for the shot only.
pub const ADVANTAGE_BOX_TICKS: u8 = 90;

/// Body-contact threshold between two bodies' centres (mm): the 0.81 m shell sum plus 2 cm.
pub const CONTACT_MM: i64 = 830;
/// An open episode ends once the pair is this far apart (hysteresis).
pub const CONTACT_RELEASE_MM: i64 = 880;
/// Near-miss band for impeding without contact (centre distance, mm).
pub const NEAR_MISS_MM: i64 = 1_050;
/// Playing distance (IFAB Glossary: the reach of an extended leg, "depends on the physical size
/// of the player"): horizontal reach from the body centre, and the highest ball counted (a jump).
pub const PLAYING_DISTANCE_MM: i64 = 1_000;
pub const PLAYING_HEIGHT_MM: i64 = 2_300;

// ---- Grading thresholds (Average referee; mm/s of the force index, see `charge_force`).
/// Bearing weights (permille): a charge into the back is "at minimum reckless" when hard (USSF
/// Advice to Referees 12.A.4), a side-to-side shoulder duel is the IFAB fair-charge case.
pub const BEARING_BEHIND_MILLI: i64 = 1_400;
pub const BEARING_SIDE_MILLI: i64 = 1_000;
pub const BEARING_FRONT_MILLI: i64 = 900;
/// Charge by a challenger who is within playing distance of the ball himself (a challenge for
/// the ball): only a hard hit, mostly into the back, is an offence.
pub const CONTEST_CARELESS: i64 = 10_000;
pub const CONTEST_RECKLESS: i64 = 12_700;
pub const CONTEST_EXCESSIVE: i64 = 15_700;
/// Charge into the player with the ball by a challenger who cannot play it.
pub const ONMAN_CARELESS: i64 = 9_000;
pub const ONMAN_RECKLESS: i64 = 11_700;
pub const ONMAN_EXCESSIVE: i64 = 14_700;
/// Charge into the back of an opponent with the ball out of playing distance of both
/// (impeding with contact). Side-by-side and head-on contact off the ball plays on.
pub const OFFBALL_CARELESS: i64 = 9_000;
pub const OFFBALL_RECKLESS: i64 = 11_800;
pub const OFFBALL_EXCESSIVE: i64 = 14_700;
/// Path cut: the speed (mm/s) of the runner who was blocked.
pub const PATH_CUT_CARELESS: i64 = 6_500;
/// A challenge on the keeper needs the challenger moving into him at this speed (mm/s): brushing
/// past a keeper is not a challenge.
pub const KEEPER_CHALLENGE_MM_S: i64 = 5_000;
/// ... and only once the keeper has held the ball this long (ticks): an attacker still going for
/// the ball as the keeper takes it is not challenging a keeper in control; after a third of a
/// second he could have pulled out ("acts without precaution", Law 12 careless).
pub const KEEPER_SETTLED_TICKS: u16 = 20;
/// Tackle that takes the man before the ball: base force by kind, plus the closing speed share.
pub const TACKLE_BASE_STANDING: i64 = 2_000;
pub const TACKLE_BASE_SLIDE: i64 = 3_000;
pub const TACKLE_SPEED_SHARE_STANDING_MILLI: i64 = 500;
pub const TACKLE_SPEED_SHARE_SLIDE_MILLI: i64 = 700;
/// Extra force when the ball had already gone (late challenge).
pub const TACKLE_LATE_BONUS: i64 = 900;
pub const TACKLE_CARELESS: i64 = 2_600;
pub const TACKLE_RECKLESS: i64 = 5_200;
pub const TACKLE_EXCESSIVE: i64 = 9_500;
/// Tackle that plays the ball first and clips the man on the follow-through: only a hard lunge
/// counts ("controlled action to play the ball", PGMOL 2024/25; FIFA 10 lets these go).
pub const FOLLOW_THROUGH_CARELESS: i64 = 7_000;
pub const FOLLOW_THROUGH_RECKLESS: i64 = 9_000;
/// Sustained one-sided push off the ball: ticks of pushing with the victim driven off his line.
pub const PUSH_SUSTAIN_TICKS: u16 = 90;
pub const PUSH_INTO_MM_S: i64 = 1_500;
/// Lateral deflection (mm/s, away from the pusher, beyond the victim's own line) or a brake to
/// 55% of his onset speed counts as driven off his line; only for a victim who was running.
pub const PUSH_DRIVE_MM_S: i64 = 1_200;
pub const PUSH_MIN_RUN_MM_S: i64 = 3_000;
/// A path cut is judged only when the blocked runner is this close to the ball (mm).
pub const PATH_CUT_BALL_MM: i64 = 5_000;
/// The impeder of a path cut moves at most this fast (mm/s).
pub const PATH_CUT_MAX_IMPEDER_MM_S: i64 = 5_000;
/// Off the ball, a victim counts as involved in play within this distance of the ball (mm).
pub const INVOLVED_BALL_MM: i64 = 15_000;
/// Push-and-pull hold on the carrier: material-impact score line (PGMOL "sustained and
/// impactful"), and the bonus for pulling from directly behind / discount from the side.
pub const HOLD_IMPACT_LINE: i64 = 60;
pub const HOLD_FROM_BEHIND: i64 = 25;
pub const HOLD_FROM_SIDE: i64 = 20;
/// Referee judgement noise (permille of the force index, uniform +-).
pub const JUDGEMENT_NOISE_MILLI: i32 = 60;

// =====================================================================================
// Rules profile
// =====================================================================================

/// Long-term stamina floor (permille): a High-work-rate midfielder ends a 90-minute match near 450
/// (`docs/transition-and-defending.md` section 9); nobody drops below 150.
pub const STAMINA_FLOOR_LONG_TERM_PM: i32 = 150;
/// Short-term stamina floor (permille): a body that only spends short-term stamina keeps at least
/// 58 % (about -10 % top speed at the floor, the drop after a peak period, Vigh-Larsen 2025).
pub const STAMINA_FLOOR_SHORT_TERM_PM: i32 = 580;

/// Which rule book a match plays. `Auto` (the default, also for old RuleSet JSON) picks
/// [`RulesProfile::Rush`] for 5-a-side and [`RulesProfile::Laws`] for 11-a-side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RulesProfileChoice {
    #[default]
    Auto,
    Laws,
    Rush,
}

/// The resolved rule book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RulesProfile {
    /// [`LAWS_EDITION`]: direct and indirect free kicks, yellow / second yellow / red, keeper
    /// bookable like anyone, two halves, offside from the halfway line, keeper free to roam.
    Laws,
    /// [`RUSH_RULES`] on the sim's Rush pitch (63.7 x 46.6 m, 7.32 m goals): one stopped-clock
    /// period, offside only in the attacking third, every free kick indirect, a penalty for a foul
    /// in the box, two yellows or a red-card offence give a blue card (one minute in the sin bin,
    /// 15 s off per goal conceded), keepers exempt from yellow and blue cards. Law 12's contact
    /// test (identical in the futsal Laws) judges the contact itself.
    Rush,
}

impl RulesProfile {
    pub fn resolve(choice: RulesProfileChoice, format: &MatchFormat) -> Self {
        match choice {
            RulesProfileChoice::Laws => Self::Laws,
            RulesProfileChoice::Rush => Self::Rush,
            RulesProfileChoice::Auto => {
                if format.players_per_side <= 6 {
                    Self::Rush
                } else {
                    Self::Laws
                }
            }
        }
    }

    #[inline]
    pub fn of(state: &MatchState) -> Self {
        Self::resolve(state.rules.profile, &state.format)
    }

    #[inline]
    pub fn of_rules(rules: &RuleSet, format: &MatchFormat) -> Self {
        Self::resolve(rules.profile, format)
    }

    /// Direct free kicks exist (Laws); Rush free kicks are always indirect.
    #[inline]
    pub const fn direct_free_kicks(self) -> bool {
        matches!(self, Self::Laws)
    }

    /// Red-card offences and second yellows give a one-minute blue card instead of a sending-off.
    #[inline]
    pub const fn sin_bin(self) -> bool {
        matches!(self, Self::Rush)
    }

    /// Keepers can be cautioned and sent off (Laws); Rush keepers are exempt from cards.
    #[inline]
    pub const fn keeper_cardable(self) -> bool {
        matches!(self, Self::Laws)
    }

    /// One continuous period of `2 * half_duration_ticks` (Rush), else two halves.
    #[inline]
    pub const fn single_period(self) -> bool {
        matches!(self, Self::Rush)
    }

    /// How far past the halfway line, toward the goal being attacked, offside starts to apply
    /// (mm). Laws: the halfway line (Law 11: an attacker in his own half is never offside). Rush:
    /// "dotted offside lines, placed at one-third of the pitch's length on each side. Once a
    /// player crosses the offside line in their attacking third, regular offside rules apply"
    /// (EA, FC 25 Rush Deep Dive), i.e. a sixth of the pitch length past halfway.
    #[inline]
    pub const fn offside_zone_mm(self, format: &MatchFormat) -> i64 {
        match self {
            Self::Laws => 0,
            Self::Rush => format.pitch_length_mm / 2 / 3,
        }
    }

    /// Pressing Shoot (no lob, no finesse) clears the ball instead of shooting when the kicker's
    /// progress (from the halfway line toward the goal he attacks) is below this line. Rush: "players
    /// can take shots at the opponent's goal from before the halfway line, as long as they have
    /// crossed their own defensive offside line. Attempts made from before the defensive offside
    /// line will result in a clearance" (EA, FC 25 Rush Deep Dive), the line a third of the half
    /// from halfway. Laws: the sim's own-half clearance zone, deeper than 56 % of the half.
    #[inline]
    pub fn shot_clearance_line(self, format: &MatchFormat) -> Fp {
        let half_len = format.half_length();
        match self {
            Self::Laws => -half_len.mul(Fp::from_milli(560)),
            Self::Rush => -half_len.div(Fp::from_int(3)),
        }
    }

    /// Long-term (match) stamina depletion. Rush has none: "Substitutions are not a part of Rush.
    /// This means players won't have to worry about injuries or long-term stamina depletion, as
    /// only short-term stamina will be affected during matches" (EA, FC 25 Rush Deep Dive). Under
    /// the Laws a sprint costs long-term stamina that only rest restores (FIFA's long-term bar);
    /// under Rush it costs short-term stamina that jogging restores. The body that spends it (top
    /// speed `0.76 + 0.24 x stamina`) is the same in both (`docs/one-player-model.md`).
    #[inline]
    pub const fn long_term_stamina(self) -> bool {
        matches!(self, Self::Laws)
    }

    /// Lowest stamina (permille) a sprint or a collision can take a body to: the long-term floor
    /// ([`STAMINA_FLOOR_LONG_TERM_PM`]) under the Laws, the short-term floor
    /// ([`STAMINA_FLOOR_SHORT_TERM_PM`]) where only short-term stamina is spent (Rush).
    #[inline]
    pub const fn stamina_floor_pm(self) -> i32 {
        if self.long_term_stamina() {
            STAMINA_FLOOR_LONG_TERM_PM
        } else {
            STAMINA_FLOOR_SHORT_TERM_PM
        }
    }

    pub const fn source(self) -> &'static str {
        match self {
            Self::Laws => LAWS_EDITION,
            Self::Rush => RUSH_RULES,
        }
    }
}

// =====================================================================================
// Referee profile (per-referee strictness, FIFA 12/14 style)
// =====================================================================================

/// FIFA 14's three-step scale (Lenient / Average / Strict, separately for fouls and cards).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Strictness {
    Lenient,
    #[default]
    Average,
    Strict,
}

impl Strictness {
    /// Threshold scale (permille): a lenient referee needs more force before he whistles.
    #[inline]
    pub const fn threshold_milli(self) -> i64 {
        match self {
            Self::Lenient => 1_150,
            Self::Average => 1_000,
            Self::Strict => 880,
        }
    }
}

/// How readily the referee plays advantage (Law 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AdvantageTendency {
    Rarely,
    #[default]
    Normal,
    Often,
}

impl AdvantageTendency {
    #[inline]
    pub const fn window_ticks(self) -> u8 {
        match self {
            Self::Rarely => 120,
            Self::Normal => ADVANTAGE_TICKS,
            Self::Often => 180,
        }
    }

    /// Deepest offence position (permille of half-length, signed progress toward the victim's
    /// attacking goal) where advantage is still considered: "the closer to the opponents' goal,
    /// the more effective" (Law 5 practical guidelines).
    #[inline]
    pub const fn min_progress_permille(self) -> i64 {
        match self {
            Self::Rarely => 0,
            Self::Normal => -250,
            Self::Often => -500,
        }
    }
}

/// The match referee. Stored on [`RuleSet::referee`] with a serde default (Average / Average /
/// Normal), so old RuleSet JSON loads with the average referee.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RefereeProfile {
    #[serde(default)]
    pub foul_strictness: Strictness,
    #[serde(default)]
    pub card_strictness: Strictness,
    #[serde(default)]
    pub advantage: AdvantageTendency,
}

// =====================================================================================
// Call payload (carried on MatchEvent::call)
// =====================================================================================

/// The offence, in Law 12's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offence {
    /// "charges" (body contact; shoulder charges within playing distance are fair).
    Charge,
    /// "tackles or challenges" (standing tackle).
    Tackle,
    /// Sliding tackle ("tackles or challenges"; "lunges" for serious foul play).
    SlideTackle,
    /// "holds an opponent" (the push-and-pull action on the carrier).
    Holding,
    /// "pushes" (sustained one-sided push off the ball).
    Push,
    /// "impedes an opponent with contact" (direct free kick since 2016/17).
    ImpedingWithContact,
    /// "impedes the progress of an opponent without any contact being made" (indirect).
    Impeding,
    /// Challenge on a goalkeeper in control of the ball with his hands.
    ChallengeOnKeeper,
    /// Keeper controlled the ball with his hands for more than 8 seconds (corner kick).
    KeeperHandlingTime,
}

impl Offence {
    /// An attempt to play the ball or a challenge for the ball (the penalty-area DOGSO / SPA
    /// discount of Law 12). Holding, pushing, impeding and charging the keeper are not.
    #[inline]
    pub const fn attempt_to_play_ball(self) -> bool {
        matches!(self, Self::Charge | Self::Tackle | Self::SlideTackle)
    }

    #[inline]
    pub const fn involves_contact(self) -> bool {
        !matches!(self, Self::Impeding | Self::KeeperHandlingTime)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Charge => "charge",
            Self::Tackle => "tackle",
            Self::SlideTackle => "sliding tackle",
            Self::Holding => "holding",
            Self::Push => "push",
            Self::ImpedingWithContact => "impeding with contact",
            Self::Impeding => "impeding",
            Self::ChallengeOnKeeper => "challenge on the goalkeeper",
            Self::KeeperHandlingTime => "keeper holding the ball over 8 s",
        }
    }
}

/// Law 12's three manners for the first-list offences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoulGrade {
    /// "lack of attention or consideration ... No disciplinary sanction is needed."
    Careless,
    /// "disregard to the danger to, or consequences for, an opponent" — caution.
    Reckless,
    /// "exceeds the necessary use of force and/or endangers the safety" — sending-off.
    ExcessiveForce,
}

impl FoulGrade {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Careless => "careless",
            Self::Reckless => "reckless",
            Self::ExcessiveForce => "excessive force",
        }
    }
}

/// Restart awarded for the offence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestartAward {
    #[default]
    DirectFreeKick,
    IndirectFreeKick,
    PenaltyKick,
    CornerKick,
}

impl RestartAward {
    #[inline]
    pub const fn code(self) -> u8 {
        match self {
            Self::DirectFreeKick => 0,
            Self::IndirectFreeKick => 1,
            Self::PenaltyKick => 2,
            Self::CornerKick => 3,
        }
    }

    #[inline]
    pub const fn from_code(c: u8) -> Self {
        match c {
            1 => Self::IndirectFreeKick,
            2 => Self::PenaltyKick,
            3 => Self::CornerKick,
            _ => Self::DirectFreeKick,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::DirectFreeKick => "direct free kick",
            Self::IndirectFreeKick => "indirect free kick",
            Self::PenaltyKick => "penalty kick",
            Self::CornerKick => "corner kick",
        }
    }
}

/// Tactical effect of the offence (Law 12 cautions for SPA, sendings-off for DOGSO).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tactical {
    #[default]
    None,
    /// "interferes with or stops a promising attack".
    StoppedPromisingAttack,
    /// "denying ... an obvious goal-scoring opportunity".
    DeniedGoalScoringOpportunity,
}

/// Card the offence earns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    Yellow,
    /// Rush: one minute in the sin bin.
    Blue,
    Red,
}

/// The referee's call, attached to the `Foul` event (`MatchEvent::call`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefereeCall {
    pub offence: Offence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<FoulGrade>,
    pub restart: RestartAward,
    #[serde(default)]
    pub tactical: Tactical,
    /// Advantage played (the restart is only given if it does not ensue).
    #[serde(default)]
    pub advantage: bool,
    /// Card the offence earns (shown now, or at the next stoppage when advantage is played).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub victim_id: Option<String>,
}

// =====================================================================================
// Persisted referee state
// =====================================================================================

/// One open body-contact (or near-miss) episode between a home player and an away player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactEpisode {
    pub home: u8,
    pub away: u8,
    /// Ticks the episode has lasted.
    pub ticks: u16,
    /// `true` while the bodies are touching, `false` for a near miss being watched.
    pub touching: bool,
    /// Ticks of one-sided pushing by the home / away player (sustained push detector).
    pub push_home: u16,
    pub push_away: u16,
    /// Ticks of an off-ball path block without contact (impeding detector), and by whom
    /// (`1` home obstructs, `2` away obstructs).
    pub block_ticks: u16,
    pub blocker: u8,
    /// Velocities (mm/s) the home and away player brought into the contact: the line each was
    /// running on, against which a push "off his line" is measured.
    #[serde(default)]
    pub v0_home: (i32, i32),
    #[serde(default)]
    pub v0_away: (i32, i32),
}

/// A card held until the ball is next out of play (Law 12: cards for an offence played on as
/// advantage are shown "when the ball is next out of play").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldCard {
    pub side: TeamSide,
    pub idx: u8,
    pub footballer_id: String,
    pub name: String,
    pub card: CardKind,
    /// Held for a DOGSO played as advantage: no card if the advantage ends in a goal (2026/27).
    #[serde(default)]
    pub dogso: bool,
    /// Victim side (for the DOGSO-and-goal waiver).
    pub victim_side: TeamSide,
}

/// Rush sin bin: player slot sidelined and ticks of running clock left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SinBin {
    pub side: TeamSide,
    pub idx: u8,
    pub ticks_left: u16,
    /// Reset the player's yellow count on return (blue card for two yellows).
    #[serde(default)]
    pub reset_yellows: bool,
}

/// Everything the referee remembers between ticks. Serialized with defaults (old snapshots
/// load as "nothing open") and hashed only when non-default, so states and replays without any
/// referee activity hash exactly as before.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefereeState {
    #[serde(default)]
    pub episodes: Vec<ContactEpisode>,
    #[serde(default)]
    pub held_cards: Vec<HeldCard>,
    /// Ticks the keeper of `gk_control_side` has controlled the ball with his hands (8 s rule).
    #[serde(default)]
    pub gk_control_ticks: u16,
    /// Keeper handling-time offences per side (PGMOL: corner, corner + warning, corner + card).
    #[serde(default)]
    pub gk_time_offences: [u8; 2],
    #[serde(default)]
    pub sin_bin: Vec<SinBin>,
    /// Per side, bit `i`: player `i`'s current tackle has been judged (a tackle is judged once).
    #[serde(default)]
    pub tackle_judged: [u16; 2],
    /// Diagnostics for calibration and `psfc-replay`. Never serialized, hashed or compared.
    #[serde(skip)]
    pub diag: RefereeDiag,
}

impl RefereeState {
    pub fn is_default(&self) -> bool {
        self.episodes.is_empty()
            && self.held_cards.is_empty()
            && self.gk_control_ticks == 0
            && self.gk_time_offences == [0, 0]
            && self.sin_bin.is_empty()
            && self.tackle_judged == [0, 0]
    }

    pub(crate) fn hash_into(&self, h: &mut crate::state::CanonicalHasher) {
        h.u32(self.episodes.len() as u32);
        for e in &self.episodes {
            h.u8(e.home);
            h.u8(e.away);
            h.u16(e.ticks);
            h.u8(u8::from(e.touching));
            h.u16(e.push_home);
            h.u16(e.push_away);
            h.u16(e.block_ticks);
            h.u8(e.blocker);
            h.i32(e.v0_home.0);
            h.i32(e.v0_home.1);
            h.i32(e.v0_away.0);
            h.i32(e.v0_away.1);
        }
        h.u32(self.held_cards.len() as u32);
        for c in &self.held_cards {
            h.u8(c.side.index() as u8);
            h.u8(c.idx);
            h.u32(c.footballer_id.len() as u32);
            h.bytes(c.footballer_id.as_bytes());
            h.u8(c.card as u8);
            h.u8(u8::from(c.dogso));
            h.u8(c.victim_side.index() as u8);
        }
        h.u16(self.gk_control_ticks);
        h.u8(self.gk_time_offences[0]);
        h.u8(self.gk_time_offences[1]);
        h.u32(self.sin_bin.len() as u32);
        for s in &self.sin_bin {
            h.u8(s.side.index() as u8);
            h.u8(s.idx);
            h.u16(s.ticks_left);
            h.u8(u8::from(s.reset_yellows));
        }
        h.u16(self.tackle_judged[0]);
        h.u16(self.tackle_judged[1]);
    }
}

/// Calibration counters (transient, see [`RefereeState::diag`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct RefereeDiag {
    /// Contact onsets examined, with the ball within playing distance / away from it.
    pub onsets_on_ball: u32,
    pub onsets_off_ball: u32,
    /// Onsets judged mutual (both moving into each other alike) or with no clear mover.
    pub onsets_mutual: u32,
    /// Histogram of the challenger's impact speed at non-mutual onsets (`<1, 1-2, 2-3, 3-4, 4-5,
    /// 5-6, ..., >=11` m/s) by kind (on the ball with the challenger within playing distance, on the
    /// ball with only the victim within it, off the ball) and bearing (behind, side, front).
    pub onset_hist: [[[u32; 12]; 3]; 3],
    /// Tackle contacts judged: ball first, man first.
    pub tackles_ball_first: u32,
    pub tackles_man_first: u32,
    /// Push-and-pull holds judged.
    pub holds: u32,
    /// Off-ball onsets in which one player cut across the other's running line.
    pub path_cuts: u32,
    /// Calls made, by offence (index = `Offence as usize`).
    pub calls: [u32; 9],
    /// Calls by grade (`0` none / technical, `1` careless, `2` reckless, `3` excessive).
    pub grades: [u32; 4],
}

impl PartialEq for RefereeDiag {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl Eq for RefereeDiag {}

// =====================================================================================
// Pre-tick capture: the approach velocities of this tick's contacts
// =====================================================================================

/// Player positions, velocities and actions at the start of the open-play tick, before anyone
/// moves: the velocities two bodies bring into a contact that starts this tick.
#[derive(Clone, Debug, Default)]
pub struct PreTick {
    pub vel: [Vec<Vec2>; 2],
    pub pos: [Vec<Vec2>; 2],
    pub action: [Vec<PlayerActionState>; 2],
}

impl PreTick {
    pub fn capture(st: &MatchState) -> Self {
        let mut out = Self::default();
        for s in 0..2 {
            out.vel[s] = st.players[s].iter().map(|p| p.vel).collect();
            out.pos[s] = st.players[s].iter().map(|p| p.pos).collect();
            out.action[s] = st.players[s].iter().map(|p| p.action).collect();
        }
        out
    }
}

// =====================================================================================
// Facts and judgement
// =====================================================================================

/// Where the challenger is relative to the victim's facing (Law 12 / IFAB FAQ: from the front,
/// the side or behind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearing {
    Behind,
    Side,
    Front,
}

impl Bearing {
    /// `to_challenger` = unit vector victim -> challenger, `victim_forward` = victim facing.
    pub fn of(to_challenger: Vec2, victim_forward: Vec2) -> Self {
        let c = victim_forward.dot(to_challenger).to_milli();
        if c <= -500 {
            Self::Behind
        } else if c >= 500 {
            Self::Front
        } else {
            Self::Side
        }
    }

    #[inline]
    pub const fn weight_milli(self) -> i64 {
        match self {
            Self::Behind => BEARING_BEHIND_MILLI,
            Self::Side => BEARING_SIDE_MILLI,
            Self::Front => BEARING_FRONT_MILLI,
        }
    }

    #[inline]
    const fn index(self) -> usize {
        match self {
            Self::Behind => 0,
            Self::Side => 1,
            Self::Front => 2,
        }
    }
}

/// Attribute inputs to a judgement: challenger aggression (how hard he commits, FIFA:
/// "the frequency & aggression of jostling, tackling & slide tackling") and tackling (control of
/// the challenge, the "precaution" of Law 12's careless test), victim balance (whether the
/// contact materially impedes him).
#[derive(Clone, Copy, Debug)]
pub struct Attrs {
    pub aggression: u8,
    pub tackling: u8,
    pub victim_balance: u8,
}

impl Attrs {
    /// Force-index scale (permille) from the attributes.
    #[inline]
    pub fn scale_milli(self, with_tackling: bool) -> i64 {
        let aggr = (self.aggression.min(99) as i64 - 50) * 4;
        let tack = if with_tackling { (self.tackling.min(99) as i64 - 50) * 3 } else { 0 };
        let bal = (self.victim_balance.min(99) as i64 - 50) * 2;
        (1_000 + aggr - tack - bal).clamp(750, 1_300)
    }
}

/// Grades `force` against three thresholds scaled by the referee's foul strictness (the
/// careless line) and card strictness (the reckless and excessive lines). Values inside the
/// noise band of a line are settled by one rng roll (the referee's opinion, Law 5); clear cases
/// consume no randomness.
pub fn grade_force(
    force: i64,
    thresholds: (i64, i64, i64),
    referee: &RefereeProfile,
    rng: &mut DeterministicRng,
) -> Option<FoulGrade> {
    let f = referee.foul_strictness.threshold_milli();
    let c = referee.card_strictness.threshold_milli();
    let careless = thresholds.0 * f / 1_000;
    let reckless = thresholds.1 * c / 1_000;
    let excessive = thresholds.2 * c / 1_000;
    let noise = |line: i64| line * JUDGEMENT_NOISE_MILLI as i64 / 1_000;
    let near = |line: i64| (force - line).abs() <= noise(line);
    let adj = if near(careless) || near(reckless) || near(excessive) {
        force * rng.range_i32(-JUDGEMENT_NOISE_MILLI, JUDGEMENT_NOISE_MILLI) as i64 / 1_000
    } else {
        0
    };
    let judged = force + adj;
    if judged >= excessive {
        Some(FoulGrade::ExcessiveForce)
    } else if judged >= reckless {
        Some(FoulGrade::Reckless)
    } else if judged >= careless {
        Some(FoulGrade::Careless)
    } else {
        None
    }
}

/// Facts of a tackle contact from `resolve_tackles`.
#[derive(Clone, Copy, Debug)]
pub struct TackleFacts {
    pub slide: bool,
    /// The tackle reached the man before the ball (or through him).
    pub man_first: bool,
    /// The tackler's body or leg touched the man at all.
    pub clipped_man: bool,
    /// Ball already out of the carrier's playing distance at the challenge (late).
    pub late: bool,
    pub bearing: Bearing,
    /// Closing speed of the tackler on the carrier (mm/s, >= 0).
    pub closing_mm_s: i64,
    pub attrs: Attrs,
}

/// Judges a tackle contact. `None` = fair (play on).
pub fn judge_tackle(
    t: &TackleFacts,
    referee: &RefereeProfile,
    rng: &mut DeterministicRng,
    diag: &mut RefereeDiag,
) -> Option<FoulGrade> {
    let w = t.bearing.weight_milli();
    if !t.man_first {
        diag.tackles_ball_first += 1;
        if !t.clipped_man {
            return None;
        }
        // Ball played first, man clipped on the follow-through: only a hard lunge is an offence.
        let mut f = t.closing_mm_s * w / 1_000;
        if t.slide {
            f = f * 1_150 / 1_000;
        }
        f = f * t.attrs.scale_milli(true) / 1_000;
        return grade_force(f, (FOLLOW_THROUGH_CARELESS, FOLLOW_THROUGH_RECKLESS, 99_000), referee, rng);
    }
    diag.tackles_man_first += 1;
    let (base, share) = if t.slide {
        (TACKLE_BASE_SLIDE, TACKLE_SPEED_SHARE_SLIDE_MILLI)
    } else {
        (TACKLE_BASE_STANDING, TACKLE_SPEED_SHARE_STANDING_MILLI)
    };
    let mut f = (base + t.closing_mm_s * share / 1_000) * w / 1_000;
    if t.late {
        f += TACKLE_LATE_BONUS;
    }
    f = f * t.attrs.scale_milli(true) / 1_000;
    grade_force(f, (TACKLE_CARELESS, TACKLE_RECKLESS, TACKLE_EXCESSIVE), referee, rng)
}

/// A player: side and slot index.
pub type PlayerRef = (TeamSide, usize);

/// Facts of a body-contact onset found by [`scan_contacts`].
#[derive(Clone, Copy, Debug)]
pub struct ContactOnset {
    pub offender: (TeamSide, usize),
    pub victim: (TeamSide, usize),
    pub offence: Offence,
    /// Force index (mm/s) before the attribute scale.
    pub force_mm_s: i64,
    pub bearing: Bearing,
    /// Ball within playing distance of either player (a duel for the ball).
    pub on_ball: bool,
    pub kind: ContactKind,
    pub contact_pos: Vec2,
}

/// What kind of contact an onset is, which sets the force lines it is judged against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactKind {
    /// The challenger is within playing distance of the ball himself: a challenge for the ball
    /// (the IFAB fair-charge case when side to side).
    Contest,
    /// Only the victim is within playing distance: the challenger runs into the man with the ball.
    OnMan,
    /// Neither is within playing distance: a charge into an opponent away from the ball.
    OffBall,
    /// Off the ball, the offender stepped across a running opponent's line.
    PathCut,
    /// Sustained one-sided push off the ball.
    Sustained,
    /// Opponent moving into a keeper who holds the ball.
    Keeper,
    /// Near miss (impeding without contact).
    NearMiss,
}

/// Judges a contact onset (or sustained push). `None` = fair.
pub fn judge_contact(
    c: &ContactOnset,
    attrs: Attrs,
    referee: &RefereeProfile,
    rng: &mut DeterministicRng,
) -> Option<FoulGrade> {
    let f = c.force_mm_s * attrs.scale_milli(false) / 1_000;
    let lines = match c.kind {
        ContactKind::Contest => (CONTEST_CARELESS, CONTEST_RECKLESS, CONTEST_EXCESSIVE),
        ContactKind::OnMan | ContactKind::Keeper => (ONMAN_CARELESS, ONMAN_RECKLESS, ONMAN_EXCESSIVE),
        ContactKind::OffBall | ContactKind::Sustained => (OFFBALL_CARELESS, OFFBALL_RECKLESS, OFFBALL_EXCESSIVE),
        ContactKind::PathCut => (PATH_CUT_CARELESS, OFFBALL_RECKLESS, OFFBALL_EXCESSIVE),
        ContactKind::NearMiss => return None,
    };
    if c.kind == ContactKind::Sustained {
        // A push that drives a player off his line for half a second lacks "consideration" by
        // nature: careless, a direct free kick, no card.
        return Some(FoulGrade::Careless);
    }
    if c.kind == ContactKind::Keeper {
        // Any challenge on a keeper holding the ball is an offence (no careless test); the
        // manner only sets the card.
        return Some(grade_force(f, lines, referee, rng).unwrap_or(FoulGrade::Careless));
    }
    grade_force(f, lines, referee, rng)
}

// =====================================================================================
// Geometry helpers
// =====================================================================================

/// Ball within playing distance of the player (or owned by him).
pub fn in_playing_distance(st: &MatchState, side: TeamSide, idx: usize) -> bool {
    if st.ball.owner == Some((side, idx)) {
        return true;
    }
    let p = &st.players[side.index()][idx];
    let d = p.pos.dist(st.ball.pos.xy()).to_milli();
    d <= PLAYING_DISTANCE_MM && st.ball.pos.z.to_milli() <= PLAYING_HEIGHT_MM
}

#[inline]
fn hist_bucket(mm_s: i64) -> usize {
    (mm_s.max(0) / 1_000).min(11) as usize
}

/// Keeper of `side` holds the ball in his hands (cannot be challenged, the 8 s count runs).
#[inline]
pub fn keeper_holds(st: &MatchState, side: TeamSide) -> bool {
    st.ball.owner == Some((side, 0)) && st.ball.gk_hold_ticks > 0
}

/// A player out of the contact judgement this tick: sent off, a keeper diving or lying after a
/// dive (he is playing the ball, or on the turf), or a player whose tackle is judged by the
/// tackle resolver.
fn excluded(st: &MatchState, pre: &PreTick, s: usize, i: usize) -> bool {
    let p = &st.players[s][i];
    if p.sent_off || p.action.is_dive_lifecycle() {
        return true;
    }
    let tackling = |a: &PlayerActionState| {
        matches!(a, PlayerActionState::Tackling { .. } | PlayerActionState::Sliding { .. })
    };
    tackling(&p.action) || pre.action[s].get(i).is_some_and(tackling)
}

/// The challenger is not making a deliberate move (just dispossessed, knocked over, recovering
/// from a kick): his contact is incidental.
fn incidental_mover(a: &PlayerActionState) -> bool {
    matches!(
        a,
        PlayerActionState::Cooldown { .. } | PlayerActionState::Stumbled { .. } | PlayerActionState::GettingUp { .. }
    )
}

/// Result of one [`scan_contacts`] pass.
#[derive(Clone, Debug, Default)]
pub struct ScanResult {
    pub episodes: Vec<ContactEpisode>,
    /// Calls to judge, in deterministic pair order (home index, then away index).
    pub candidates: Vec<ContactOnset>,
}

/// Velocity component (mm/s) of `v` toward `dir` (unit).
#[inline]
fn toward(v: Vec2, dir: Vec2) -> i64 {
    v.dot(dir).to_milli()
}

/// Scans every home-away pair once per open-play tick: opens, continues and closes contact and
/// near-miss episodes and returns the candidate offences for the referee to judge.
///
/// * Onset with the ball within playing distance of either player: a challenge for the ball,
///   judged as a charge by its closing speed and bearing (fair shoulder duels and shielding
///   play on; a hard charge into the back is an offence).
/// * Onset with the ball out of playing distance of both: impeding with contact by whoever moved
///   into the other's path or ran into him; mutual contact plays on.
/// * Any opponent moving into a keeper who holds the ball: challenge on the keeper.
/// * Sustained one-sided pushing off the ball that drives the victim off his line: push.
/// * A near miss in which one player steps across a running opponent's path off the ball and
///   makes him brake or swerve for six ticks: impeding without contact.
pub fn scan_contacts(st: &MatchState, pre: &PreTick, prev: &[ContactEpisode], diag: &mut RefereeDiag) -> ScanResult {
    let mut out = ScanResult::default();
    let n_home = st.players[0].len();
    let n_away = st.players[1].len();
    let ball_xy = st.ball.pos.xy();
    for hi in 0..n_home {
        for ai in 0..n_away {
            let ph = &st.players[0][hi];
            let pa = &st.players[1][ai];
            if ph.sent_off || pa.sent_off {
                continue;
            }
            let delta = pa.pos - ph.pos;
            let dist = delta.len().to_milli();
            let prev_ep = prev.iter().find(|e| e.home as usize == hi && e.away as usize == ai).copied();
            let was_touching = prev_ep.is_some_and(|e| e.touching);
            let touching = dist <= if was_touching { CONTACT_RELEASE_MM } else { CONTACT_MM };
            let near = !touching && dist <= NEAR_MISS_MM;
            if !touching && !near {
                continue;
            }
            let mut ep = prev_ep.unwrap_or(ContactEpisode {
                home: hi as u8,
                away: ai as u8,
                ..ContactEpisode::default()
            });
            if ep.touching != touching {
                // Contact <-> near-miss transition: a new episode of the other kind.
                ep = ContactEpisode { home: hi as u8, away: ai as u8, ..ContactEpisode::default() };
            }
            ep.touching = touching;
            ep.ticks = ep.ticks.saturating_add(1);
            let onset = touching && ep.ticks == 1;
            if onset {
                let v = |s: usize, i: usize| {
                    let v = pre.vel[s].get(i).copied().unwrap_or(Vec2::ZERO);
                    (v.x.to_milli().clamp(-20_000, 20_000) as i32, v.y.to_milli().clamp(-20_000, 20_000) as i32)
                };
                ep.v0_home = v(0, hi);
                ep.v0_away = v(1, ai);
            }

            let excl = excluded(st, pre, 0, hi) || excluded(st, pre, 1, ai);
            let n_ha = if dist > 10 { delta.normalize_or_zero() } else { Vec2::new(Fp::ONE, Fp::ZERO) };
            let n_ah = Vec2::ZERO - n_ha;
            let vh = pre.vel[0].get(hi).copied().unwrap_or(ph.vel);
            let va = pre.vel[1].get(ai).copied().unwrap_or(pa.vel);
            let into_h = toward(vh, n_ha);
            let into_a = toward(va, n_ah);
            let pd_h = in_playing_distance(st, TeamSide::Home, hi);
            let pd_a = in_playing_distance(st, TeamSide::Away, ai);
            let on_ball = pd_h || pd_a;
            let contact_pos = ph.pos + delta.scale(Fp::from_milli(500));

            if !excl && touching {
                // Keeper holding the ball: any opponent moving into him.
                for (k_side, k_idx, o_side, o_idx, o_into, k_into) in [
                    (TeamSide::Home, hi, TeamSide::Away, ai, into_a, into_h),
                    (TeamSide::Away, ai, TeamSide::Home, hi, into_h, into_a),
                ] {
                    if onset
                        && k_idx == 0
                        && keeper_holds(st, k_side)
                        && st.referee.gk_control_ticks >= KEEPER_SETTLED_TICKS
                        && o_into >= KEEPER_CHALLENGE_MM_S
                        && o_into > k_into
                        && !incidental_mover(&st.players[o_side.index()][o_idx].action)
                    {
                        let kp = &st.players[k_side.index()][0];
                        let to_c = (st.players[o_side.index()][o_idx].pos - kp.pos).normalize_or_zero();
                        let bearing = Bearing::of(to_c, Vec2::from_bam(kp.facing_bam, Fp::ONE));
                        out.candidates.push(ContactOnset {
                            offender: (o_side, o_idx),
                            victim: (k_side, 0),
                            offence: Offence::ChallengeOnKeeper,
                            force_mm_s: o_into * bearing.weight_milli() / 1_000,
                            bearing,
                            on_ball: true,
                            kind: ContactKind::Keeper,
                            contact_pos,
                        });
                    }
                }
            }

            if !excl && onset && !keeper_holds(st, TeamSide::Home) && !keeper_holds(st, TeamSide::Away) {
                // Who moved into whom (Law 12: "moving into the way" vs "being in the way").
                let (aggr, victim, aggr_into, vic_into) = if into_h >= into_a {
                    ((TeamSide::Home, hi), (TeamSide::Away, ai), into_h, into_a)
                } else {
                    ((TeamSide::Away, ai), (TeamSide::Home, hi), into_a, into_h)
                };
                let vp = &st.players[victim.0.index()][victim.1];
                let ap = &st.players[aggr.0.index()][aggr.1];
                let to_aggr = (ap.pos - vp.pos).normalize_or_zero();
                let bearing = Bearing::of(to_aggr, Vec2::from_bam(vp.facing_bam, Fp::ONE));

                if on_ball {
                    diag.onsets_on_ball += 1;
                } else {
                    diag.onsets_off_ball += 1;
                }
                let mutual = aggr_into < 1_200 || aggr_into - vic_into.max(0) < 900;
                // The challenger's own impact: his speed into the victim, less whatever the victim
                // was running away at (a chase from behind is judged by the relative speed, a
                // head-on meeting by the challenger's own speed, never by the sum).
                let impact = (aggr_into + vic_into.min(0)).max(0);
                if !mutual {
                    let aggr_pd = if aggr.0 == TeamSide::Home { pd_h } else { pd_a };
                    let cat = if !on_ball { 2 } else if aggr_pd { 0 } else { 1 };
                    diag.onset_hist[cat][bearing.index()][hist_bucket(impact)] += 1;
                }
                // Off the ball: a player cutting across a runner's path is the impeder even when
                // the runner's velocity makes the contact.
                let cut = if on_ball {
                    None
                } else {
                    path_cut(st, pre, (TeamSide::Home, hi), (TeamSide::Away, ai))
                        .filter(|&(_, run, _)| {
                            victim_involved(st, run) && (near_ball(st, run, PATH_CUT_BALL_MM) || is_receiver(st, run))
                        })
                };
                if let Some((imp, run, run_speed)) = cut {
                    diag.path_cuts += 1;
                    let ip = &st.players[imp.0.index()][imp.1];
                    let rp = &st.players[run.0.index()][run.1];
                    let bearing = Bearing::of((ip.pos - rp.pos).normalize_or_zero(), Vec2::from_bam(rp.facing_bam, Fp::ONE));
                    out.candidates.push(ContactOnset {
                        offender: imp,
                        victim: run,
                        offence: Offence::ImpedingWithContact,
                        force_mm_s: run_speed,
                        bearing,
                        on_ball: false,
                        kind: ContactKind::PathCut,
                        contact_pos,
                    });
                } else if mutual || incidental_mover(&ap.action) {
                    diag.onsets_mutual += 1;
                } else if !on_ball
                    && (bearing != Bearing::Behind
                        || !from_behind_running(vp.vel, to_aggr)
                        || !victim_involved(st, victim))
                {
                    // Off the ball, only a charge into the back of a player involved in play is
                    // judged; side by side or head-on it is a contest for position ("all players
                    // have a right to their position"), and contact far from play is incidental.
                    diag.onsets_mutual += 1;
                } else {
                    let aggr_pd = if aggr.0 == TeamSide::Home { pd_h } else { pd_a };
                    out.candidates.push(ContactOnset {
                        offender: aggr,
                        victim,
                        offence: if on_ball { Offence::Charge } else { Offence::ImpedingWithContact },
                        force_mm_s: impact * bearing.weight_milli() / 1_000,
                        bearing,
                        on_ball,
                        kind: if !on_ball {
                            ContactKind::OffBall
                        } else if aggr_pd {
                            ContactKind::Contest
                        } else {
                            ContactKind::OnMan
                        },
                        contact_pos,
                    });
                }
            }

            if !excl && touching && !onset && !on_ball {
                // Sustained one-sided push off the ball that drives the victim off the line he was
                // running on (Law 12 "pushes"; a mutual jostle plays on).
                let off_line = |v0: (i32, i32), v: Vec2, away_from: Vec2| {
                    let v0 = Vec2::from_milli(i64::from(v0.0), i64::from(v0.1));
                    let s0 = v0.len().to_milli();
                    if s0 < PUSH_MIN_RUN_MM_S {
                        return false;
                    }
                    // Deflection away from the pusher relative to his own line, or a hard brake.
                    let lateral = toward(v, away_from) - toward(v0, away_from);
                    lateral >= PUSH_DRIVE_MM_S || v.len().to_milli() * 1_000 < s0 * 550
                };
                let push_h = into_h >= PUSH_INTO_MM_S && into_a <= 0 && off_line(ep.v0_away, pa.vel, n_ha);
                let push_a = into_a >= PUSH_INTO_MM_S && into_h <= 0 && off_line(ep.v0_home, ph.vel, n_ah);
                ep.push_home = if push_h { ep.push_home + 1 } else { ep.push_home.saturating_sub(2) };
                ep.push_away = if push_a { ep.push_away + 1 } else { ep.push_away.saturating_sub(2) };
                for (pushing, count, off, vic, bearing_pos) in [
                    (push_h, ep.push_home, (TeamSide::Home, hi), (TeamSide::Away, ai), ph.pos),
                    (push_a, ep.push_away, (TeamSide::Away, ai), (TeamSide::Home, hi), pa.pos),
                ] {
                    if pushing
                        && count == PUSH_SUSTAIN_TICKS
                        && !incidental_mover(&st.players[off.0.index()][off.1].action)
                        && victim_involved(st, vic)
                    {
                        let vp = &st.players[vic.0.index()][vic.1];
                        let bearing = Bearing::of((bearing_pos - vp.pos).normalize_or_zero(), Vec2::from_bam(vp.facing_bam, Fp::ONE));
                        out.candidates.push(ContactOnset {
                            offender: off,
                            victim: vic,
                            offence: Offence::Push,
                            force_mm_s: 0,
                            bearing,
                            on_ball: false,
                            kind: ContactKind::Sustained,
                            contact_pos,
                        });
                    }
                }
            }

            if !excl && near && !on_ball {
                // Impeding without contact: a path block that keeps the runner braking/swerving.
                match path_cut(st, pre, (TeamSide::Home, hi), (TeamSide::Away, ai)) {
                    Some((imp, run, _)) if braked(st, pre, run) => {
                        let code = if imp.0 == TeamSide::Home { 1 } else { 2 };
                        if ep.blocker == code {
                            ep.block_ticks += 1;
                        } else {
                            ep.blocker = code;
                            ep.block_ticks = 1;
                        }
                        if ep.block_ticks == 6 && victim_involved(st, run) {
                            out.candidates.push(ContactOnset {
                                offender: imp,
                                victim: run,
                                offence: Offence::Impeding,
                                force_mm_s: 0,
                                bearing: Bearing::Front,
                                on_ball: false,
                                kind: ContactKind::NearMiss,
                                contact_pos: st.players[imp.0.index()][imp.1].pos,
                            });
                        }
                    }
                    _ => {
                        ep.block_ticks = 0;
                        ep.blocker = 0;
                    }
                }
            }
            let _ = ball_xy;
            out.episodes.push(ep);
        }
    }
    out
}

/// Off the ball, did one of the pair step across the other's running line? Returns
/// `(impeder, runner, runner_speed_mm_s)`. The runner must be running (>= 3 m/s), the impeder
/// ahead of him in a 50-degree cone, moving across his line toward it (>= 1.5 m/s lateral) and
/// not running the same way, and not moving toward the ball (not playing it).
fn path_cut(st: &MatchState, pre: &PreTick, a: PlayerRef, b: PlayerRef) -> Option<(PlayerRef, PlayerRef, i64)> {
    let ball_xy = st.ball.pos.xy();
    for (run, imp) in [(a, b), (b, a)] {
        let rv = pre.vel[run.0.index()].get(run.1).copied().unwrap_or(Vec2::ZERO);
        let iv = pre.vel[imp.0.index()].get(imp.1).copied().unwrap_or(Vec2::ZERO);
        let rp = st.players[run.0.index()][run.1].pos;
        let ip = st.players[imp.0.index()][imp.1].pos;
        let r_speed = rv.len().to_milli();
        if r_speed < 3_000 {
            continue;
        }
        let r_dir = rv.normalize_or_zero();
        let to_imp = (ip - rp).normalize_or_zero();
        if r_dir.dot(to_imp).to_milli() < 640 {
            continue;
        }
        // Lateral offset of the impeder from the runner's line and his lateral velocity.
        let perp = Vec2::new(Fp::ZERO - r_dir.y, r_dir.x);
        let off = (ip - rp).dot(perp).to_milli();
        let lat_v = iv.dot(perp).to_milli();
        let along_v = iv.dot(r_dir).to_milli();
        let closing_line = if off >= 0 { -lat_v } else { lat_v };
        // A block, not a crossing sprint: the impeder steps across (lateral speed dominant, his
        // own speed at most PATH_CUT_MAX_IMPEDER_MM_S); two players sprinting across each other
        // collide incidentally.
        if closing_line < 1_500
            || along_v * 2 > r_speed
            || iv.len().to_milli() > PATH_CUT_MAX_IMPEDER_MM_S
        {
            continue;
        }
        // Going for the ball (or where it is heading) is challenging for it, not obstructing:
        // moving generally toward it, or already within 2.5 m of it.
        let to_ball = (ball_xy - ip).normalize_or_zero();
        if ip.dist(ball_xy).to_milli() <= 2_500
            || (iv.len().to_milli() > 500 && iv.normalize_or_zero().dot(to_ball).to_milli() > 300)
        {
            continue;
        }
        return Some((imp, run, r_speed));
    }
    None
}

/// The runner is braking or swerving this tick (speed down >= 0.12 m/s, ~7 m/s2, or heading
/// turned more than ~10 degrees).
fn braked(st: &MatchState, pre: &PreTick, run: (TeamSide, usize)) -> bool {
    let v0 = pre.vel[run.0.index()].get(run.1).copied().unwrap_or(Vec2::ZERO);
    let v1 = st.players[run.0.index()][run.1].vel;
    let s0 = v0.len().to_milli();
    let s1 = v1.len().to_milli();
    if s0 - s1 >= 120 {
        return true;
    }
    s1 > 500 && v0.normalize_or_zero().dot(v1.normalize_or_zero()).to_milli() < 985
}

/// The runner is involved in play: heading for the ball (or the receiver of a pass in flight).
fn victim_involved(st: &MatchState, run: (TeamSide, usize)) -> bool {
    if let Some(pf) = &st.ball.pass_in_flight {
        if pf.team == run.0 && pf.intended_receiver_idx == run.1 {
            return true;
        }
    }
    let p = &st.players[run.0.index()][run.1];
    if !near_ball(st, run, INVOLVED_BALL_MM) {
        return false;
    }
    if st.ball.owner.is_some_and(|(s, _)| s == run.0) {
        // His team has the ball: he is supporting or running in behind.
        return true;
    }
    let to_ball = (st.ball.pos.xy() - p.pos).normalize_or_zero();
    p.vel.len().to_milli() > 2_500 && p.vel.normalize_or_zero().dot(to_ball).to_milli() > 700
}

#[inline]
fn is_receiver(st: &MatchState, who: (TeamSide, usize)) -> bool {
    st.ball.pass_in_flight.as_ref().is_some_and(|pf| pf.team == who.0 && pf.intended_receiver_idx == who.1)
}

#[inline]
fn near_ball(st: &MatchState, who: (TeamSide, usize), mm: i64) -> bool {
    st.players[who.0.index()][who.1].pos.dist(st.ball.pos.xy()).to_milli() <= mm
}

/// The challenger comes from behind along the victim's running line (not just behind his
/// facing): `to_aggr` = unit victim -> challenger.
fn from_behind_running(victim_vel: Vec2, to_aggr: Vec2) -> bool {
    if victim_vel.len().to_milli() < 1_500 {
        return true;
    }
    victim_vel.normalize_or_zero().dot(to_aggr).to_milli() <= -700
}

/// Counts a call in the diagnostics.
pub fn note_call(diag: &mut RefereeDiag, offence: Offence, grade: Option<FoulGrade>) {
    let k = offence as usize;
    if k < diag.calls.len() {
        diag.calls[k] += 1;
    }
    let g = match grade {
        None => 0,
        Some(FoulGrade::Careless) => 1,
        Some(FoulGrade::Reckless) => 2,
        Some(FoulGrade::ExcessiveForce) => 3,
    };
    diag.grades[g] += 1;
}
