# exactness.py: of the cases whose volume or area has a closed form, how far our last STEP files are from it, as the harness measures them
import json,glob,os,re,tomllib,subprocess
from concurrent.futures import ThreadPoolExecutor
B=os.path.abspath(__file__+'/../../../..')+'/'; D=B+'kernels/leancad/dev/'
R={}
for f in glob.glob(B+'results/*.json'):
    d=json.load(open(f)); R[d['kernel']]={c['case']:c for c in d['cases']}
R.pop('leancad')
ok={m[1]:m[2] for l in open(D+'regression.log') if (m:=re.match(r'(\S+/\S+) (pass|refused|WRONG|CRASH|timeout)',l))}
def head(f):
    t=open(f).read().split('+++')
    return tomllib.loads(t[1]) if len(t)>2 else {}
def one(f):
    k=f[len(B+'cases/'):-3]; h=head(f)
    forms=[q for q in('volume','area') if q in h and h[q].get('exact') and not re.search(r'no closed form|no formula|agree to|mean of|quadrature|integral|numeric|computed',h[q]['exact'])]
    if not forms: return None
    if ok.get(k)!='pass': return (k,ok.get(k,'missing'),None,None)
    p=D+'out/'+k.replace('/','_')+'.step'
    try: m=json.loads(subprocess.run([B+'harness/mass/target/release/mass',p],capture_output=True,text=True,timeout=120).stdout)
    except Exception: return (k,'unmeasured',None,None)
    e=max(abs(m[q]/h[q]['value']-1) for q in forms)
    o=[max(abs(c[q]/h[q]['value']-1) for q in forms) for n,x in R.items() if (c:=x.get(k)) and c['outcome']=='pass' and c.get('measured')=='step' and all(c.get(q) for q in forms)]
    return (k,'pass',e,min(o) if o else None)
with ThreadPoolExecutor(8) as x: rows=[r for r in x.map(one,sorted(glob.glob(B+'cases/*/*.md'))) if r]
import collections
print(len(rows),'cases give a closed form;',dict(collections.Counter(r[1] for r in rows)))
p=[r for r in rows if r[1]=='pass']
print('of those that pass, the worse of volume and area is off by:')
for a,b in ((0,1e-13),(1e-13,1e-11),(1e-11,1e-9),(1e-9,1e-7),(1e-7,1)): print(f'  {a:.0e} to {b:.0e}:',sum(a<=r[2]<b for r in p))
w=sorted((r for r in p if r[2]>1e-11),key=lambda r:-r[2])
print('not exact (over 1e-11):',len(w),'; of those another kernel is exact on:',sum(1 for r in w if r[3] is not None and r[3]<1e-11))
json.dump(w,open(D+'inexact.json','w'))
for r in w[:int(os.environ.get('N','30'))]: print(f'  {r[2]:.1e}  {r[0]}  best other: '+(f'{r[3]:.1e}' if r[3] is not None else '-'))
c=collections.Counter(r[0].split('/')[0] for r in w); print(c)
