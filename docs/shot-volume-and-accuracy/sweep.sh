#!/bin/bash
# Shot data for every level, both formats: Professional on seeds 1-24, the other four on 1-12.
# usage: sweep.sh <shotctx binary> <outdir>
#   (cd sim && cargo build --release -p psfc-replay --example shotctx) builds
#   sim/target/release/examples/shotctx
BIN=$1; OUT=$2; mkdir -p "$OUT"
{
  for f in 11v11 5v5; do echo "$f professional 24"; done
  for lv in amateur semi_pro world_class legendary; do for f in 11v11 5v5; do echo "$f $lv 12"; done; done
} | xargs -P 4 -L 1 bash -c '"$0" "$2" "$3" 1 "$4" > "$1/ctx-$2-$3.csv" 2>/dev/null' "$BIN" "$OUT"
