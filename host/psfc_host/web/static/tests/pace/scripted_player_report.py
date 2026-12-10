#!/usr/bin/env python3
"""Metrics from scripted_player_probe.cjs recordings: what the scripted keyboard player got, per version.

Usage: scripted_player_report.py <label=file.json> [...]
Each sample count is printed next to its figure (n=...); a figure with n=0 is printed as "-".
"""
import json, math, sys, statistics as st

# record fields
T, PH, CI, X, Y, VX, VY, ACT, BX, BY, BZ, BVX, BVY, BVZ, OS, OI, KB, SX, SY, HS, AS, DRILL, ACI, CLK = range(24)
K_DIR, K_SHIFT, K_SPACE, K_L = 15, 16, 32, 64


def spd(r):
    return math.hypot(r[VX], r[VY]) / 1000.0


def med(a):
    return st.median(a) if a else None


def fmt(v, d=1):
    return "-" if v is None else f"{v:.{d}f}"


def runs(flags):
    """Lengths of consecutive True runs."""
    out, n = [], 0
    for f in flags:
        if f:
            n += 1
        elif n:
            out.append(n); n = 0
    if n:
        out.append(n)
    return out


def analyze(path):
    d = json.load(open(path))
    f = d["rec"]["f"]
    m = {}
    n = len(f)
    m["frames"] = n
    m["score"] = f"{f[-1][HS]}-{f[-1][AS]}"
    m["tick_ms"] = d.get("tickMs")
    m["loop_ms"] = med(d["timing"]["loopMs"])
    m["render_js_ms"] = med(d["timing"]["rMs"])
    openp = [r for r in f if r[PH] == 1]
    m["open_share"] = len(openp) / n
    dead = runs([r[PH] not in (1, 12) for r in f])
    m["dead_n"] = len(dead)
    m["dead_med_s"] = (med(dead) or 0) / 60
    m["dead_max_s"] = (max(dead) if dead else 0) / 60
    home = sum(1 for r in openp if r[OS] == 0)
    away = sum(1 for r in openp if r[OS] == 1)
    m["home_poss"] = home / max(1, home + away)
    onball = [r for r in openp if r[OS] == 0 and r[OI] == r[CI]]
    m["human_on_ball_share"] = len(onball) / max(1, len(openp))
    # sprint with the ball: direction + sprint held, no drill
    sb = [spd(r) for r in onball if (r[KB] & K_DIR) and (r[KB] & K_SHIFT) and r[DRILL] == 0]
    m["on_ball_sprint_mps"] = (st.mean(sb) if sb else None, len(sb))
    m["on_ball_sprint_p90"] = sorted(sb)[int(len(sb) * 0.9)] if sb else None
    ob = [spd(r) for r in openp if not (r[OS] == 0 and r[OI] == r[CI]) and (r[KB] & K_DIR) and (r[KB] & K_SHIFT)]
    m["off_ball_sprint_mps"] = (st.mean(ob) if ob else None, len(ob))
    # input authority: direction + sprint held in open play, but the player is under 2 m/s
    held = [(r[KB] & K_DIR) and (r[KB] & K_SHIFT) and r[PH] == 1 for r in f]
    slow = [h and spd(r) < 2.0 for h, r in zip(held, f)]
    m["held_frames"] = sum(1 for h in held if h)
    m["held_slow_share"] = sum(1 for s in slow if s) / max(1, m["held_frames"])
    sr = runs(slow)
    m["held_slow_longest_s"] = (max(sr) if sr else 0) / 60
    m["held_slow_runs_over_half_s"] = sum(1 for x in sr if x >= 30)
    # screen speed while sprinting with the ball (px/s on a 1280 px wide view)
    px = []
    for i in range(1, n):
        a, b = f[i - 1], f[i]
        if b[PH] == 1 and b[OS] == 0 and b[OI] == b[CI] and a[CI] == b[CI] and (b[KB] & K_SHIFT) and b[DRILL] == 0 and a[SX] >= 0 and b[SX] >= 0:
            px.append(math.hypot(b[SX] - a[SX], b[SY] - a[SY]) * 60)
    m["screen_px_s"] = (st.mean(px) if px else None, len(px))
    # stop drill: keys released while carrying
    stops, starts, dist1 = [], [], []
    revs = []
    i = 1
    while i < n:
        if f[i][DRILL] == 1 and f[i - 1][DRILL] != 1:
            v0 = spd(f[i - 1]); ci = f[i][CI]
            j = i; t_stop = None
            while j < n and f[j][DRILL] == 1 and f[j][CI] == ci and f[j][OS] == 0 and f[j][OI] == ci:
                if t_stop is None and spd(f[j]) < 1.0:
                    t_stop = j - i
                j += 1
            if v0 > 5.0 and t_stop is not None:
                stops.append(t_stop)
            # restart: keys come back at j
            if j < n and f[j][DRILL] == 0 and f[j][CI] == ci and f[j][OS] == 0 and f[j][OI] == ci and spd(f[j]) < 1.5 and (f[j][KB] & K_DIR):
                k = j; t3 = t6 = None; x0, y0 = f[j][X], f[j][Y]
                while k < n and k - j < 120 and f[k][CI] == ci and f[k][OS] == 0 and f[k][OI] == ci and (f[k][KB] & K_DIR):
                    s = spd(f[k])
                    if t3 is None and s >= 3.0: t3 = k - j
                    if t6 is None and s >= 6.0: t6 = k - j
                    if k - j == 60: dist1.append(math.hypot(f[k][X] - x0, f[k][Y] - y0) / 1000)
                    k += 1
                if t3 is not None: starts.append((t3, t6))
            i = max(j, i + 1)
        elif f[i][DRILL] == 2 and f[i - 1][DRILL] != 2:
            a = f[i - 1]; v0 = spd(a); ci = f[i][CI]
            if v0 > 5.0:
                ux, uy = a[VX] / (v0 * 1000), a[VY] / (v0 * 1000)
                j = i; t0 = t3 = None
                while j < n and f[j][DRILL] == 2 and f[j][CI] == ci:
                    along = (f[j][VX] * ux + f[j][VY] * uy) / 1000
                    if t0 is None and along < 0: t0 = j - i
                    if t3 is None and along < -3.0: t3 = j - i
                    j += 1
                revs.append((t0, t3))
                i = max(j, i + 1)
            else:
                i += 1
        else:
            i += 1
    m["stop_ticks"] = (med(stops), len(stops))
    m["start_to_3mps_ticks"] = (med([s[0] for s in starts]), len(starts))
    t6 = [s[1] for s in starts if s[1] is not None]
    m["start_to_6mps_ticks"] = (med(t6), len(t6))
    m["dist_first_second_m"] = (med(dist1), len(dist1))
    r0 = [r[0] for r in revs if r[0] is not None]; r3 = [r[1] for r in revs if r[1] is not None]
    m["reverse_to_zero_ticks"] = (med(r0), len(revs))
    m["reverse_to_3mps_ticks"] = (med(r3), len(r3))
    # passes and shots: key press while carrying -> ball leaves the foot
    def kicks(bit):
        out = []
        for i in range(1, n):
            a, b = f[i - 1], f[i]
            if (b[KB] & bit) and not (a[KB] & bit) and b[PH] == 1 and a[OS] == 0 and a[OI] == a[CI]:
                ci = a[CI]; j = i
                while j < n and j - i < 90 and f[j][OS] == 0 and f[j][OI] == ci:
                    j += 1
                if j < n and j - i < 90 and f[j][OS] == -1:
                    k = min(n - 1, j + 2)
                    bs = math.hypot(f[k][BVX], f[k][BVY]) / 1000
                    # next owner
                    q = j
                    while q < n and q - j < 240 and f[q][OS] == -1 and f[q][PH] == 1:
                        q += 1
                    kept = q < n and f[q][OS] == 0 and f[q][PH] == 1
                    # speed of the controlled player in the half second after a kept pass arrives
                    after = [spd(f[z]) for z in range(q, min(n, q + 30))] if kept else []
                    out.append((j - i, bs, (q - j) if q < n else None, kept, st.mean(after) if after else None))
                else:
                    out.append((None, None, None, False, None))
        return out
    ps = kicks(K_SPACE)
    done = [p for p in ps if p[0] is not None]
    m["pass_presses"] = len(ps)
    m["pass_played"] = len(done)
    m["pass_press_to_kick_ticks"] = (med([p[0] for p in done]), len(done))
    m["pass_ball_mps"] = (st.mean([p[1] for p in done]) if done else None, len(done))
    kept = [p for p in done if p[3]]
    m["pass_kept"] = (len(kept), len(done))
    m["pass_flight_s"] = (med([p[2] for p in kept]) / 60 if kept else None, len(kept))
    aft = [p[4] for p in kept if p[4] is not None]
    m["after_receive_mps"] = (st.mean(aft) if aft else None, len(aft))
    ss = kicks(K_L)
    sdone = [p for p in ss if p[0] is not None]
    m["shot_presses"] = len(ss)
    m["shot_press_to_kick_ticks"] = (med([p[0] for p in sdone]), len(sdone))
    m["shot_ball_mps"] = (st.mean([p[1] for p in sdone]) if sdone else None, len(sdone))
    # tackles: L pressed while the other side has the ball; won = our side or nobody has it 30 ticks on
    tk = won = 0
    for i in range(1, n):
        a, b = f[i - 1], f[i]
        if (b[KB] & K_L) and not (a[KB] & K_L) and a[OS] == 1 and b[PH] == 1:
            tk += 1
            k = min(n - 1, i + 30)
            if f[k][OS] == 0: won += 1
    m["tackles"] = (won, tk)
    # control switches while not in possession
    # A switch within 12 frames of the switch key going down is the player's own; the rest are the game's.
    K_Q = 128
    last_q = -99; sw = own = 0
    for i in range(1, n):
        if (f[i][KB] & K_Q) and not (f[i - 1][KB] & K_Q): last_q = i
        if f[i][CI] != f[i - 1][CI] and f[i][PH] == 1 and f[i][OS] != 0:
            sw += 1
            if i - last_q <= 12: own += 1
    defmin = sum(1 for r in openp if r[OS] != 0) / 3600
    m["switches_per_def_min"] = sw / defmin if defmin else None
    m["own_switches_per_def_min"] = own / defmin if defmin else None
    m["game_switches_per_def_min"] = (sw - own) / defmin if defmin else None
    # how long one player stays under control without the ball (seconds), and how far they are from it
    spells = []; cur = 0
    for i in range(1, n):
        if f[i][PH] == 1 and f[i][OS] != 0:
            if f[i][CI] != f[i - 1][CI] and cur: spells.append(cur); cur = 0
            cur += 1
        elif cur: spells.append(cur); cur = 0
    m["control_spell_s"] = (med(spells) / 60 if spells else None, len(spells))
    dd = [math.hypot(r[BX] - r[X], r[BY] - r[Y]) / 1000 for r in openp if r[OS] == 1]
    m["dist_to_ball_opp_m"] = (med(dd) if dd else None, len(dd))
    m["switching"] = d.get("switching", {}).get("auto", "auto") + " / " + d.get("switching", {}).get("move", "low")
    return m


