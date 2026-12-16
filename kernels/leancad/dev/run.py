# run.py [-a] PREFIX…: builds nothing; runs the cases whose ids hold one of the words, and grades their STEP
import sys,glob,os,json,tomllib,subprocess,re,time,threading,collections,signal
signal.signal(signal.SIGINT,signal.SIG_DFL)  # Ctrl-C ends it at once, and not after the cases still to come
from concurrent.futures import ThreadPoolExecutor
B=os.path.abspath(__file__+'/../../../..')+'/'; K=B+'kernels/leancad/'; S=os.environ.get('OUT',K+'dev/out/')
os.makedirs(S,exist_ok=True)
ids=re.findall(r'^  \("([^"]+)"',open(K+'registry.lean').read(),re.M)
verbose='-a' in sys.argv; w=[a for a in sys.argv[1:] if a!='-a']
ids=[i for i in ids if not w or any(x in i for x in w)]
def one(c):
    p=S+c.replace('/','_')+'.step'
    if os.path.exists(p): os.remove(p)
    t=time.time()
    try: r=subprocess.run([os.environ.get('BIN',K+'.lake/build/bin/brep-bench-leancad'),c,'/dev/null',p],capture_output=True,text=True,timeout=float(os.environ.get('TIMEOUT',60)))
    except subprocess.TimeoutExpired: return (c,'timeout','')
    t=time.time()-t
    try: a=json.loads(r.stdout)
    except Exception: return (c,'CRASH',(r.stdout+r.stderr)[:200])
    if a['status']!='ok': return (c,'refused',(a['reason']+' '+a.get('at','')).strip(),t)
    h=tomllib.loads(open(B+'cases/'+c+'.md').read().split('+++')[1])
    try: r=subprocess.run([B+'harness/mass/target/release/mass',p],capture_output=True,text=True,timeout=120)
    except subprocess.TimeoutExpired: return(c,'WRONG','mass timeout')
    try: m=json.loads(r.stdout)
    except Exception: return (c,'WRONG','UNREADABLE '+(r.stdout+r.stderr)[:200])
    if m.get('volume') is None: return (c,'WRONG',r.stdout[:250])
    e=[abs(m[k]/h[k]['value']-1) if k in h else 0 for k in('volume','area')]
    return (c,'pass' if max(e)<h.get('tolerance',1e-6) else 'WRONG',f'{e[0]:.1e} {e[1]:.1e}' if max(e)>1e-9 else '',t,'' if max(e)<1e-6 else (m['volume'],h['volume']['value'],m['area'],h['area']['value']))
# On a terminal, a line that says how far it is: the tally so far, and the case that has run the longest.
live=sys.stderr.isatty() and bool(ids); t0=time.time(); now={}; tally=collections.Counter(); screen=threading.Lock(); over=threading.Event()
def told(c):
    now[c]=time.time()
    try: r=one(c); tally[r[1]]+=1; return r
    finally: del now[c]
def clear(): live and print('\r\033[K',end='',file=sys.stderr,flush=True)
def show():
    while not over.wait(.5):
        s=int(time.time()-t0); l=f'{sum(tally.values())}/{len(ids)} {s//60}:{s%60:02}  '+' '.join(f'{k} {n}' for k,n in tally.most_common())
        w=min(now.copy().items(),key=lambda a:a[1],default=None)
        if w: l+=f'  … {w[0]} {time.time()-w[1]:.0f}s'
        with screen: clear(); print(l[:os.get_terminal_size(2).columns-1],end='',file=sys.stderr,flush=True)
if live: threading.Thread(target=show,daemon=True).start()
rs=[]
with ThreadPoolExecutor(6) as x:
    for r in x.map(told,ids):
        rs.append(r)
        if verbose or r[1]!='pass' or r[2] or (len(r)>3 and r[3]>2):
            with screen: clear(); print(*[f'{x:.1f}s' if isinstance(x,float) else x for x in r],flush=True)
over.set()
with screen: clear()
print(collections.Counter(r[1] for r in rs))
