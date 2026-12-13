#!/bin/bash
# go.sh FILE WORDS…: write the cases of FILE, build, run those named
export PATH=$HOME/.elan/bin:$PATH; D=$(cd "$(dirname "$0")" && pwd); . $D/tick.sh
[ -f "$1" ] && { python3 $D/mk.py $1 || exit 1; }; shift
cd $D/../../../../leancad && tick "building the kernel" $D/b0.log lake build || { grep -E "^error" -A7 $D/b0.log | grep -v trace | head -50; exit 1; }
cd $D/.. && tick "building the cases" $D/build.log timeout --foreground 500 lake --packages=$D/pk.json build || { grep -E "^error" -A6 $D/build.log | grep -v "✔\|trace" | head -60; exit 1; }
[ "$1" = PARTS ] && { shift; cd $D; exec python3 parts.py "$@"; }
python3 $D/run.py "$@"
