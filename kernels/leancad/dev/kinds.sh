#!/bin/bash
# kinds.sh CASE…: what the STEP file just written for a case is made of, its bytes (zipped too), and its measures
cd "$(dirname "$0")/out"; for c in "$@"; do f=${c/\//_}.step; echo "$c $(stat -c %s $f) bytes, $(gzip -c $f | wc -c) zipped:" $(grep -oE "PLANE|[A-Z]*_SURFACE\w*|CIRCLE|ELLIPSE|B_SPLINE_CURVE\w*|LINE\(|ADVANCED_FACE|EDGE_CURVE|VERTEX_LOOP" $f | sort | uniq -c | awk '{print $2"="$1}')
  ../../../../harness/mass/target/release/mass $f | head -c 90; echo; done
