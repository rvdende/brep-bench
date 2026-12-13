#!/bin/bash
# official.sh: the official harness on the present binary, in its own copy; the results stay there until copied
. "$(dirname "$0")/tick.sh"; set -e; cd "$(dirname "$0")/../../.."; export PATH=$HOME/.elan/bin:$PATH; R=~/.cache/brep-bench-run; K=kernels/leancad; BIN=.lake/build/bin/brep-bench-leancad
rsync -a --exclude .git --exclude 'kernels/*/' --exclude node_modules ./ $R/; rsync -a --exclude .lake $K/ $R/$K/; cp $K/$BIN $R/$K/$BIN; cp results/leancad.json $R/before-full.json
cd $R; date +%T; set +e; tick "the official run" run.log timeout --foreground 7200 python3 harness/run.py --kernel leancad; echo "exit $?"; date +%T
python3 - <<'P'
import json
o=json.load(open('before-full.json')); n=json.load(open('results/leancad.json'))
print(o['tally'],'->',n['tally'])
O={c['case']:c for c in o['cases']}; N={c['case']:c for c in n['cases']}
for k in N:
    if O.get(k,{}).get('outcome')!=N[k]['outcome']: print(k,O.get(k,{}).get('outcome'),'->',N[k]['outcome'],N[k]['why'][:140])
P
