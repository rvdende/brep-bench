#!/bin/bash
# ab.sh CASE X Y Z R [width]
timeout 100 $(dirname "$0")/../.lake/build/bin/brep-bench-leancad --about $1 $2 $3 $4 $5 | grep -v "^same" | sed 's/LeanKernel.Net.//g; s/some //g; s/\([0-9]\)000 /\1 /g' | cut -c1-${6:-420}
