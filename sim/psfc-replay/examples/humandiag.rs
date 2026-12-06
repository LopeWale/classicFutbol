//! Human-pad diagnostic: a scripted pad on the home side (sprint at goal with the ball, pass every
//! second and a half, shoot inside 20 m, chase the ball when off it) against the CPU. Reports
//! what a person on the pad feels: speed on the ball, how long a button press takes to act, pass
//! speed, and how fast the receiver is moving after he takes the pass.
//! The pad is crude (it never tackles and runs straight at goal), so its side keeps the ball only
//! about 5% of the time: read the per-touch figures, not the match result.
//! Usage: humandiag <5v5|11v11> <seed_from> <seed_to> [minutes]
#![allow(clippy::float_arithmetic)]

use psfc_sim::{FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation, PlayerRole, SideController};

const BTN_PASS: u16 = 1 << 0;
const BTN_SHOOT: u16 = 1 << 3;
const BTN_SPRINT: u16 = 1 << 4;

fn m(v: psfc_sim::Fp) -> f64 {
    v.to_milli() as f64 / 1000.0
}

fn stick(dx: f64, dy: f64) -> (i8, i8) {
    let n = dx.hypot(dy).max(1e-6);
    ((dx / n * 127.0) as i8, (dy / n * 127.0) as i8)
}

