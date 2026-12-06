#!/usr/bin/env python3
"""Before/after shot tables from the `shotctx` CSVs.

Usage: make_tables.py <before dir> <after dir>   (each holds ctx-<format>-<level>.csv)

Outcome groups: goal; saved (caught or parried); blocked (last played by an outfield defender,
or deflected behind for a corner); missed (wide, over the bar, off the woodwork, out of play);
other (a keeper pick-up that earned no save, a touch by a team-mate, a ball that stopped short).
"On target" is goal + saved, the way a match report counts it.
"""
import collections
import csv
import math
import sys

B, A = sys.argv[1], sys.argv[2]
LV = ["amateur", "semi_pro", "professional", "world_class", "legendary"]
FM = ["11v11", "5v5"]
MISS = {"wide", "over", "woodwork", "dead"}
BLOCK = {"blocked", "corner"}
SAVE = {"caught", "parried"}
HW, GH = 3.66, 2.44


def load(d, f, lv):
    return list(csv.DictReader(open(f"{d}/ctx-{f}-{lv}.csv")))


def pc(a, b):
    return f"{100 * a / b:.0f}% ({a}/{b})" if b else "-"


def summ(rows):
    c = collections.Counter(r["outcome"] for r in rows)
    n = len(rows)
    g = c["goal"]
    sv = sum(c[k] for k in SAVE)
    bl = sum(c[k] for k in BLOCK)
    ms = sum(c[k] for k in MISS)
    return dict(m=len({r["seed"] for r in rows}), n=n, g=g, sv=sv, bl=bl, ms=ms, ot=n - g - sv - bl - ms)


def goals_per_match(rows):
    per = collections.Counter()
    seeds = {r["seed"] for r in rows}
    for r in rows:
        per[r["seed"]] += r["outcome"] == "goal"
    v = [per[s] for s in seeds]
    mean = sum(v) / len(v)
    se = math.sqrt(sum((x - mean) ** 2 for x in v) / (len(v) - 1) / len(v))
    return mean, se


def heading(r):
    """Where the struck ball's own flight was heading: 'in', 'out' or None (stops short)."""
    if not r["pred_y_m"]:
        return None
    y, z = abs(float(r["pred_y_m"])), float(r["pred_z_m"])
    return "in" if y <= HW and z <= GH else "out"


print("## Professional, what became of every shot\n")
print("| Format | | Shots | On target | Blocked | Missed | Other | Goals | Kept out by the keeper |\n|---|---|---|---|---|---|---|---|---|")
print("| real football | 4,440 shots | | 33% | 25% | 42% | | 9.5% | 71% |")
for f in FM:
    for t, d in (("before", B), ("after", A)):
        s = summ(load(d, f, "professional"))
        print(f"| {f} | {t} | {s['n']} | {pc(s['g'] + s['sv'], s['n'])} | {pc(s['bl'], s['n'])} | {pc(s['ms'], s['n'])} | {pc(s['ot'], s['n'])} | {pc(s['g'], s['n'])} | {pc(s['sv'], s['g'] + s['sv'])} |")

print("\n## Every level\n")
for f in FM:
    print(f"### {f}\n\n| Level (matches) | Shots per team | Goals per team | Goals per match (standard error) | On target | Kept out by the keeper | Blocked | Missed | Other |\n|---|---|---|---|---|---|---|---|---|")
    tot = {}
    for lv in LV:
        for t, d in (("before", B), ("after", A)):
            rows = load(d, f, lv)
            s = summ(rows)
            gm, se = goals_per_match(rows)
            print(f"| {lv} {t} ({s['m']}) | {s['n'] / s['m'] / 2:.2f} | {s['g'] / s['m'] / 2:.2f} | {gm:.2f} ({se:.2f}) | {pc(s['g'] + s['sv'], s['n'])} | {pc(s['sv'], s['g'] + s['sv'])} | {pc(s['bl'], s['n'])} | {pc(s['ms'], s['n'])} | {pc(s['ot'], s['n'])} |")
            tot.setdefault(t, collections.Counter()).update(s)
    for t in ("before", "after"):
        s = tot[t]
        print(f"| all levels {t} ({s['m']}) | {s['n'] / s['m'] / 2:.2f} | {s['g'] / s['m'] / 2:.2f} | {s['g'] / s['m']:.2f} | {pc(s['g'] + s['sv'], s['n'])} | {pc(s['sv'], s['g'] + s['sv'])} | {pc(s['bl'], s['n'])} | {pc(s['ms'], s['n'])} | {pc(s['ot'], s['n'])} |")
    print()


