"""Side-by-side comparison of per-shot keeper rows (gkposdiag SHOTS_OUT files) from several runs.

Usage: compare_runs.py <max_seed> <label>=<file> [<label>=<file> ...]

Every share is printed with the count it is a share of. "kept out" is on-target shots that did
not become goals; "+-" is one binomial standard error, so two runs differ for real only when the
gap is clearly larger than the two errors combined.
"""
import csv
import math
import statistics as st
import sys

BANDS = [(0, 6, "0-6 m"), (6, 11, "6-11 m"), (11, 16.5, "11-16.5 m"), (16.5, 25, "16.5-25 m")]


def share(k, n):
    if not n:
        return "-"
    p = k / n
    return f"{100 * p:.0f}% +-{100 * math.sqrt(p * (1 - p) / n):.0f} ({k}/{n})"


def main():
    max_seed = int(sys.argv[1])
    runs = []
    for arg in sys.argv[2:]:
        label, path = arg.split("=", 1)
        runs.append((label, [r for r in csv.DictReader(open(path)) if int(r["seed"]) <= max_seed]))
    w = max(len(label) for label, _ in runs) + 2
    print(f"{max_seed} matches per run")
    print(f"{'run':{w}s}{'shots/match':>12s}{'on target/match':>17s}{'goals/match':>13s}   on-target shots kept out")
    for label, rows in runs:
        on = [r for r in rows if r["on_target"] == "1"]
        goals = sum(r["outcome"] == "goal" for r in rows)
        kept = sum(r["outcome"] != "goal" for r in on)
        print(f"{label:{w}s}{len(rows) / max_seed:12.1f}{len(on) / max_seed:17.1f}{goals / max_seed:13.2f}   {share(kept, len(on))}")
    for lo, hi, name in BANDS:
        print(f"\nshots from {name}")
        print(f"{'run':{w}s}{'shots':>6s}{'depth m':>9s}{'of dist':>9s}{'moving >1 m/s':>20s}{'goals/shot':>12s}   on-target kept out")
        for label, rows in runs:
            r = [x for x in rows if lo <= float(x["shot_dist_m"]) < hi]
            if not r:
                print(f"{label:{w}s}{0:6d}")
                continue
            o = [x for x in r if x["on_target"] == "1"]
            mov = sum(float(x["speed_mps"]) > 1 for x in r)
            print(
                f"{label:{w}s}{len(r):6d}{st.mean(float(x['depth_m']) for x in r):9.2f}"
                f"{st.mean(float(x['frac_of_dist']) for x in r):9.2f}"
                f"{f'{100 * mov / len(r):.0f}% ({mov}/{len(r)})':>20s}"
                f"{sum(x['outcome'] == 'goal' for x in r) / len(r):12.2f}   "
                f"{share(sum(x['outcome'] != 'goal' for x in o), len(o))}"
            )


main()
