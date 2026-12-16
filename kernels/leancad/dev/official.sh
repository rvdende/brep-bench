#!/bin/bash
# official.sh [WORD…]: the official harness on the present binary, in its own copy; the results stay there until copied.
# (TIMEOUT=N gives every case that long, in place of 60 s or its own limit: not to be published.)
# With words only the cases with one of them in their name (an exact name is that case alone), folded into the last results
. "$(dirname "$0")/tick.sh"; set -e; cd "$(dirname "$0")/../../.."; export PATH=$HOME/.elan/bin:$PATH; R=~/.cache/brep-bench-run; K=kernels/leancad; BIN=.lake/build/bin/brep-bench-leancad
rsync -a --exclude .git --exclude 'kernels/*/' --exclude node_modules ./ $R/; rsync -a --exclude .lake $K/ $R/$K/; install -D $K/$BIN $R/$K/$BIN; cp results/leancad.json $R/before-full.json
cd $R; plan=; if [ $# -gt 0 ]; then plan="--plan plan.json"; python3 - "$@" <<'P'
import glob,json,sys
names=sorted(f[6:-3] for f in glob.glob('cases/*/*.md')); had={c['case'] for c in json.load(open('results/leancad.json'))['cases']}
l=[c for c in names if any(w==c or (w not in names and w in c) for w in sys.argv[1:])]
if not l: sys.exit('no such case')
print(len(l),'cases:',*l[:12]); json.dump({'full':False,'run':{'leancad':l},'draw':l,'removed':[]},open('plan.json','w'))
P
fi
date +%T; set +e; tick "the official run" run.log timeout --foreground 7200 python3 harness/run.py --kernel leancad ${TIMEOUT:+--timeout $TIMEOUT} $plan; echo "exit $?"; date +%T
python3 - <<'P'
import json
o=json.load(open('before-full.json')); n=json.load(open('results/leancad.json'))
print(o['tally'],'->',n['tally'])
O={c['case']:c for c in o['cases']}; N={c['case']:c for c in n['cases']}
for k in N:
    if O.get(k,{}).get('outcome')!=N[k]['outcome']: print(k,O.get(k,{}).get('outcome'),'->',N[k]['outcome'],N[k]['why'][:140])
P
