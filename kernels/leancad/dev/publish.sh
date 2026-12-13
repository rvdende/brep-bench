#!/bin/bash
# publish.sh: when the official run in its own copy has ended well, its results onto the site
R=~/.cache/brep-bench-run; B=$(cd "$(dirname "$0")/../../.." && pwd)
timeout 5400 bash -c "while pgrep -f '^python3 harness/run.py --kernel leancad' >/dev/null; do sleep 5; done" || { echo "the run did not end"; exit 1; }
sleep 5
python3 - <<'P' || exit 1
import json,os,sys
R=os.path.expanduser('~/.cache/brep-bench-run/'); o=json.load(open(R+'before-full.json')); n=json.load(open(R+'results/leancad.json'))
print(o['tally'],'->',n['tally'])
O={c['case']:c for c in o['cases']}
for c in n['cases']:
    a=O.get(c['case'],{}).get('outcome')
    if a!=c['outcome']: print(c['case'],a,'->',c['outcome'],(c.get('why') or '')[:120])
if len(n['cases'])<len(o['cases']): sys.exit('fewer cases than before: not put on the site')
P
mkdir -p ~/.cache/brep-bench-results-before-publish; cp $B/results/leancad.json ~/.cache/brep-bench-results-before-publish/
cp $R/results/leancad.json $B/results/ && cp $R/results/mass/leancad.json $B/results/mass/ && rsync -a --delete $R/results/meshes/leancad/ $B/results/meshes/leancad/
cd $B && timeout 600 python3 harness/site.py | tail -2; date +%T