def pair(v, d=1):
    return "-" if v[0] is None else f"{fmt(v[0], d)} (n={v[1]})"


ROWS = [
    ("auto switching / move assistance", lambda m: m["switching"]),
    ("frames recorded", lambda m: str(m["frames"])),
    ("score (person-CPU)", lambda m: m["score"]),
    ("sim step in browser (ms)", lambda m: fmt(m["tick_ms"], 2)),
    ("open play share", lambda m: f"{m['open_share']*100:.0f}%"),
    ("stoppages: count / median s / longest s", lambda m: f"{m['dead_n']} / {m['dead_med_s']:.1f} / {m['dead_max_s']:.1f}"),
    ("person's side possession", lambda m: f"{m['home_poss']*100:.0f}%"),
    ("person on the ball, share of open play", lambda m: f"{m['human_on_ball_share']*100:.0f}%"),
    ("sprint with ball, mean m/s", lambda m: pair(m["on_ball_sprint_mps"], 2)),
    ("sprint with ball, 90th pct m/s", lambda m: fmt(m["on_ball_sprint_p90"], 2)),
    ("sprint without ball, mean m/s", lambda m: pair(m["off_ball_sprint_mps"], 2)),
    ("stick+sprint held but under 2 m/s", lambda m: f"{m['held_slow_share']*100:.1f}% of {m['held_frames']}"),
    ("  longest such stretch (s) / stretches over 0.5 s", lambda m: f"{m['held_slow_longest_s']:.2f} / {m['held_slow_runs_over_half_s']}"),
    ("on-screen speed, sprint with ball (px/s of 1280)", lambda m: pair(m["screen_px_s"], 0)),
    ("release stick: ticks to under 1 m/s", lambda m: pair(m["stop_ticks"], 0)),
    ("from rest: ticks to 3 m/s", lambda m: pair(m["start_to_3mps_ticks"], 0)),
    ("from rest: ticks to 6 m/s", lambda m: pair(m["start_to_6mps_ticks"], 0)),
    ("from rest: metres in first second", lambda m: pair(m["dist_first_second_m"], 2)),
    ("reverse at sprint: ticks to stop going forward", lambda m: pair(m["reverse_to_zero_ticks"], 0)),
    ("reverse at sprint: ticks to 3 m/s the other way", lambda m: pair(m["reverse_to_3mps_ticks"], 0)),
    ("pass presses / played", lambda m: f"{m['pass_presses']} / {m['pass_played']}"),
    ("pass: press to kick (ticks)", lambda m: pair(m["pass_press_to_kick_ticks"], 0)),
    ("pass: ball speed m/s", lambda m: pair(m["pass_ball_mps"], 1)),
    ("pass: reached a team-mate", lambda m: f"{m['pass_kept'][0]} of {m['pass_kept'][1]}"),
    ("pass: flight to team-mate (s)", lambda m: pair(m["pass_flight_s"], 2)),
    ("speed in the 0.5 s after receiving (m/s)", lambda m: pair(m["after_receive_mps"], 2)),
    ("shot presses", lambda m: str(m["shot_presses"])),
    ("shot: press to kick (ticks)", lambda m: pair(m["shot_press_to_kick_ticks"], 0)),
    ("shot: ball speed m/s", lambda m: pair(m["shot_ball_mps"], 1)),
    ("tackle presses won / made", lambda m: f"{m['tackles'][0]} / {m['tackles'][1]}"),
    ("player switches per minute without the ball", lambda m: fmt(m["switches_per_def_min"], 1)),
    ("  made by the game", lambda m: fmt(m["game_switches_per_def_min"], 1)),
    ("  made by the player (switch key)", lambda m: fmt(m["own_switches_per_def_min"], 1)),
    ("seconds one player stays in control without the ball (median)", lambda m: pair(m["control_spell_s"], 2)),
    ("metres from the ball while the opponent has it (median)", lambda m: pair(m["dist_to_ball_opp_m"], 1)),
]

if __name__ == "__main__":
    cols = []
    for a in sys.argv[1:]:
        label, path = a.split("=", 1)
        try:
            cols.append((label, analyze(path)))
        except FileNotFoundError:
            pass
    print("| | " + " | ".join(c[0] for c in cols) + " |")
    print("|---|" + "---|" * len(cols))
    for name, fn in ROWS:
        print(f"| {name} | " + " | ".join(fn(m) for _, m in cols) + " |")
