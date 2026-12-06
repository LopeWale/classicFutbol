"""Prints the tables in docs/keeper-positioning.md from the CSVs in this folder.

Usage: python3 docs/keeper-positioning/make_tables.py

Every share is printed with the count it is a share of. Files are gkposdiag outputs
(`sim/psfc-replay/examples/gkposdiag.rs`): `<run>-shots-<format>-<level>-seeds1-<n>.csv` has one
row per shot with the keeper as he was one tick before the strike, `<run>-open-play-...csv` has
his open-play ticks by ball distance and decision state.
"""
import csv
import glob
import os
import statistics as st

HERE = os.path.dirname(os.path.abspath(__file__))
LEVELS = ["amateur", "semi_pro", "professional", "world_class", "legendary"]
BANDS = [(6, 11, "6-11 m"), (11, 16.5, "11-16.5 m"), (16.5, 25, "16.5-25 m")]


def shots(run, fmt, level, folder=""):
    paths = glob.glob(os.path.join(HERE, folder, f"{run}-shots-{fmt}-{level}-seeds1-*.csv"))
    if not paths:
        return None, 0
    path = paths[0]
    n = int(path.rsplit("seeds1-", 1)[1].split(".")[0])
    return list(csv.DictReader(open(path))), n


def open_play(run, fmt, level):
    paths = glob.glob(os.path.join(HERE, f"{run}-open-play-{fmt}-{level}-seeds1-*.csv"))
    return list(csv.DictReader(open(paths[0]))) if paths else None


def share(k, n):
    return f"{100 * k / n:.0f}% ({k}/{n})" if n else "-"


def kept(rows):
    on = [r for r in rows if r["on_target"] == "1"]
    return share(sum(r["outcome"] != "goal" for r in on), len(on))


def moving(rows):
    return share(sum(float(r["speed_mps"]) > 1 for r in rows), len(rows))


def band(rows, lo, hi):
    return [r for r in rows if lo <= float(r["shot_dist_m"]) < hi]


def headline(fmt):
    b, n = shots("before", fmt, "professional")
    a, _ = shots("after", fmt, "professional")
    print(f"\n### {fmt}, Professional, {n} matches each\n")
    print("| | Before | After |")
    print("|---|---|---|")
    row = lambda name, f: print(f"| {name} | {f(b)} | {f(a)} |")
    row("Shots per match", lambda r: f"{len(r) / n:.1f}")
    row("On target per match", lambda r: f"{sum(x['on_target'] == '1' for x in r) / n:.1f}")
    row("Goals per match (from shots)", lambda r: f"{sum(x['outcome'] == 'goal' for x in r) / n:.2f}")
    row("On-target shots kept out", kept)
    wound = lambda r: [x for x in r if int(x["windup_ticks"]) > 0 and float(x["shot_dist_m"]) < 31]
    row("Keeper under 1 m/s at a strike that had a wind-up", lambda r: share(sum(float(x["speed_mps"]) <= 1 for x in wound(r)), len(wound(r))))
    row("Keeper retreating faster than 1 m/s at the strike", lambda r: share(sum(float(x["radial_mps"]) < -1 for x in r), len(r)))
    for lo, hi, name in BANDS:
        row(f"{name}: mean depth", lambda r: f"{st.mean(float(x['depth_m']) for x in band(r, lo, hi)):.2f} m")
        row(f"{name}: deepest", lambda r: f"{max(float(x['depth_m']) for x in band(r, lo, hi)):.2f} m")
        row(f"{name}: keeper moving faster than 1 m/s", lambda r: moving(band(r, lo, hi)))
        row(f"{name}: on-target shots kept out", lambda r: kept(band(r, lo, hi)))
        row(f"{name}: goals per shot", lambda r: f"{sum(x['outcome'] == 'goal' for x in band(r, lo, hi)) / max(1, len(band(r, lo, hi))):.2f}")
    close = lambda r: band(r, 0, 6)
    row("Inside 6 m: on-target shots kept out", lambda r: kept(close(r)))


def levels():
    print("\n### Every level\n")
    print("| Format | Level | Matches | Goals per match, before | after | On-target kept out, before | after | Keeper moving at the strike (shots inside 16.5 m), before | after |")
    print("|---|---|---|---|---|---|---|---|---|")
    for fmt in ["5v5", "11v11"]:
        for level in LEVELS:
            b, n = shots("before", fmt, level)
            a, _ = shots("after", fmt, level)
            if not b or not a:
                continue
            g = lambda r: f"{sum(x['outcome'] == 'goal' for x in r) / n:.2f}"
            print(f"| {fmt} | {level} | {n} | {g(b)} | {g(a)} | {kept(b)} | {kept(a)} | {moving(band(b, 0, 16.5))} | {moving(band(a, 0, 16.5))} |")


def sweep():
    print("\n### Depth variants, Professional\n")
    print("| Format | Set fraction (one-on-one fraction, hold gap) | Matches | Goals per match | On-target kept out | 6-11 m: mean depth | 6-11 m: kept out | 11-16.5 m: kept out |")
    print("|---|---|---|---|---|---|---|---|")
    names = [("before", "before the change", ""), ("set167", "0.167 (0.38, 6 m)", "sweep"), ("set220", "0.22 (0.38, 6 m)", "sweep"), ("set250", "0.25 (0.38, 6 m)", "sweep"), ("set380", "0.38 (0.38, 6 m): shipped", "sweep"), ("set380ovo500", "0.38 (0.50, 3.5 m)", "sweep")]
    for fmt in ["5v5", "11v11"]:
        for run, label, folder in names:
            r, n = shots(run, fmt, "professional", folder)
            if not r:
                continue
            c = band(r, 6, 11)
            print(f"| {fmt} | {label} | {n} | {sum(x['outcome'] == 'goal' for x in r) / n:.2f} | {kept(r)} | {st.mean(float(x['depth_m']) for x in c):.2f} m | {kept(c)} | {kept(band(r, 11, 16.5))} |")


def open_tables():
    print("\n### Open play: the keeper while the opponent has the ball or it is loose, Professional\n")
    print("| Format | Ball distance | State | Ticks, before | after | Mean depth, before | after | Deepest, before | after | Share of ticks moving faster than 1 m/s, before | after |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for fmt in ["5v5", "11v11"]:
        b = {(r["ball_dist_m"], r["state"]): r for r in open_play("before", fmt, "professional")}
        a = {(r["ball_dist_m"], r["state"]): r for r in open_play("after", fmt, "professional")}
        for dist in ["6-11", "11-16.5", "16.5-25", "25-40"]:
            for state in ["set", "one_v_one", "recover", "race"]:
                x, y = b.get((dist, state)), a.get((dist, state))
                if not x and not y:
                    continue
                f = lambda r, k, fmt_="{}": fmt_.format(r[k]) if r else "-"
                p = lambda r: f"{100 * float(r['moving_share']):.0f}%" if r else "-"
                print(f"| {fmt} | {dist} m | {state} | {f(x, 'ticks')} | {f(y, 'ticks')} | {f(x, 'depth_mean_m')} m | {f(y, 'depth_mean_m')} m | {f(x, 'depth_max_m')} m | {f(y, 'depth_max_m')} m | {p(x)} | {p(y)} |")


for fmt in ["5v5", "11v11"]:
    headline(fmt)
levels()
sweep()
open_tables()
