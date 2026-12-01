//! Predictive local avoidance, motion limits and position-only push-out.
//!
//! Pipeline per tick (see `docs/avoidance-and-contact.md`):
//!
//! 1. [`build_frame`] snapshots every player (position, velocity, priority class) once at the start
//!    of `step_all_players`, so the result never depends on the order players are stepped in.
//! 2. [`select_velocity`] (AI) / [`human_adjust`] (human) adjust the *desired* velocity with a
//!    DetourCrowd-style sampled reciprocal velocity selection, before any motion limiter runs.
//! 3. [`locomotion_step`] (one locomotion model for every outfield body, whoever controls it)
//!    applies the acceleration, braking and speed-gain caps and `ai::limit_turn_rate` the turn
//!    limit; [`contact_constrain`] then removes only the velocity component that would drive into
//!    a body already in contact, and [`contact_project`] keeps the body's own heading.
//! 4. [`resolve_contacts`] removes residual body overlap with a two-radius body model: the soft
//!    shell (0.81 m personal space; slop, relaxation, fixed iterations, 3 cm per-tick cap,
//!    yield/mass weights, lateral nudge for stuck pairs) and the hard core (0.50 m torso; 0.7 x 4
//!    Jacobi projection, 5 m/s depenetration cap, Strength-weighted shares with the carrier
//!    included). It moves positions only and returns the core velocity response, the core-contact flags
//!    and the renderer contacts for the caller to apply (`docs/body-contact-and-jostling.md`).
//!
//! Everything is Q32.32 fixed point; loops run in ascending player id with fixed iteration counts.

use crate::config::TeamSide;
use crate::math::{Fp, Vec2};
use crate::snapshot::PlayerAttributes;
use crate::state::{MatchPhase, MatchState, PlayerActionState, SteerMemory};

// ---------------------------------------------------------------------------------------------
// Parameters (units in the names; evidence labels in docs/avoidance-and-contact.md)
// ---------------------------------------------------------------------------------------------

/// Body radius used by the push-out (centre distance `2 * 0.405 = 0.81 m`). Overlap deeper than the
/// 1 cm slop is resolved toward the full 0.81 m, so a resolved pair sits at `>= 0.80 m`.
pub const BODY_RADIUS_MM: i64 = 405;
/// Comfort radius per player, velocity stage only (pair comfort distance `1.0 m`).
pub const COMFORT_RADIUS_MM: i64 = 500;
/// Velocity-stage pair distance between opponents (just outside body contact, so markers and
/// challengers reach tackling range without driving into the other body).
pub const OPPONENT_CONTACT_MM: i64 = 850;
/// Time-to-collision horizon of the velocity stage.
pub const HORIZON_MS: i64 = 1_000;
/// Responsibility share between equal priority classes (RVO uses 0.5; each agent here assumes it
/// must realise 70% of the correction, a 1.4x over-avoid that covers the motion-limiter lag).
pub const SHARE_EQUAL_MILLI: i64 = 700;
/// Desired-velocity weight multiplier while giving way to a higher priority class.
pub const YIELD_WDES_MILLI: i64 = 400;
/// Time-to-impact weight multiplier while giving way to a higher priority class.
pub const YIELD_WTOI_MILLI: i64 = 2_000;
/// Comfort margin per unit closing speed, in ticks of motion-limiter lag.
pub const LAG_TICKS: i64 = 2;
/// Neighbours considered per agent, sorted by `(distance squared, id)`.
pub const MAX_NEIGHBOURS: usize = 8;
/// Frame-offset prediction instances (EA US 12,268,964 uses 4 and 8 frames as its examples).
pub const PREDICT_FRAMES: [i64; 3] = [4, 8, 12];
/// Sampling depth of the adaptive pattern (`17` samples per level).
pub const SAMPLE_DEPTH: usize = 3;
/// DetourCrowd sampler weights. Detour ships `velBias 0.4` (0.5 in the demo presets) and
/// `weightCurVel 0.75` [code]; WA1 raises both (`0.6`, `1.25`) so a single tick cannot jump between
/// mirror-image samples as easily [estimate]. `weightDesVel 2.0`, `weightSide 0.75` and
/// `weightToi 2.5` stay at the Detour defaults [code].
pub const VEL_BIAS_MILLI: i64 = 600;
pub const W_DES_MILLI: i64 = 2_000;
pub const W_CUR_MILLI: i64 = 1_250;
pub const W_SIDE_MILLI: i64 = 750;
pub const W_TOI_MILLI: i64 = 2_500;
/// WA1 lateral-sign flip penalty: a candidate whose lateral component (versus the heading) has the
/// opposite sign to the previous tick's selection costs `weightFlip` (Detour scale: equal to
/// `weightSide`, below `weightDesVel` and `weightToi`, so safety still wins) [estimate on the Detour
/// scale, code]. Lateral components within `FLIP_EPS` count as no side [estimate].
pub const W_FLIP_MILLI: i64 = 750;
pub const FLIP_EPS_MM_S: i64 = 50;
/// WA1 per-pair passing side (HRVO `det(p_j - p_i, v_pref_i - v_pref_j)` at first contact [code]):
/// candidates passing the remembered neighbour on the other side cost `weightSideMem` [estimate].
/// The memory clears when the pair separates (nearest-approach time < 0, OpenSteer [code]) or after
/// `SIDE_MEM_IDLE_TICKS` ticks without interaction [estimate].
pub const W_SIDE_MEM_MILLI: i64 = 0;
pub const SIDE_MEM_IDLE_TICKS: u8 = 60;
/// WA1 committed lateral sign: once the sampler steers to one side it holds that side for
/// `DWELL_TICKS` (half a stride at 3-9 m/s) unless the time to collision on the current velocity
/// falls below `DWELL_OVERRIDE_TTC_MS` or the bodies already touch (Hespanha's dwell caveat
/// [peer-reviewed]; values [estimate]). Holding = an opposite-side candidate costs `W_DWELL`.
pub const DWELL_TICKS: u8 = 10;
pub const W_DWELL_MILLI: i64 = 3_000;
pub const DWELL_OVERRIDE_TTC_MS: i64 = 300;
/// Push-out (soft shell): slop, relaxation, iterations, per-tick cap. Round 5 (report "FIFA PES
/// keeper dives and contact"): relaxation 0.6 -> 0.7 and 3 -> 4 iterations (DetourCrowd 0.7 x 4
/// [code]); cap 3 -> 8 cm per tick (4.8 m/s, PhysX sample 5 m/s [code]).
pub const PUSH_SLOP_MM: i64 = 10;
pub const PUSH_RELAX_MILLI: i64 = 700;
pub const PUSH_ITERS: usize = 4;
pub const PUSH_CAP_MM: i64 = 80;
/// Overlap depth above which the per-tick cap grows (by the extra depth) up to 15 cm per tick
/// (9 m/s; Unity default depenetration 10 m/s [code]), so deep overlaps clear in <= 2 ticks.
pub const PUSH_DEEP_MM: i64 = 100;
pub const PUSH_CAP_DEEP_MM: i64 = 150;
/// Ticks a player may stay overlapped before the lateral "move to the side" nudge (FC 26).
pub const STUCK_TICKS: u8 = 10;
/// Lateral nudge per tick for a stuck pair (inside the per-tick cap).
pub const STUCK_NUDGE_MM: i64 = 15;
/// High-speed regime base of `a(v)` (mm/s^2, plus `20 * acceleration`).
pub const ACCEL_HI_BASE_MM_S2: i64 = 4_000;
/// Share of speed a blocked runner keeps as tangential slide along the body it touches.
pub const SLIDE_KEEP_MILLI: i64 = 600;
/// Human players: adjustment only above this speed (the first tick from rest is never touched).
pub const HUMAN_MIN_SPEED_MM_S: i64 = 1_500;
/// Human players: forward speed is kept at >= 90% of the command, lateral <= 30% of it.
pub const HUMAN_MIN_FORWARD_MILLI: i64 = 900;
pub const HUMAN_MAX_LATERAL_MILLI: i64 = 300;

/// Priority classes (lower = higher priority).
pub const CLASS_LOCKED: u8 = 0;
pub const CLASS_ENGAGER: u8 = 1;
pub const CLASS_TACTICAL: u8 = 2;
pub const CLASS_IDLE: u8 = 3;

// ---------------------------------------------------------------------------------------------
// Frame snapshot
// ---------------------------------------------------------------------------------------------

/// One player as seen by the avoidance stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub pos: Vec2,
    pub vel: Vec2,
    pub class: u8,
    /// `0` home, `1` away.
    pub team: u8,
    /// `true` when the agent carries the ball.
    pub carrier: bool,
    pub active: bool,
}

/// All players at the start of the tick, flattened as `id = team * stride + idx`.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub agents: Vec<Agent>,
    pub stride: usize,
}

impl Frame {
    /// Build a frame from an explicit agent list (tests and tools); `stride` = agents per team.
    pub fn from_agents(agents: Vec<Agent>, stride: usize) -> Self {
        Self {
            agents,
            stride: stride.max(1),
        }
    }

    #[inline]
    pub fn id(&self, side_idx: usize, idx: usize) -> usize {
        side_idx * self.stride + idx
    }
}

