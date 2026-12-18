#!/bin/bash
# whole.sh BEFORE: the whole bench on the present binary; outcomes against the log BEFORE, file sizes against the others
cd "$(dirname "$0")"; nice -n 5 python3 run.py -a > regression.log; tail -1 regression.log; python3 compare.py
echo; echo "against $1:"; P="^\S+/\S+ (pass|refused|WRONG|CRASH|timeout)"; diff <(grep -oE "$P" $1 | sort) <(grep -oE "$P" regression.log | sort); grep "WRONG\|CRASH" regression.log | cut -c1-220
# seconds in all, of those that pass in both
python3 - $1 <<'P'
import re,sys
def t(f): return {m[1]:float(m[2]) for l in open(f) if (m:=re.match(r'(\S+/\S+) pass.* ([\d.]+)s\s*$',l))}
a,b=t(sys.argv[1]),t('regression.log'); k=a.keys()&b.keys(); print('seconds',round(sum(a[x] for x in k)),'->',round(sum(b[x] for x in k)),'of',len(k))
print('slower:',sorted(((round(b[x]-a[x],1),x) for x in k),reverse=True)[:6]); print('faster:',sorted((round(b[x]-a[x],1),x) for x in k)[:8])
P
