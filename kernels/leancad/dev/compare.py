# compare.py: regression.log against the site's results (outcomes), and file sizes against the smallest of the other kernels
import json,re,os,gzip,glob
B=os.path.abspath(__file__+'/../../../..')+'/'; R={}
for f in glob.glob(B+'results/*.json'):
    d=json.load(open(f)); R[d['kernel']]={c['case']:c for c in d['cases']}
old=R.pop('leancad'); new={}
for l in open('regression.log'):
    m=re.match(r'(\S+/\S+) (pass|refused|WRONG|CRASH|timeout)\s*(.*)',l)
    if m: new[m[1]]=(m[2],m[3][:130])
good=('pass','built')
print('WORSE than the site:',[(k,*new[k]) for k in new if old.get(k,{}).get('outcome') in good and new[k][0]!='pass'])
rows=[]; tot=0
for k in new:
    f='out/'+k.replace('/','_')+'.step'
    if new[k][0]!='pass' or not os.path.exists(f): continue
    z=len(gzip.compress(open(f,'rb').read())); tot+=z
    o=[(x[k]['step']['gzipped'],n,x[k]['step']['faces']) for n,x in R.items() if x.get(k,{}).get('outcome')=='pass' and (x[k].get('step') or {}).get('gzipped')]
    if o: b=min(o); rows.append((z/b[0],k,z,open(f).read().count('ADVANCED_FACE'),b))
rows.sort(reverse=True)
print('all files zipped',tot,'; compared',len(rows),'smallest or equal',sum(r[0]<=1 for r in rows),'within 2x',sum(r[0]<=2 for r in rows),'over 10x',sum(r[0]>10 for r in rows),'more faces',sum(r[3]>r[4][2] for r in rows))
for r in rows[:45]: print(f'{r[0]:.1f}x',*r[1:])