/// THE single priority call site. Area I's team plan decides the class through
/// [`crate::ai::move_priority`] (0 carrier / elected chaser / committed keeper, 1 engager or the
/// human-controlled player, 2 tactical mover, 3 idle or yielding). Three avoidance-domain rules sit
/// on top of it:
///
/// - a player in a scripted action (tackle, kick, dive, stumble) is never steered or displaced;
/// - the intended receiver of a pass in flight is never steered off the ball's line;
/// - the keeper is never steered by avoidance, so outfielders always give way to him (class `<= 1`
///   even while he is not committed to a loose ball).
#[inline]
fn priority_class(state: &MatchState, side: TeamSide, idx: usize) -> u8 {
    let s = side.index();
    let Some(p) = state.players[s].get(idx) else {
        return CLASS_IDLE;
    };
    if p.sent_off {
        return CLASS_IDLE;
    }
    if !matches!(
        p.action,
        PlayerActionState::Normal | PlayerActionState::Cooldown { .. }
    ) {
        return CLASS_LOCKED;
    }
    if state.ball.owner.is_none()
        && matches!(state.phase, MatchPhase::OpenPlay)
        && state
            .ball
            .pass_in_flight
            .as_ref()
            .is_some_and(|pf| pf.team == side && pf.intended_receiver_idx == idx)
    {
        return CLASS_LOCKED;
    }
    let class = crate::ai::move_priority(state, side, idx);
    if idx == 0 {
        class.min(CLASS_ENGAGER)
    } else {
        class
    }
}

/// Snapshot all players and their priority classes (call once per tick, before any player moves).
pub fn build_frame(state: &MatchState) -> Frame {
    let stride = state.players[0].len().max(state.players[1].len()).max(1);
    let mut agents = vec![
        Agent {
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            class: CLASS_LOCKED,
            team: 0,
            carrier: false,
            active: false,
        };
        stride * 2
    ];
    for side in [TeamSide::Home, TeamSide::Away] {
        let s = side.index();
        for (i, p) in state.players[s].iter().enumerate() {
            agents[s * stride + i] = Agent {
                pos: p.pos,
                vel: p.vel,
                class: priority_class(state, side, i),
                team: s as u8,
                carrier: state.ball.owner == Some((side, i)),
                active: !p.sent_off,
            };
        }
    }
    Frame { agents, stride }
}

/// Distance from agent `id` to the nearest active opponent in `frame` (a very large value if none).
pub fn nearest_opponent_dist(frame: &Frame, id: usize) -> Fp {
    let me = frame.agents[id];
    frame
        .agents
        .iter()
        .filter(|o| o.active && o.team != me.team)
        .map(|o| o.pos.dist(me.pos))
        .fold(Fp::from_int(999), |a, b| a.min(b))
}