#[derive(Default)]
struct Mean(f64, u64);
impl Mean {
    fn add(&mut self, v: f64) {
        self.0 += v;
        self.1 += 1;
    }
    fn get(&self) -> f64 {
        self.0 / self.1.max(1) as f64
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let s0: u64 = a[2].parse().unwrap();
    let s1: u64 = a[3].parse().unwrap();
    let minutes: u32 = a.get(4).map_or(6, |x| x.parse().unwrap());
    let (mut on_ball, mut off_ball, mut pass_lat, mut shot_lat, mut pass_mps) =
        (Mean::default(), Mean::default(), Mean::default(), Mean::default(), Mean::default());
    let (mut recv_speed, mut recv_speed_1s, mut pass_flight) = (Mean::default(), Mean::default(), Mean::default());
    let (mut pass_press, mut pass_done, mut pass_kept) = (0u64, 0u64, 0u64);
    let (mut shots, mut goals, mut poss, mut open) = (0u64, 0u64, 0u64, 0u64);
    let mut top = 0.0f64;
    for seed in s0..=s1 {
        let mut snap = if five { FixtureSnapshot::sample_five_a_side(seed) } else { FixtureSnapshot::sample_eleven_a_side(seed) };
        snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let cap = snap.rules.half_duration_ticks * 5 + 6000;
        let mut prev_pos: Vec<(f64, f64)> = Vec::new();
        let mut hold_ticks = 0u32; // ticks the controlled player has had the ball
        let mut pass_btn = 0u32; // ticks of pass press left
        let mut shoot_btn = 0u32;
        let mut pass_pressed_at: Option<u32> = None;
        let mut shot_pressed_at: Option<u32> = None;
        let mut in_flight: Option<u32> = None; // tick the human pass left the foot
        let mut probe: Option<u32> = None;
        let mut passer = usize::MAX;
        let mut recv_probe: Option<(usize, u32)> = None;
        let mut prev_ball = (0.0f64, 0.0f64);
        while !sim.is_finished() && sim.state().tick < cap {
            // Build the pad frame from the state before the tick.
            let frame = {
                let st = sim.state();
                let c = st.controlled_idx[0];
                let me = &st.players[0][c];
                let gkx = st.players[0].iter().find(|p| matches!(p.role, PlayerRole::Goalkeeper)).map_or(-1.0, |g| m(g.pos.x));
                let dir = if gkx < 0.0 { 1.0 } else { -1.0 };
                let hl = m(st.format.half_length());
                let (px, py) = (m(me.pos.x), m(me.pos.y));
                let (bx, by) = (m(st.ball.pos.x), m(st.ball.pos.y));
                let mine = st.ball.owner.map(|(t, i)| (t.index(), i)) == Some((0, c));
                let mut f = InputFrame::IDLE;
                f.buttons = BTN_SPRINT;
                if mine {
                    hold_ticks += 1;
                    let (gx, gy) = (dir * hl, 0.0);
                    let (sx, sy) = stick(gx - px, gy - py);
                    f.move_x = sx;
                    f.move_y = sy;
                    f.aim_x = sx;
                    f.aim_y = sy;
                    let dist = (gx - px).hypot(gy - py);
                    if shoot_btn == 0 && pass_btn == 0 {
                        if dist < 20.0 {
                            shoot_btn = 10;
                            shot_pressed_at = Some(st.tick);
                        } else if hold_ticks >= 90 {
                            pass_btn = 4;
                            pass_pressed_at = Some(st.tick);
                            pass_press += 1;
                            hold_ticks = 0;
                            passer = c;
                        }
                    }
                } else {
                    hold_ticks = 0;
                    let (sx, sy) = stick(bx - px, by - py);
                    f.move_x = sx;
                    f.move_y = sy;
                }
                if pass_btn > 0 {
                    pass_btn -= 1;
                    f.buttons |= BTN_PASS;
                }
                if shoot_btn > 0 {
                    shoot_btn -= 1;
                    f.buttons |= BTN_SHOOT;
                }
                f
            };
            sim.tick(&[frame, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let st = sim.state();
            let is_open = matches!(st.phase, MatchPhase::OpenPlay);
            let c = st.controlled_idx[0];
            let cur: Vec<(f64, f64)> = st.players[0].iter().map(|p| (m(p.pos.x), m(p.pos.y))).collect();
            let b = (m(st.ball.pos.x), m(st.ball.pos.y));
            let owner = st.ball.owner.map(|(t, i)| (t.index(), i));
            let speed_of = |i: usize| -> f64 {
                if prev_pos.len() == cur.len() { (cur[i].0 - prev_pos[i].0).hypot(cur[i].1 - prev_pos[i].1) * 60.0 } else { 0.0 }
            };
            if is_open {
                open += 1;
                if owner.is_some_and(|o| o.0 == 0) {
                    poss += 1;
                }
                let sp = speed_of(c);
                if sp < 15.0 {
                    if owner == Some((0, c)) {
                        on_ball.add(sp);
                        top = top.max(sp);
                    } else {
                        off_ball.add(sp);
                    }
                }
            }
            for e in &evs {
                if e.team.index() != 0 {
                    continue;
                }
                match e.event_type {
                    MatchEventType::Pass => {
                        if let Some(t) = pass_pressed_at.take() {
                            pass_lat.add(f64::from(st.tick - t));
                            pass_done += 1;
                            in_flight = Some(st.tick);
                            probe = Some(st.tick + 3);
                        }
                    }
                    MatchEventType::Shot => {
                        shots += 1;
                        if let Some(t) = shot_pressed_at.take() {
                            shot_lat.add(f64::from(st.tick - t));
                        }
                    }
                    MatchEventType::Goal => goals += 1,
                    _ => {}
                }
            }
            if probe == Some(st.tick) {
                pass_mps.add((b.0 - prev_ball.0).hypot(b.1 - prev_ball.1) * 60.0);
                probe = None;
            }
            if let (Some(t0), Some(o)) = (in_flight, owner) {
                if st.tick > t0 + 2 && o != (0, passer) {
                    pass_flight.add(f64::from(st.tick - t0) / 60.0);
                    if o.0 == 0 {
                        pass_kept += 1;
                        recv_speed.add(speed_of(o.1));
                        recv_probe = Some((o.1, st.tick + 60));
                    }
                    in_flight = None;
                }
            }
            if in_flight.is_some_and(|t0| st.tick > t0 + 360) || !is_open {
                in_flight = None;
            }
            if let Some((i, t)) = recv_probe {
                if st.tick >= t {
                    if owner == Some((0, i)) {
                        recv_speed_1s.add(speed_of(i));
                    }
                    recv_probe = None;
                }
            }
            if pass_pressed_at.is_some_and(|t| st.tick > t + 90) {
                pass_pressed_at = None;
            }
            if shot_pressed_at.is_some_and(|t| st.tick > t + 90) {
                shot_pressed_at = None;
            }
            prev_pos = cur;
            prev_ball = b;
        }
    }
    let n = (s1 - s0 + 1) as f64;
    println!("format,matches,on_ball_mps,on_ball_top_mps,off_ball_mps,pass_press_to_kick_ticks,passes_pressed,passes_played,pass_mps,pass_flight_s,pass_kept_share,receiver_mps_at_touch,receiver_mps_1s_later,shot_press_to_kick_ticks,shots_per_match,goals_per_match,possession");
    println!(
        "{},{},{:.2},{:.2},{:.2},{:.1},{},{},{:.2},{:.2},{:.3},{:.2},{:.2},{:.1},{:.1},{:.2},{:.3}",
        a[1], n, on_ball.get(), top, off_ball.get(), pass_lat.get(), pass_press, pass_done, pass_mps.get(), pass_flight.get(),
        pass_kept as f64 / pass_done.max(1) as f64, recv_speed.get(), recv_speed_1s.get(), shot_lat.get(), shots as f64 / n, goals as f64 / n,
        poss as f64 / open.max(1) as f64
    );
}