def band(d):
    d = float(d)
    return 0 if d < 6 else 1 if d < 11 else 2 if d < 16.5 else 3


BN = ["0-6 m", "6-11 m", "11-16.5 m", "16.5-25 m"]
REAL = [(66.9, 24.6, 8.5, 52.3, 78.2), (47.8, 33.1, 19.1, 25.4, 53.2), (40.5, 32.3, 27.2, 13.4, 33.0), (28.6, 38.2, 33.2, 4.3, 15.2)]
RSH = [3.9, 19.6, 22.7, 33.9]
print("## Professional, foot shots by distance\n")
for f in FM:
    print(f"### {f}\n\n| Distance | | Share of foot shots | On target | Missed | Blocked | Goal | Goal per on-target shot |\n|---|---|---|---|---|---|---|---|")
    data = {t: [r for r in load(d, f, "professional") if "header" not in r["label"]] for t, d in (("before", B), ("after", A))}
    for b in range(4):
        r = REAL[b]
        print(f"| {BN[b]} | real | {RSH[b]}% | {r[0]}% | {r[1]}% | {r[2]}% | {r[3]}% | {r[4]}% |")
        for t in ("before", "after"):
            rows = [x for x in data[t] if band(x["dist_m"]) == b]
            s = summ(rows)
            print(f"| | {t} | {pc(s['n'], len(data[t]))} | {pc(s['g'] + s['sv'], s['n'])} | {pc(s['ms'], s['n'])} | {pc(s['bl'], s['n'])} | {pc(s['g'], s['n'])} | {pc(s['g'], s['g'] + s['sv'])} |")
    print()

print("## Professional, by kind of shot\n\n| Format | Kind | | Shots | Goal | Saved | Blocked | Missed | Other |\n|---|---|---|---|---|---|---|---|---|")
for f in FM:
    for lab, name in (("shoots", "driven"), ("curls", "finesse"), ("header", "header")):
        for t, d in (("before", B), ("after", A)):
            allr = load(d, f, "professional")
            s = summ([x for x in allr if x["label"] == lab])
            print(f"| {f} | {name} | {t} | {pc(s['n'], len(allr))} | {pc(s['g'], s['n'])} | {pc(s['sv'], s['n'])} | {pc(s['bl'], s['n'])} | {pc(s['ms'], s['n'])} | {pc(s['ot'], s['n'])} |")

print("\n## Professional, where the struck ball was heading (its own flight, before anyone touched it)\n")
print("| Format | | Heading inside the frame | Heading wide or over | Stops short | Saves made on shots heading wide or over |\n|---|---|---|---|---|---|")
for f in FM:
    for t, d in (("before", B), ("after", A)):
        rows = load(d, f, "professional")
        h = collections.Counter(heading(r) for r in rows)
        out_saved = sum(1 for r in rows if heading(r) == "out" and r["outcome"] in SAVE)
        print(f"| {f} | {t} | {pc(h['in'], len(rows))} | {pc(h['out'], len(rows))} | {pc(h[None], len(rows))} | {pc(out_saved, h['out'])} |")

print("\n## Professional, clear chances (chance quality at or above the level's good-chance mark)\n")
for f in FM:
    for t, d in (("before", B), ("after", A)):
        rows = [x for x in load(d, f, "professional") if x["class"] == "good"]
        allr = load(d, f, "professional")
        m = len({r["seed"] for r in allr})
        s = summ(rows)
        print(f"- {f} {t}: {s['n'] / m / 2:.2f} per team per match, scored {pc(s['g'], s['n'])}, {s['g'] / m / 2:.2f} goals per team from them")