/// Priority class of every player this tick (`[home, away]`), for tests and tools.
pub fn priority_classes(state: &MatchState) -> [Vec<u8>; 2] {
    let f = build_frame(state);
    let mut out = [Vec::new(), Vec::new()];
    for (s, team) in state.players.iter().enumerate() {
        out[s] = (0..team.len())
            .map(|i| f.agents[f.id(s, i)].class)
            .collect();
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Velocity stage
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Circle {
    /// Frame id of the neighbour (per-pair side memory index).
    id: usize,
    pos: Vec2,
    vel: Vec2,
    r: Fp,
    dp: Vec2,
    np: Vec2,
    /// `true`: the neighbour outranks us, we take all the responsibility.
    full: bool,
}

#[inline]
fn cross(a: Vec2, b: Vec2) -> Fp {
    a.x.mul(b.y) - a.y.mul(b.x)
}

/// Swept circle vs circle along relative velocity `v`: entry / exit times, `None` if no hit.
fn sweep(rel_pos: Vec2, r: Fp, v: Vec2) -> Option<(Fp, Fp)> {
    let a = v.len_sq();
    if a.raw() < Fp::from_milli(1).raw() {
        return None;
    }
    let c = rel_pos.len_sq() - r.mul(r);
    let b = v.dot(rel_pos);
    let d = b.mul(b) - a.mul(c);
    if d < Fp::ZERO {
        return None;
    }
    let rd = d.sqrt();
    Some(((b - rd).div(a), (b + rd).div(a)))
}

/// Pair comfort distance used only by the velocity stage. Opponents (markers, challengers on the
/// carrier) may close to just outside body contact; teammates keep the full comfort distance.
fn pair_radius(me: &Agent, other: &Agent) -> Fp {
    if other.team != me.team {
        Fp::from_milli(OPPONENT_CONTACT_MM)
    } else {
        Fp::from_milli(2 * COMFORT_RADIUS_MM)
    }
}

/// Neighbours relevant to `id` (farfield broadphase), sorted by `(dist^2, id)`, max 8.
fn gather(frame: &Frame, id: usize, v_des: Vec2) -> (Vec<Circle>, bool) {
    let me = frame.agents[id];
    let horizon = Fp::from_milli(HORIZON_MS);
    let my_reach = v_des.len().max(me.vel.len()).mul(horizon);
    let mut cand: Vec<(Fp, usize)> = Vec::with_capacity(MAX_NEIGHBOURS + 1);
    for (j, o) in frame.agents.iter().enumerate() {
        if j == id || !o.active {
            continue;
        }
        // Priority: a lower-priority neighbour yields to us entirely (we ignore it).
        if o.class > me.class {
            continue;
        }
        // Engagers (presser, second presser, cover, chaser, the human-controlled player: class <= 1)
        // do not avoid the opposing ball carrier: closing him down is their job, and his body is
        // handled by the contact rules (non-penetration slide, shoulder challenge, tackle). Without
        // this the 1 s constant-velocity sweep sees a presser's run as a collision and throttles him
        // to a crawl 4 m out, because the sweep does not know he will stop at his contain point.
        if o.carrier && o.team != me.team && me.class <= CLASS_ENGAGER {
            continue;
        }
        let rel = o.pos - me.pos;
        let r = pair_radius(&me, o);
        // Farfield: the two swept discs over the horizon cannot meet.
        let reach = my_reach + o.vel.len().mul(horizon) + r;
        if rel.x.abs() > reach || rel.y.abs() > reach {
            continue;
        }
        let d2 = rel.len_sq();
        if d2 > reach.mul(reach) {
            continue;
        }
        let pos = cand
            .iter()
            .position(|&(cd, cj)| d2 < cd || (d2 == cd && j < cj))
            .unwrap_or(cand.len());
        if pos < MAX_NEIGHBOURS {
            cand.insert(pos, (d2, j));
            cand.truncate(MAX_NEIGHBOURS);
        }
    }
    let mut out = Vec::with_capacity(cand.len());
    let mut imminent = false;
    for &(_, j) in &cand {
        let o = frame.agents[j];
        let rel = o.pos - me.pos;
        let dp = rel.normalize_or_zero();
        // Pass side: keep the neighbour on the side it already lies on relative to the approach
        // velocity (stable as the pair diverges); an exact tie keeps it on the left, which is the
        // complementary choice for both agents (Detour `np`, made order- and flip-free).
        let mut w = me.vel - o.vel;
        if w.len() < Fp::from_milli(200) {
            w = v_des - o.vel;
        }
        let np = if cross(w, rel) < Fp::from_milli(-10) {
            Vec2::new(dp.y, -dp.x)
        } else {
            Vec2::new(-dp.y, dp.x)
        };
        // EA frame-offset instances: predicted separation 4 / 8 / 12 frames ahead.
        let body = Fp::from_milli(2 * BODY_RADIUS_MM);
        for &k in &PREDICT_FRAMES {
            let t = Fp::from_ratio(k, 60);
            let d = (rel + (o.vel - v_des).scale(t)).len();
            if d < body {
                imminent = true;
            }
        }
        // Limiter-lag margin: the motion limits realise a new velocity over a few ticks, so the
        // comfort distance grows with the closing speed (`+ 2 ticks x |v_rel|`, at most 0.3 m).
        let margin = (me.vel - o.vel)
            .len()
            .mul(Fp::from_ratio(LAG_TICKS, 60))
            .min(Fp::from_milli(300));
        out.push(Circle {
            id: j,
            pos: o.pos,
            vel: o.vel,
            r: pair_radius(&me, &o) + margin,
            dp,
            np,
            full: o.class < me.class,
        });
    }
    (out, imminent)
}

/// Relative velocity for candidate `vc` under the responsibility split: all of it against a
/// higher-priority neighbour (`vc - v_o`), otherwise share `s`: `(vc - v_me) / s + v_me - v_o`
/// (`s = 0.5` is Detour/RVO's reciprocal `2 vc - v_me - v_o`).
#[inline]
fn rel_vel(me: &Agent, c: &Circle, vc: Vec2) -> Vec2 {
    if c.full {
        vc - c.vel
    } else {
        let d = vc - me.vel;
        let inv = Fp::ONE.div(Fp::from_milli(SHARE_EQUAL_MILLI));
        d.scale(inv) + me.vel - c.vel
    }
}

/// `true` when following `v` hits some comfort disc inside the horizon (or is already inside one).
fn threatened(me: &Agent, circles: &[Circle], v: Vec2) -> bool {
    let horizon = Fp::from_milli(HORIZON_MS);
    for c in circles {
        let rel = c.pos - me.pos;
        if rel.len_sq() < c.r.mul(c.r) {
            return true;
        }
        let vab = rel_vel(me, c, v);
        if let Some((t0, _)) = sweep(rel, c.r, vab) {
            if t0 >= Fp::ZERO && t0 < horizon {
                return true;
            }
        }
    }
    false
}

/// Steering memory of one agent for this tick's selection (WA1 hysteresis terms).
struct SteerCtx {
    /// Unit heading the lateral components are measured against (zero = no lateral terms).
    heading: Vec2,
    /// Lateral sign of the previous tick's selection (`0` = none).
    lat_sign: i8,
    /// Committed lateral sign while the dwell holds (`0` = none or overridden).
    dwell_sign: i8,
    /// Remembered passing side per circle (`0` none, `1` det > 0, `-1` det < 0).
    sides: Vec<i8>,
    /// Previous selected velocity (deterministic tie-break).
    prev_sel: Vec2,
}

/// Sign of the lateral component of `v` versus the unit `heading` (`0` inside the dead band).
#[inline]
fn lat_sign_of(heading: Vec2, v: Vec2) -> i8 {
    let l = cross(heading, v);
    if l > Fp::from_milli(FLIP_EPS_MM_S) {
        1
    } else if l < Fp::from_milli(-FLIP_EPS_MM_S) {
        -1
    } else {
        0
    }
}

/// Detour `processSample`: cost of candidate velocity `vc` (`None` = pruned, cannot beat `best`).
#[allow(clippy::too_many_arguments)]
fn sample_cost(
    me: &Agent,
    circles: &[Circle],
    vc: Vec2,
    v_des: Vec2,
    inv_vmax: Fp,
    best: Fp,
    (w_des, w_toi): (Fp, Fp),
    ctx: Option<&SteerCtx>,
) -> Option<Fp> {
    let horizon = Fp::from_milli(HORIZON_MS);
    let vpen = w_des.mul((vc - v_des).len().mul(inv_vmax));
    let vcpen = Fp::from_milli(W_CUR_MILLI).mul((vc - me.vel).len().mul(inv_vmax));
    let mut base = vpen + vcpen;
    if let Some(cx) = ctx {
        let ls = lat_sign_of(cx.heading, vc);
        if ls != 0 && cx.lat_sign != 0 && ls != cx.lat_sign {
            base += Fp::from_milli(W_FLIP_MILLI);
        }
        if ls != 0 && cx.dwell_sign != 0 && ls != cx.dwell_sign {
            base += Fp::from_milli(W_DWELL_MILLI);
        }
    }
    if base > best {
        return None;
    }
    let mut tmin = horizon;
    let mut side = Fp::ZERO;
    let mut mem_n = 0_i64;
    let mut mem_bad = 0_i64;
    for (k, c) in circles.iter().enumerate() {
        let vab = rel_vel(me, c, vc);
        if let Some(cx) = ctx {
            let want = cx.sides.get(k).copied().unwrap_or(0);
            if want != 0 {
                mem_n += 1;
                let d = cross(c.pos - me.pos, vab);
                if (d > Fp::from_milli(10) && want < 0) || (d < Fp::from_milli(-10) && want > 0) {
                    mem_bad += 1;
                }
            }
        }
        let s1 = c.dp.dot(vab).mul(Fp::HALF) + Fp::HALF;
        let s2 = c.np.dot(vab).mul(Fp::from_int(2));
        side += s1.min(s2).clamp(Fp::ZERO, Fp::ONE);
        let rel = c.pos - me.pos;
        if rel.len_sq() < c.r.mul(c.r) {
            // Already inside the comfort disc (Detour "avoid more strongly"): the longer this
            // candidate keeps us inside, the higher the cost; no relative motion = maximum cost.
            // Closing further (or passing through the neighbour) counts as an immediate hit.
            let t_exit = if vab.dot(rel) > Fp::ZERO {
                horizon
            } else {
                sweep(rel, c.r, vab).map_or(horizon, |(_, t1)| t1.min(horizon))
            };
            let t_eff = (horizon - t_exit).max(Fp::ZERO).mul(Fp::HALF);
            if t_eff < tmin {
                tmin = t_eff;
            }
        } else if let Some((t0, _)) = sweep(rel, c.r, vab) {
            if t0 >= Fp::ZERO && t0 < tmin {
                tmin = t0;
            }
        }
    }
    if !circles.is_empty() {
        side = side.div(Fp::from_int(circles.len() as i32));
    }
    let spen = Fp::from_milli(W_SIDE_MILLI).mul(side);
    let mpen = if mem_n > 0 {
        Fp::from_milli(W_SIDE_MEM_MILLI).mul(Fp::from_ratio(mem_bad, mem_n))
    } else {
        Fp::ZERO
    };
    let tpen = w_toi.div(Fp::from_milli(100) + tmin.div(horizon));
    Some(base + spen + mpen + tpen)
}

/// Sample pattern `(bam offset from the desired heading, radius permille)`: centre, ring of 8 at
/// radius 1, ring of 8 at radius 1/2 rotated half a step (Detour adaptive, 2 rings x 8 divisions).
const PATTERN: [(i32, i64); 17] = [
    (0, 0),
    (0, 1_000),
    (-8_192, 1_000),
    (8_192, 1_000),
    (-16_384, 1_000),
    (16_384, 1_000),
    (-24_576, 1_000),
    (24_576, 1_000),
    (32_768, 1_000),
    (4_096, 500),
    (-4_096, 500),
    (12_288, 500),
    (-12_288, 500),
    (20_480, 500),
    (-20_480, 500),
    (28_672, 500),
    (-28_672, 500),
];

fn solve(me: &Agent, circles: &[Circle], v_des: Vec2, v_max: Fp, ctx: Option<&SteerCtx>) -> Vec2 {
    let inv_vmax = Fp::ONE.div(v_max);
    // Giving way to a higher class: the desired-velocity weight is scaled down (report: w_priority).
    let yielding = circles.iter().any(|c| c.full);
    let weights = if yielding {
        (
            Fp::from_milli(W_DES_MILLI * YIELD_WDES_MILLI / 1_000),
            Fp::from_milli(W_TOI_MILLI * YIELD_WTOI_MILLI / 1_000),
        )
    } else {
        (Fp::from_milli(W_DES_MILLI), Fp::from_milli(W_TOI_MILLI))
    };
    let dir = if v_des.len() > Fp::from_milli(50) {
        v_des.to_bam()
    } else if me.vel.len() > Fp::from_milli(50) {
        me.vel.to_bam()
    } else {
        0
    };
    let units: Vec<Vec2> = PATTERN
        .iter()
        .map(|&(off, r)| {
            if r == 0 {
                Vec2::ZERO
            } else {
                Vec2::from_bam(dir.wrapping_add(off as u16), Fp::from_milli(r))
            }
        })
        .collect();
    let vmax_sq = (v_max + Fp::from_milli(1)).mul(v_max + Fp::from_milli(1));
    let mut res = v_des.scale(Fp::from_milli(VEL_BIAS_MILLI));
    let mut cr = v_max.mul(Fp::from_milli(1_000 - VEL_BIAS_MILLI));
    let mut best = Fp::from_int(1_000_000);
    // Exact ties break on the distance to the previous selection (ClearPath: pass on the side
    // closest to the current velocity), never on evaluation order.
    let tie_ref = ctx.map_or(me.vel, |c| c.prev_sel);
    let mut best_d2 = Fp::from_int(1_000_000);
    for _ in 0..SAMPLE_DEPTH {
        let mut bvel = res;
        for u in &units {
            let vc = res + u.scale(cr);
            if vc.len_sq() > vmax_sq {
                continue;
            }
            let Some(pen) = sample_cost(me, circles, vc, v_des, inv_vmax, best, weights, ctx) else {
                continue;
            };
            let d2 = (vc - tie_ref).len_sq();
            if pen < best || (pen == best && d2 < best_d2) {
                best = pen;
                best_d2 = d2;
                bvel = vc;
            }
        }
        res = bvel;
        cr = cr.mul(Fp::HALF);
    }
    res
}

/// Full avoidance for an AI-driven player: returns the adjusted desired velocity. Class-0 agents
/// and agents with no predicted conflict inside the horizon get `v_des` back unchanged.
pub fn select_velocity(frame: &Frame, id: usize, v_des: Vec2, v_max: Fp) -> Vec2 {
    let Some(me) = frame.agents.get(id).copied() else {
        return v_des;
    };
    if me.class == CLASS_LOCKED || !me.active {
        return v_des;
    }
    let (circles, _) = gather(frame, id, v_des);
    if circles.is_empty() || !threatened(&me, &circles, v_des) {
        return v_des;
    }
    let v_max = v_max.max(v_des.len()).max(Fp::from_milli(1_000));
    solve(&me, &circles, v_des, v_max, None)
}

/// Age the per-pair side memory once per tick (before any selection): every remembered pair that
/// is not refreshed by an interaction this tick is one tick older; at `SIDE_MEM_IDLE_TICKS` it is
/// forgotten. Also sizes the tables for this frame.
pub fn begin_tick(mem: &mut SteerMemory, frame: &Frame) {
    mem.ensure_len(frame.agents.len());
    for e in &mut mem.pair {
        if *e & 3 == 0 {
            *e = 0;
            continue;
        }
        let idle = (*e >> 2) + 1;
        *e = if idle >= SIDE_MEM_IDLE_TICKS {
            0
        } else {
            (*e & 3) | (idle << 2)
        };
    }
}

/// [`select_velocity`] with the WA1 steering memory (call [`begin_tick`] first on every tick):
/// lateral-sign flip penalty against the previous selection, deterministic tie-break, per-pair
/// remembered passing side and a committed lateral-sign dwell with a safety override. The memory
/// row of `id` is updated with this tick's selection.
pub fn select_velocity_mem(
    frame: &Frame,
    mem: &mut SteerMemory,
    tick: u32,
    id: usize,
    v_des: Vec2,
    v_max: Fp,
) -> Vec2 {
    let n = frame.agents.len();
    let Some(me) = frame.agents.get(id).copied() else {
        return v_des;
    };
    if mem.sel_tick.len() != n || mem.pair.len() != n * n {
        mem.ensure_len(n);
    }
    if me.class == CLASS_LOCKED || !me.active {
        mem.sel_tick[id] = 0;
        mem.lat_sign[id] = 0;
        mem.dwell_sign[id] = 0;
        mem.dwell_left[id] = 0;
        return v_des;
    }
    let continuous = mem.sel_tick[id] != 0 && mem.sel_tick[id].wrapping_add(1) == tick;
    if !continuous {
        mem.lat_sign[id] = 0;
        mem.dwell_sign[id] = 0;
        mem.dwell_left[id] = 0;
        mem.prev_sel[id] = me.vel;
    }
    let heading = if me.vel.len() > Fp::from_milli(300) {
        me.vel.normalize_or_zero()
    } else {
        v_des.normalize_or_zero()
    };
    let (circles, _) = gather(frame, id, v_des);
    // Per-pair passing side: refreshed by every interaction, set once at first contact, cleared as
    // soon as the pair is past its nearest approach (and no longer touching).
    let mut sides = Vec::with_capacity(circles.len());
    for c in &circles {
        let k = id * n + c.id;
        let rel = c.pos - me.pos;
        let w = me.vel - c.vel;
        let receding = rel.dot(w) < Fp::ZERO && rel.len() > Fp::from_milli(2 * BODY_RADIUS_MM);
        if receding {
            mem.pair[k] = 0;
            sides.push(0);
            continue;
        }
        let mut e = mem.pair[k] & 3;
        if e == 0 {
            let det = cross(rel, me.vel - c.vel);
            // Exact symmetry: the determinant is invariant under swapping the pair (both vectors
            // change sign), so both agents read the same tie and the canonical side is agreed.
            e = if det < Fp::from_milli(-10) { 2 } else { 1 };
        }
        mem.pair[k] = e;
        sides.push(if e == 1 { 1 } else { -1 });
    }
    let dwell_active = mem.dwell_left[id] > 0;
    mem.dwell_left[id] = mem.dwell_left[id].saturating_sub(1);
    let out = if circles.is_empty() || !threatened(&me, &circles, v_des) {
        v_des
    } else {
        // Dwell safety override: bodies touching, or the current velocity hits inside 0.3 s.
        let body = Fp::from_milli(2 * BODY_RADIUS_MM);
        let ttc_cap = Fp::from_milli(DWELL_OVERRIDE_TTC_MS);
        let danger = circles.iter().any(|c| {
            let rel = c.pos - me.pos;
            rel.len() < body
                || sweep(rel, c.r, me.vel - c.vel)
                    .is_some_and(|(t0, _)| t0 >= Fp::ZERO && t0 < ttc_cap)
        });
        let ctx = SteerCtx {
            heading,
            lat_sign: mem.lat_sign[id],
            dwell_sign: if dwell_active && !danger {
                mem.dwell_sign[id]
            } else {
                0
            },
            sides,
            prev_sel: mem.prev_sel[id],
        };
        let v_max = v_max.max(v_des.len()).max(Fp::from_milli(1_000));
        let sel = solve(&me, &circles, v_des, v_max, Some(&ctx));
        let ls = lat_sign_of(heading, sel);
        if ls != 0 && (!dwell_active || ls != mem.dwell_sign[id]) {
            mem.dwell_sign[id] = ls;
            mem.dwell_left[id] = DWELL_TICKS;
        }
        sel
    };
    // `0` inside the +-FLIP_EPS band: a near-straight previous selection carries no side.
    mem.lat_sign[id] = lat_sign_of(heading, out);
    mem.prev_sel[id] = out;
    mem.sel_tick[id] = tick;
    out
}

/// Bounded avoidance for a human-controlled player: only while already moving (`>= 1.5 m/s`) and
/// only when body contact is predicted within 12 frames; forward speed along the stick is kept at
/// `>= 90%` of the command and the lateral offset is `<= 30%` of it, so heading never flips.
pub fn human_adjust(frame: &Frame, id: usize, v_cmd: Vec2, v_max: Fp) -> Vec2 {
    let Some(me) = frame.agents.get(id).copied() else {
        return v_cmd;
    };
    let cmd_sp = v_cmd.len();
    if me.class == CLASS_LOCKED
        || !me.active
        || me.vel.len() < Fp::from_milli(HUMAN_MIN_SPEED_MM_S)
        || cmd_sp < Fp::from_milli(500)
    {
        return v_cmd;
    }
    let (circles, imminent) = gather(frame, id, v_cmd);
    if !imminent || circles.is_empty() || !threatened(&me, &circles, v_cmd) {
        return v_cmd;
    }
    let sel = solve(&me, &circles, v_cmd, v_max.max(cmd_sp), None);
    let u = v_cmd.normalize_or_zero();
    let along = sel.dot(u);
    let fwd = along.clamp(cmd_sp.mul(Fp::from_milli(HUMAN_MIN_FORWARD_MILLI)), cmd_sp);
    let lat = (sel - u.scale(along)).clamp_len(cmd_sp.mul(Fp::from_milli(HUMAN_MAX_LATERAL_MILLI)));
    u.scale(fwd) + lat
}

/// Non-penetration constraint on the limited velocity (EA US10692266 style): a player may not close
/// on a body it touches (centre distance < body sum + 5 cm) faster than that body recedes plus the
/// remaining gap per tick. Only the closing component is removed, so contact slides tangentially
/// ("slippery", FC 26) instead of sticking. Applies to every body, the carrier and the
/// human-controlled player included: it is a contact rule, not avoidance steering. The caller then
/// bounds the result with [`contact_project`] so contact never turns or reverses the body.
pub fn contact_constrain(frame: &Frame, id: usize, v: Vec2) -> Vec2 {
    let Some(me) = frame.agents.get(id).copied() else {
        return v;
    };
    let body = Fp::from_milli(2 * BODY_RADIUS_MM);
    let mut out = v;
    for (j, o) in frame.agents.iter().enumerate() {
        if j == id || !o.active {
            continue;
        }
        let touch = body + Fp::from_milli(50);
        let rel = o.pos - me.pos;
        if rel.x.abs() > touch || rel.y.abs() > touch {
            continue;
        }
        let dist = rel.len();
        if dist >= touch || dist < Fp::from_milli(1) {
            continue;
        }
        let n = rel.normalize_or_zero();
        let gap_rate = (dist - body).max(Fp::ZERO).mul(Fp::from_int(60));
        let allowed = o.vel.dot(n).max(Fp::ZERO) + gap_rate;
        let closing = out.dot(n);
        if closing > allowed {
            let before = out.len();
            out -= n.scale(closing - allowed);
            // "Slippery" contact (FC 26): a runner blocked head-on slides along the body instead of
            // stalling, keeping 60% of its speed on the side it was already drifting to.
            let keep = before.mul(Fp::from_milli(SLIDE_KEEP_MILLI));
            if before > Fp::from_milli(1_000) && out.len() < keep {
                let t = Vec2::new(-n.y, n.x);
                let side = if out.dot(t) < Fp::ZERO {
                    Fp::NEG_ONE
                } else {
                    Fp::ONE
                };
                out = n.scale(out.dot(n)) + t.scale(keep.mul(side));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Steering authority: every body in contact (one body for all 22 players)
// ---------------------------------------------------------------------------------------------
//
// FIFA 12's Player Impact Engine covers "every interaction on the pitch" and "every point of
// contact on a player's body" (EA press release, 2011); no FIFA 10-12 source gives the
// user-controlled player a different collision rule (research_notes/Football laws and FIFA engine
// design/fifa_physical_contact_and_referee.md, KQ2 and KQ6). EA keeps three things apart: contact
// physics (every body), physical actions (shield, push-pull: a button for the user, an AI decision
// for the CPU) and steering (the stick for the user, the AI's target for the CPU). Contact may slow
// a body, spoil its touch or floor it, but it does not steer it or lock it to a partner: FIFA 12
// removed FIFA 11's paired lock ("momentum-breaking glitches, where a player gets stuck in a little
// animation cycle against another player", Rutter, The Guardian 2011), FIFA 13 locks only a facing
// angle the user requests, FIFA 17 "you can dribble in any direction you want" in shield battles.
// The same rule therefore applies to the human-controlled player and to every CPU body, with each
// body's own velocity command (stick or AI) as the reference (reports/Football laws and FIFA
// engine design.md, rows 1-2; reports/FIFA keeper recovery contact and flow.md, recs 13-16).

/// Contact may add at most this share of the body's own command speed as a lateral (turning)
/// component (the bound `human_adjust` already uses for avoidance) [estimate, report rec 13].
pub const CONTACT_MAX_LATERAL_MILLI: i64 = 300;
/// Contact stumble duration bounds (ticks; 0.3-1.0 s, report rec 14) [estimate].
pub const STUMBLE_MIN_TICKS: i64 = 18;
pub const STUMBLE_MAX_TICKS: i64 = 60;
/// Contact stumble base duration at severity 0 and 1 (ticks, before the Agility scale).
pub const STUMBLE_BASE_TICKS: i64 = 24;
pub const STUMBLE_SEVERE_TICKS: i64 = 48;
/// Contact stumble top-speed scale at severity 0 and 1 (permille; report rec 14 0.6-0.8)
/// [estimate].
pub const STUMBLE_SPEED_MAX_MILLI: i64 = 800;
pub const STUMBLE_SPEED_MIN_MILLI: i64 = 600;
/// Fall (the top tier of the ladder): `PlayerActionState::Stumbled` for `FALL_BASE_TICKS`, scaled
/// by `(150 - Agility) / 100` into `FALL_MIN_TICKS..=FALL_MAX_TICKS` (the round-5 fall timing).
pub const FALL_BASE_TICKS: i64 = 24;
pub const FALL_MIN_TICKS: i64 = 12;
pub const FALL_MAX_TICKS: i64 = 36;
/// Forced touch of a stumbling carrier: the ball is pushed this far off his line (mm, by
/// severity), and the next stride touch waits this many ticks [estimate].
pub const FORCED_TOUCH_MIN_MM: i64 = 300;
pub const FORCED_TOUCH_MAX_MM: i64 = 600;
pub const FORCED_TOUCH_CD_TICKS: u8 = 10;
/// FIFA 14 shield brake: top-speed scale of a body protecting the ball or jockeying while an
/// opponent's body is in contact (report 0.5-0.7) [estimate]. Applies to whichever body performs
/// the action, the CPU's virtual user included.
pub const SHIELD_CONTACT_BRAKE_MILLI: i64 = 600;

/// Steering-authority projection of a contact-modified velocity `v` for a body whose own velocity
/// command this tick (after its motion limits, before any contact stage) is `cmd`. Contact physics
/// may take speed off the command (the non-penetration constraint and the inelastic core response
/// slow the body by what the other body's mass and motion allow), but it may not turn the body by
/// more than [`CONTACT_MAX_LATERAL_MILLI`] of its command, may not reverse it and may not push it
/// faster than its own command: the component along the command is clamped to `[0, |cmd|]`, the
/// lateral component to 30 % of `|cmd|`. A standing command (`< 1 mm/s`) accepts no contact
/// velocity at all: the push-out moves the body's position, not its velocity. Same rule for the
/// human-controlled player and every CPU body (heading from each body's own intent).
pub fn contact_project(cmd: Vec2, v: Vec2) -> Vec2 {
    let cmd_sp = cmd.len();
    if cmd_sp < Fp::from_milli(1) {
        return Vec2::ZERO;
    }
    let u = cmd.normalize_or_zero();
    let along = v.dot(u);
    let fwd = along.clamp(Fp::ZERO, cmd_sp);
    let lat = (v - u.scale(along)).clamp_len(cmd_sp.mul(Fp::from_milli(CONTACT_MAX_LATERAL_MILLI)));
    u.scale(fwd) + lat
}

/// Contact stumble (the middle tier of the outcome ladder) for a severity `sev_milli` (`0` = just
/// over the stumble threshold or an empty Balance budget, `1000` = the top of the stumble band) and
/// the body's Agility: `(ticks, speed_milli)`. Duration `24..48` ticks by severity, scaled by
/// `(150 - Agility) / 100` and clamped to `18..=60`; top speed `0.8..0.6` by severity. The body
/// keeps steering throughout (FIFA 12 "recover from light challenges", FIFA 13 "stumbling dribble
/// touches", PES 2014 "stumble but instantly recover if clipped").
pub fn contact_stumble(sev_milli: i64, agility: i64) -> (u8, u16) {
    let sev = sev_milli.clamp(0, 1_000);
    let base = STUMBLE_BASE_TICKS + (STUMBLE_SEVERE_TICKS - STUMBLE_BASE_TICKS) * sev / 1_000;
    let ticks = (base * (150 - agility.clamp(0, 99)) / 100).clamp(STUMBLE_MIN_TICKS, STUMBLE_MAX_TICKS);
    let speed = STUMBLE_SPEED_MAX_MILLI - (STUMBLE_SPEED_MAX_MILLI - STUMBLE_SPEED_MIN_MILLI) * sev / 1_000;
    (ticks as u8, speed as u16)
}

/// Fall duration (ticks) for a body with this Agility: `FALL_BASE_TICKS x (150 - Agility) / 100`
/// clamped to `FALL_MIN_TICKS..=FALL_MAX_TICKS`.
pub fn fall_ticks(agility: i64) -> u8 {
    (FALL_BASE_TICKS * (150 - agility.clamp(0, 99)) / 100).clamp(FALL_MIN_TICKS, FALL_MAX_TICKS) as u8
}

/// An active opponent of agent `id` is within the contact distance (shell sum plus
/// `CONTACT_SLOP_MM`, 0.82 m) in the frame.
pub fn opponent_in_contact(frame: &Frame, id: usize) -> bool {
    let Some(me) = frame.agents.get(id).copied() else {
        return false;
    };
    let touch = Fp::from_milli(2 * BODY_RADIUS_MM + CONTACT_SLOP_MM);
    frame.agents.iter().enumerate().any(|(j, o)| {
        j != id && o.active && o.team != me.team && {
            let d = o.pos - me.pos;
            d.x.abs() < touch && d.y.abs() < touch && d.len() < touch
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Motion limits: one locomotion model for every outfield body
// ---------------------------------------------------------------------------------------------
//
// FIFA 10-12 runs one warped-animation locomotion model fed by a desired direction, from the stick
// for the user and from the AI for everyone else (GDC 2010 "Animation Warping for Responsiveness
// in FIFA Soccer"; FIFA's locomotion was even reused "for AI" in Battlefield 3). Attributes make
// the differences, not the controller: Acceleration "is purely about how long it takes a player to
// reach his top speed", Stamina sets "fatigue during a game" with no exception for the controlled
// player (EA Backpage, FIFA 12 attributes guide), Agility governs 90-degree cuts and Balance
// 180-degree stops (FIFA 19 community skill-games test). Pre-FIFA 14 players "could start and stop
// on a dime" (McHardy, Kill Screen 2013) and "were able to change directions almost
// instantaneously, and were limited to turns within 23 degrees" at a sprint (EA, FIFA 14
// Precision Movement), so the model keeps the controlled player's existing first-step response
// and brings every CPU body up to it (reports/Football laws and FIFA engine design.md, row 3).
//
// Calibration (docs/body-contact-and-jostling.md, "One body"; float model of this code), straight
// sprint from rest, 11v11, Acceleration = Pace:
//
// | attributes | top speed | 99 % of top | 10 m | 20 m | 30 m |
// |---|---|---|---|---|---|
// | 40 / 40 | 7.92 m/s | 0.40 s | 1.45 s | 2.72 s | 3.98 s |
// | 70 / 70 | 8.87 m/s | 0.40 s | 1.32 s | 2.43 s | 3.57 s |
// | 90 / 90 | 9.50 m/s | 0.38 s | 1.23 s | 2.28 s | 3.33 s |
//
// Real professionals (Haugen et al. 2013, n = 628): 10 m 1.60 / 1.52 / 1.40 s, 20 m 2.89 / 2.76 /
// 2.58 s, peak 8.36 / 8.81 / 9.71 m/s (10th / 50th / 99th percentile). The model is about 13 %
// quicker than a median professional over 10-20 m and reaches top speed in 0.4 s, as FIFA 10-13
// was quicker than reality ("start and stop on a dime"; FIFA 14 made "the pace slower and much
// more realistic", Doskov) and inside the 1.5 s bound of the keeper-recovery report (rec 18). A
// slower high-speed regime (eFootball's two-regime shape) was tried: it reached top speed in
// 0.7-1.0 s, made the controlled player slower than he has ever been, and left AI recovery runs
// behind `ai::estimate_ticks_to_point`, which plans with near-instant acceleration.

/// Low-speed base acceleration in mm/s^2: `14.4 + 0.095 * acc` m/s^2, the controlled player's
/// long-standing response, now every body's, in every format: one footballer plays 5v5 and 11v11
/// (EA: Rush harnesses "the same gameplay controls and football mechanics of 11v11"). The former
/// 5v5 retune (`17.8 + 0.105 * acc`) is gone (`docs/one-player-model.md`).
#[inline]
pub fn loco_base_mm_s2(acceleration: u8) -> i64 {
    14_400 + acceleration as i64 * 95
}

/// Full-sprint top-speed bonus over the jog/run top speed (permille): `x 1.22` at full sprint
/// throttle, the same for every body in every format (the former 5v5 value was `x 1.205`). The
/// motion model (`sim.rs` `step_all_players`) and every AI time-to-point estimate read it.
pub const MAX_SPRINT_BONUS_PM: i64 = 220;

/// Speed below which a start from (near) rest gets the explosive factor (`x 1.25`).
pub const LOCO_START_MM_S: i64 = 3_200;

/// Braking / cutting cap in mm/s^2: `base x (1.14 + 0.002 * Balance)` (1.24 x base at Balance 50,
/// the controlled player's old cutting response; FIFA 19 test: Balance governs 180-degree stops).
/// From 8.9 m/s to rest in about 0.33 s: FIFA 10-13 "stop on a dime".
pub fn brake_cap_mm_s2(attrs: &PlayerAttributes) -> i64 {
    loco_base_mm_s2(attrs.acceleration) * (1_140 + 2 * attrs.balance() as i64) / 1_000
}

/// Lateral grip of the turn limit in mm/s^2: `17.6 + 0.128 * Agility` m/s^2 (26.6 m/s^2 at Agility
/// 70; the controlled player's old grip, now every body's). At 8.9 m/s that is 172 deg/s, so a
/// 23-degree sprint re-aim (the FIFA 10-13 limit) completes in about 8 ticks.
#[inline]
pub fn turn_grip_mm_s2(attrs: &PlayerAttributes) -> i64 {
    17_600 + crate::ai::agility(attrs) * 128
}

/// Below this speed the turn is not rate-limited (walk and jog follow the stick or the AI target
/// immediately, FIFA 10 "full 360-degree movement"); jogging tops out at about 4 m/s in match
/// tracking bands.
pub const TURN_FREE_BELOW_MM_S: i64 = 4_500;

/// One locomotion step for an outfield body in free movement (`Normal`, `Cooldown`, `Charging`):
/// the velocity moves toward `desired` by at most the braking cap when cutting or braking (speed
/// above 0.9 m/s and the change opposes the velocity), else the acceleration cap (`x 1.25` from
/// rest below 3.2 m/s while `moving`, `x 0.82` when `away_from_facing`: running away from the way
/// the body faces). Identical for every controller: the controlled player's response before the
/// one-body round, unchanged for him.
pub fn locomotion_step(
    old_vel: Vec2,
    desired: Vec2,
    attrs: &PlayerAttributes,
    moving: bool,
    away_from_facing: bool,
) -> Vec2 {
    let base = loco_base_mm_s2(attrs.acceleration);
    let s = old_vel.len();
    let dv = desired - old_vel;
    let cutting_or_braking = s > Fp::from_milli(900) && dv.dot(old_vel) < Fp::ZERO;
    let mut rate = if cutting_or_braking {
        brake_cap_mm_s2(attrs)
    } else if moving && s < Fp::from_milli(LOCO_START_MM_S) {
        base * 125 / 100
    } else {
        base
    };
    if !cutting_or_braking && moving && away_from_facing && s > Fp::from_milli(1_400) {
        rate = rate * 82 / 100;
    }
    let max_dv = Fp::from_milli(rate).mul(Fp::from_ratio(1, 60));
    if dv.len() <= max_dv {
        desired
    } else {
        old_vel + dv.normalize_or_zero().scale(max_dv)
    }
}

/// [`locomotion_step`] plus the turn limit ([`crate::ai::limit_turn_rate`]) for a moving body that
/// faces where it runs: the full free-movement step of every outfield body. Scenario harnesses
/// (tests, tools) drive bodies with it.
pub fn motion_step(old_vel: Vec2, desired: Vec2, attrs: &PlayerAttributes) -> Vec2 {
    let moving = desired.len() > Fp::from_milli(50);
    let v = locomotion_step(old_vel, desired, attrs, moving, false);
    crate::ai::limit_turn_rate(old_vel, v, attrs)
}

// ---------------------------------------------------------------------------------------------
// Push-out and body contact: two-radius body model (round 5, docs/body-contact-and-jostling.md)
// ---------------------------------------------------------------------------------------------
//
// Two radii per player:
// - the SOFT SHELL (`BODY_RADIUS_MM`, centre distance 0.81 m for every pair) is personal space:
//   the round-3 push-out with the report's constants (0.7 x 4, 8 cm / 15 cm deep per tick),
//   priority-class shares between teammates (class 0 never moves), effective-mass shares between
//   opponents, and the stuck-pair nudge;
// - the HARD CORE (`CORE_RADIUS_MM`, centre distance 0.50 m = shoulder-to-shoulder torso centres,
//   research note Q3) is the body: overlap is projected out every tick on the predicted positions
//   (`x + v dt`, i.e. after integration) with DetourCrowd's 0.7 x 4 Jacobi iterations and a 5 m/s
//   depenetration-velocity cap, shared by inverse effective mass (mass x Strength), the carrier
//   included (FIFA 12 Player Impact Engine), with an FC 24 kinetic-shielding bonus for a slow
//   carrier. The core also returns a mass-weighted inelastic closing-velocity removal plus a
//   tangential friction term; the outcome ladder ([`stumble_outcome`]) is applied by the sim.

/// Hard-core radius: half the 0.50 m shoulder-to-shoulder torso-centre distance (bideltoid breadth
/// 0.47-0.50 m, research note Q3 [anthropometry]). Visual torso interpenetration starts below it.
pub const CORE_RADIUS_MM: i64 = 250;
/// Core slop: penetration up to 1 cm is left uncorrected (Unity contact offset 0.01, Box2D
/// `b2_linearSlop` 0.005 m [code]); a resolved pair sits at `>= 0.49 m`.
pub const CORE_SLOP_MM: i64 = 10;
/// Fraction of the core penetration removed per iteration (DetourCrowd `COLLISION_RESOLVE_FACTOR`
/// 0.7 [code]).
pub const CORE_RELAX_MILLI: i64 = 700;
/// Core iterations per tick (DetourCrowd `for iter < 4` [code]); residual `0.3^4 = 0.8 %`.
pub const CORE_ITERS: usize = 4;
/// Depenetration velocity cap (PhysX sample `setMaxDepenetrationVelocity(5)` [code]; Unity default
/// 10 m/s): `5 m/s / 60 Hz = 83 mm` per body per tick.
pub const CORE_DEPEN_MM_S: i64 = 5_000;
pub const CORE_CAP_MM: i64 = CORE_DEPEN_MM_S / 60;
/// Tangential friction: share of the tangential relative velocity removed at a core contact
/// (Weiss et al. 2019 frictional term, `mu` in `[0, 1]` [peer-reviewed]; value [estimate]).
pub const CORE_FRICTION_MILLI: i64 = 300;
/// A pair still inside the core while the shell stuck counter exceeds this many ticks gets a
/// sideways detach push (DetourCrowd perpendicular push for coincident agents [code]; FC 26 "move
/// stuck stumbling players sideways" [pitch notes]).
pub const CORE_DETACH_TICKS: u8 = 3;
/// Sideways detach push per tick (inside the depenetration cap) [estimate].
pub const CORE_DETACH_MM: i64 = 20;
/// Renderer contact: a pair counts as `in_contact` while its centres are closer than the shell sum
/// plus this slop (`0.82 m`).
pub const CONTACT_SLOP_MM: i64 = 10;
/// Kinetic shielding (FC 24): a carrier slower than this resists like a heavier body.
pub const SHIELD_SPEED_MM_S: i64 = 1_000;
/// Shielding mass factor `1.5 + 0.025 * (Strength_carrier - Strength_other)`, clamped to `1..=3`
/// (FC 24 "scaled by Strength difference" [pitch notes]; values [estimate]).
pub const SHIELD_BASE_MILLI: i64 = 1_500;
pub const SHIELD_PER_STR_MILLI: i64 = 25;
pub const SHIELD_MAX_MILLI: i64 = 3_000;
/// Outcome ladder (report: jostle below 170 permille = 1 m/s, stumble candidate 170-500, fall
/// candidate above 500 = 3 m/s). Below this onset closing speed an opponent contact is a jostle.
pub const JOSTLE_CLOSING_MM_S: i64 = 1_000;
/// Stumble threshold on the velocity the LOSER absorbs (`closing x its inverse-effective-mass
/// share`): `STUMBLE_BASE + STUMBLE_PER_RESIST x resist`, `resist = (2 Strength + Balance) / 3`
/// head-on, `(Strength + 2 Balance) / 3` glancing (FIFA 13: Strength resists the knock, Balance
/// keeps you up after glancing contact [pitch notes]; values [estimate], tuned on replay metrics
/// so open-play stumbles stay rare).
pub const STUMBLE_BASE_MM_S: i64 = 2_000;
pub const STUMBLE_PER_RESIST_MM_S: i64 = 20;
/// Fall band: a stumble whose absorbed velocity exceeds the first threshold by this much, or whose
/// onset closing exceeds `FALL_CLOSING_MM_S` while the stumble threshold is passed, is a fall
/// (longer stumble; a carrier releases the ball).
pub const FALL_EXTRA_MM_S: i64 = 2_000;
/// LEGACY (read only by `psfc-replay`'s `collisions.depth.jostle_pair_ticks`, which now reads 0):
/// round 5 held side-by-side CPU opponents in a 60-tick jostle lock at 0.58 m with tangential
/// friction, then a 30-tick cooldown. FIFA 12 removed FIFA 11's paired lock for every player, so
/// the sim never opens one any more and `PlayerState::jostle_partner` / `jostle_ticks` stay 0.
pub const JOSTLE_MAX_TICKS: u8 = 60;
pub const JOSTLE_COOLDOWN_TICKS: u8 = 30;
/// LEGACY: the old lock's shoulder-contact radius (centres at 0.58 m).
pub const JOSTLE_RADIUS_MM: i64 = 290;

/// LEGACY: centre distance the old jostle lock held a pair at after `ticks` ticks (0.58 m, then a
/// ramp back to the shell sum over the cooldown). No pair is held any more; kept for the
/// analytics' legacy metric.
pub fn jostle_pair_dist_mm(ticks: u8) -> i64 {
    let open = 2 * JOSTLE_RADIUS_MM;
    let shell = 2 * BODY_RADIUS_MM;
    if ticks < JOSTLE_MAX_TICKS {
        return open;
    }
    let t = i64::from((ticks - JOSTLE_MAX_TICKS).min(JOSTLE_COOLDOWN_TICKS));
    open + (shell - open) * t / i64::from(JOSTLE_COOLDOWN_TICKS)
}
/// Balance budget (PES 2017 Balance = "how many consecutive pushes", FIFA "stay on his feet after
/// multiple contacts"): `0..=1000`, drains on every opponent contact tick the body loses
/// (`BUDGET_DRAIN_BASE + closing / BUDGET_DRAIN_DIV`, scaled down by Balance), refills
/// `BUDGET_REFILL` per tick out of contact (about 1.5 s from empty). When it is empty the next
/// losing contact above the jostle speed is a stumble.
pub const BUDGET_DRAIN_BASE: i64 = 6;
pub const BUDGET_DRAIN_DIV: i64 = 40;
pub const BUDGET_REFILL: i64 = 11;
/// Speed loss of a stumbling body: 20 % at the first threshold, 40 % at the second (FIFA 13
/// "slowed or thrown off balance", research note Q6 ladder 20-40 % [estimate]).
pub const STUMBLE_LOSS_MIN_MILLI: i64 = 200;
pub const STUMBLE_LOSS_MAX_MILLI: i64 = 400;
/// Renderer contact strength normalisation: `1000 permille = 6 m/s` closing at onset.
pub const CONTACT_FULL_MM_S: i64 = 6_000;
/// Per-tick decay of the renderer contact strength while the contact persists (`x 0.92`, half-life
/// about 8 ticks).
pub const CONTACT_DECAY_MILLI: i64 = 920;

/// A body for the push-out / contact solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    pub pos: Vec2,
    /// Read only: the solver never writes it (core velocity changes are returned in
    /// [`ContactResult::dvel`]).
    pub vel: Vec2,
    pub class: u8,
    /// Mass proxy in kg (`68 + 0.3 * strength`, plus the shielding bonus of a body on protect or
    /// jockey, whoever controls it).
    pub mass: i64,
    pub active: bool,
    /// Consecutive ticks this body has been overlapping someone's shell (updated by the solver).
    pub stuck_ticks: u8,
    /// FIFA Strength (`PlayerAttributes::strength`, 0..=99).
    pub strength: u8,
    /// FIFA Balance (0..=99, `PlayerAttributes::balance()`): how well the body stays on its feet
    /// after contact (budget drain, glancing-contact resistance).
    pub balance: u8,
    /// `0` home, `1` away.
    pub team: u8,
    /// Has the ball.
    pub carrier: bool,
    /// Never displaced by the core (a diving keeper); the other body takes the whole correction.
    pub pinned: bool,
    /// May receive a stumble outcome (open play, free-moving state, not a keeper).
    pub can_stumble: bool,
    /// Stamina `0..=1000` (fatigue factor of the effective mass, FC 25 shielding vs fatigue).
    pub stamina_permille: i32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            class: CLASS_TACTICAL,
            mass: 83,
            active: true,
            stuck_ticks: 0,
            strength: 50,
            balance: 50,
            team: 0,
            carrier: false,
            pinned: false,
            can_stumble: false,
            stamina_permille: 1_000,
        }
    }
}

/// Per-body result of [`resolve_contacts`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactResult {
    /// Total position change this tick (shell + core).
    pub disp: Vec<Vec2>,
    /// Velocity change from the core response (mass-weighted closing removal + friction).
    pub dvel: Vec<Vec2>,
    /// The body touched a hard core this tick.
    pub core: Vec<bool>,
    /// Nearest body within the shell sum plus `CONTACT_SLOP_MM` after resolution (renderer).
    pub nearest: Vec<Option<usize>>,
}

const YIELD: [i64; 4] = [0, 1, 2, 3];

/// Effective mass of `b` against `other` (kg x permille): `mass * (0.5 + 0.01 * Strength)` times a
/// fatigue factor, times the kinetic-shielding factor for a slow carrier facing an opponent.
pub fn effective_mass(b: &Body, other: &Body) -> i64 {
    // (68 + 0.3 S) x (1 + 0.5 (S - 50) / 50) x fatigue (0.8 + 0.2 stamina) [report; estimate].
    let fatigue = 800 + b.stamina_permille.clamp(0, 1_000) as i64 / 5;
    let base = b.mass.max(1) * (500 + 10 * b.strength as i64) / 1_000 * fatigue;
    if b.carrier && other.team != b.team && b.vel.len() < Fp::from_milli(SHIELD_SPEED_MM_S) {
        let f = (SHIELD_BASE_MILLI + SHIELD_PER_STR_MILLI * (b.strength as i64 - other.strength as i64))
            .clamp(1_000, SHIELD_MAX_MILLI);
        base * f / 1_000
    } else {
        base
    }
}

/// Core displacement shares `(a, b)`: inverse effective mass; a pinned body never moves.
fn core_shares(a: &Body, b: &Body) -> (Fp, Fp) {
    match (a.pinned, b.pinned) {
        (true, true) => (Fp::HALF, Fp::HALF),
        (true, false) => (Fp::ZERO, Fp::ONE),
        (false, true) => (Fp::ONE, Fp::ZERO),
        (false, false) => {
            let ma = effective_mass(a, b);
            let mb = effective_mass(b, a);
            (Fp::from_ratio(mb, ma + mb), Fp::from_ratio(ma, ma + mb))
        }
    }
}

/// Outcome ladder for one body absorbing `dv_mm_s` at a contact (`glancing`: tangential relative
/// speed above the normal closing speed; `budget_empty`: its Balance budget is exhausted).
/// Returns `(tier, loss_milli)`: `0` jostle, `1` stumble, `2` fall.
pub fn stumble_outcome(b: &Body, dv_mm_s: i64, glancing: bool, budget_empty: bool) -> (u8, i64) {
    if !b.can_stumble {
        return (0, 0);
    }
    let (s, bal) = (b.strength as i64, b.balance as i64);
    let resist = if glancing { (s + 2 * bal) / 3 } else { (2 * s + bal) / 3 };
    let t1 = STUMBLE_BASE_MM_S + STUMBLE_PER_RESIST_MM_S * resist;
    if dv_mm_s < t1 {
        if budget_empty {
            return (1, STUMBLE_LOSS_MIN_MILLI);
        }
        return (0, 0);
    }
    let over = (dv_mm_s - t1).min(FALL_EXTRA_MM_S);
    let loss = STUMBLE_LOSS_MIN_MILLI + (STUMBLE_LOSS_MAX_MILLI - STUMBLE_LOSS_MIN_MILLI) * over / FALL_EXTRA_MM_S;
    (if over >= FALL_EXTRA_MM_S { 2 } else { 1 }, loss)
}

/// Inverse-effective-mass share of a contact that `a` absorbs against `b` (`0..=1`).
pub fn absorbed_share(a: &Body, b: &Body) -> Fp {
    core_shares(a, b).0
}

/// First-contact contest (FC 24 "the higher the difference in Strength"): a smoothstep in
/// `Strength_winner - Strength_loser` from 0 at a difference of 0 to 1 at 16 (0.5 at the old step
/// of 8), returned in permille. Replaces the round-3 hard step at a difference of 8.
pub fn strength_contest_milli(diff: i64) -> i64 {
    let x = (diff * 1_000 / 16).clamp(0, 1_000);
    x * x * (3_000 - 2 * x) / 1_000_000
}

#[inline]
fn pair_dir(bodies: &[Body], a: usize, d: Vec2, dist: Fp) -> Vec2 {
    if dist > Fp::from_milli(1) {
        d.normalize_or_zero()
    } else {
        // Coincident: separate along the perpendicular of a's velocity (index order).
        let pv = bodies[a].vel.normalize_or_zero();
        if pv == Vec2::ZERO {
            Vec2::new(Fp::ONE, Fp::ZERO)
        } else {
            Vec2::new(-pv.y, pv.x)
        }
    }
}

#[inline]
fn avg(v: Vec2, cnt: i32) -> Vec2 {
    Vec2::new(v.x.div(Fp::from_int(cnt)), v.y.div(Fp::from_int(cnt)))
}

/// Damped, capped, position-only overlap resolution (shell + core). Returns the per-body
/// displacement applied this tick; see [`resolve_contacts`] for the velocity response and outcomes.
pub fn resolve_overlaps(bodies: &mut [Body]) -> Vec<Vec2> {
    resolve_contacts(bodies).disp
}

/// Soft shell + hard core contact solver in ascending pair order. Moves positions only; velocity
/// changes, outcomes and renderer contacts are returned.
pub fn resolve_contacts(bodies: &mut [Body]) -> ContactResult {
    let n = bodies.len();
    let start: Vec<Vec2> = bodies.iter().map(|b| b.pos).collect();
    let mut res = ContactResult {
        disp: vec![Vec2::ZERO; n],
        dvel: vec![Vec2::ZERO; n],
        core: vec![false; n],
        nearest: vec![None; n],
    };
    shell_pass(bodies);
    core_pass(bodies, &mut res);
    let r = Fp::from_milli(2 * BODY_RADIUS_MM);
    let slop = Fp::from_milli(PUSH_SLOP_MM);
    let touch = r + Fp::from_milli(CONTACT_SLOP_MM);
    // Stuck counters (still overlapping the shell after the pass) and renderer contacts.
    let mut over = vec![false; n];
    let mut best = vec![touch; n];
    for a in 0..n {
        if !bodies[a].active {
            continue;
        }
        for b in (a + 1)..n {
            if !bodies[b].active {
                continue;
            }
            let dist = (bodies[b].pos - bodies[a].pos).len();
            if dist + slop < r {
                over[a] = true;
                over[b] = true;
            }
            if dist < best[a] {
                best[a] = dist;
                res.nearest[a] = Some(b);
            }
            if dist < best[b] {
                best[b] = dist;
                res.nearest[b] = Some(a);
            }
        }
    }
    for (b, o) in bodies.iter_mut().zip(over) {
        b.stuck_ticks = if o {
            b.stuck_ticks.saturating_add(1)
        } else {
            0
        };
    }
    for (i, b) in bodies.iter().enumerate() {
        res.disp[i] = b.pos - start[i];
    }
    res
}

/// Soft-shell push-out (personal space): slop, relaxation, fixed iterations, 8 cm per-tick cap
/// (15 cm when deep), lateral nudge for stuck pairs. Teammates share by priority class and mass
/// (class 0 never moves: AI teammates give way to their carrier and chaser, FIFA 10 "less colliding
/// with team mates"); opponents share by effective mass (Strength, kinetic shielding, fatigue),
/// the carrier included (FIFA 12 Player Impact Engine: "heavier players given the advantage"), so
/// no team-plan class (which depends on who controls a body) decides an opponent contact. One
/// shell radius for every pair: no jostle lock.
fn shell_pass(bodies: &mut [Body]) {
    let n = bodies.len();
    let r_shell = Fp::from_milli(2 * BODY_RADIUS_MM);
    let slop = Fp::from_milli(PUSH_SLOP_MM);
    let relax = Fp::from_milli(PUSH_RELAX_MILLI);
    let cap = Fp::from_milli(PUSH_CAP_MM);
    let nudge = Fp::from_milli(STUCK_NUDGE_MM);
    let mut total = vec![Vec2::ZERO; n];
    // Deepest overlap per body at the start of the pass (sets its per-tick cap).
    let mut deepest = vec![Fp::ZERO; n];
    for iter in 0..PUSH_ITERS {
        let mut disp = vec![Vec2::ZERO; n];
        let mut cnt = vec![0_i32; n];
        for a in 0..n {
            if !bodies[a].active {
                continue;
            }
            for b in (a + 1)..n {
                if !bodies[b].active {
                    continue;
                }
                let d = bodies[b].pos - bodies[a].pos;
                let dist = d.len();
                let r = r_shell;
                if dist + slop >= r {
                    continue;
                }
                let dir = pair_dir(bodies, a, d, dist);
                if iter == 0 {
                    let depth = r - dist;
                    deepest[a] = deepest[a].max(depth);
                    deepest[b] = deepest[b].max(depth);
                }
                let pen = (r - dist).mul(relax);
                let wa = YIELD[bodies[a].class.min(3) as usize] * 1_000 / bodies[a].mass.max(1);
                let wb = YIELD[bodies[b].class.min(3) as usize] * 1_000 / bodies[b].mass.max(1);
                let opponents = bodies[a].team != bodies[b].team;
                let (sa, sb) = if opponents {
                    // Opponents: physics, not team etiquette. Shares by effective mass with kinetic
                    // shielding (the carrier is not an immovable wall, FIFA 12 Player Impact
                    // Engine); a pinned body (keeper on the turf) never moves.
                    core_shares(&bodies[a], &bodies[b])
                } else if wa + wb == 0 {
                    // Two class-0 bodies (e.g. both teams' chasers): symmetric separation.
                    (Fp::HALF, Fp::HALF)
                } else {
                    (Fp::from_ratio(wa, wa + wb), Fp::from_ratio(wb, wa + wb))
                };
                let mut step = dir.scale(pen);
                if iter == 0
                    && (bodies[a].stuck_ticks > STUCK_TICKS || bodies[b].stuck_ticks > STUCK_TICKS)
                {
                    // FC 26: stuck pairs are moved to the side so they can detach.
                    let t = Vec2::new(-dir.y, dir.x);
                    let tv = (bodies[b].vel - bodies[a].vel).dot(t);
                    let sign = if tv < Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                    step += t.scale(nudge.mul(sign));
                }
                disp[a] -= step.scale(sa);
                disp[b] += step.scale(sb);
                cnt[a] += 1;
                cnt[b] += 1;
            }
        }
        for i in 0..n {
            if cnt[i] == 0 {
                continue;
            }
            let avg = avg(disp[i], cnt[i]);
            // 8 cm per tick; overlaps deeper than 10 cm (restart placements, scripted lunges) may
            // take up to 15 cm per tick so they never persist.
            let deep_extra = (deepest[i] - Fp::from_milli(PUSH_DEEP_MM)).max(Fp::ZERO);
            let cap_i = (cap + deep_extra).min(Fp::from_milli(PUSH_CAP_DEEP_MM));
            let want = (total[i] + avg).clamp_len(cap_i);
            let applied = want - total[i];
            bodies[i].pos += applied;
            total[i] = want;
        }
    }
}

/// Hard-core pass on the predicted (post-integration, post-shell) positions: Jacobi-averaged
/// projection, `CORE_RELAX` x `CORE_ITERS`, depenetration cap `CORE_CAP_MM` per body per tick,
/// inverse-effective-mass shares with the carrier included. On the first iteration it also
/// computes the inelastic velocity response and the friction term.
fn core_pass(bodies: &mut [Body], res: &mut ContactResult) {
    res.core = vec![false; bodies.len()];
    let n = bodies.len();
    let r = Fp::from_milli(2 * CORE_RADIUS_MM);
    let slop = Fp::from_milli(CORE_SLOP_MM);
    let relax = Fp::from_milli(CORE_RELAX_MILLI);
    let cap = Fp::from_milli(CORE_CAP_MM);
    let mu = Fp::from_milli(CORE_FRICTION_MILLI);
    let detach = Fp::from_milli(CORE_DETACH_MM);
    let mut total = vec![Vec2::ZERO; n];
    let mut dv = vec![Vec2::ZERO; n];
    let mut dv_cnt = vec![0_i32; n];
    for iter in 0..CORE_ITERS {
        let mut disp = vec![Vec2::ZERO; n];
        let mut cnt = vec![0_i32; n];
        for a in 0..n {
            if !bodies[a].active {
                continue;
            }
            for b in (a + 1)..n {
                if !bodies[b].active {
                    continue;
                }
                let d = bodies[b].pos - bodies[a].pos;
                let dist = d.len();
                if dist + slop >= r {
                    continue;
                }
                let dir = pair_dir(bodies, a, d, dist);
                let (sa, sb) = core_shares(&bodies[a], &bodies[b]);
                let t = Vec2::new(-dir.y, dir.x);
                if iter == 0 {
                    // Inelastic (restitution 0) closing removal shared by inverse effective mass
                    // (Kim et al. impulse), plus Weiss-style tangential friction.
                    let closing = (bodies[a].vel - bodies[b].vel).dot(dir);
                    let tv = (bodies[b].vel - bodies[a].vel).dot(t);
                    if closing > Fp::ZERO {
                        dv[a] -= dir.scale(closing.mul(sa));
                        dv[b] += dir.scale(closing.mul(sb));
                    }
                    let fr = tv.mul(mu);
                    dv[a] += t.scale(fr.mul(sa));
                    dv[b] -= t.scale(fr.mul(sb));
                    dv_cnt[a] += 1;
                    dv_cnt[b] += 1;
                }
                let mut step = dir.scale((r - dist).mul(relax));
                if iter == 0
                    && (bodies[a].stuck_ticks > CORE_DETACH_TICKS
                        || bodies[b].stuck_ticks > CORE_DETACH_TICKS)
                {
                    // Torsos locked together for several ticks: push sideways so they detach.
                    let tv = (bodies[b].vel - bodies[a].vel).dot(t);
                    let sign = if tv < Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                    step += t.scale(detach.mul(sign));
                }
                disp[a] -= step.scale(sa);
                disp[b] += step.scale(sb);
                cnt[a] += 1;
                cnt[b] += 1;
                res.core[a] = true;
                res.core[b] = true;
            }
        }
        let mut any = false;
        for i in 0..n {
            if cnt[i] == 0 {
                continue;
            }
            any = true;
            let want = (total[i] + avg(disp[i], cnt[i])).clamp_len(cap);
            bodies[i].pos += want - total[i];
            total[i] = want;
        }
        if !any {
            break;
        }
    }
    for i in 0..n {
        if dv_cnt[i] > 0 {
            res.dvel[i] = avg(dv[i], dv_cnt[i]);
        }
    }
}
