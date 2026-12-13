# parts.py NAME…: the boat's parts by themselves, against cadrs's volumes
import os,sys,subprocess,json,time,re
ref={}
for l in open('stages.txt'):
    m=re.match(r'(\w+) .*?volume: ([\d.]+) surface_area: ([\d.]+)',l)
    if m: ref[m[1]]=(float(m[2]),float(m[3]))
B=os.path.abspath(__file__+'/../../../..')+'/'
for n in sys.argv[1:]:
    t=time.time(); p=f'out/part_{n}.step'; subprocess.run(['rm','-f',p])
    try: r=subprocess.run([B+'kernels/leancad/.lake/build/bin/brep-bench-leancad','--part',n,p],capture_output=True,text=True,timeout=250)
    except subprocess.TimeoutExpired: print(n,'timeout'); continue
    t=time.time()-t
    if r.stdout.strip() or r.returncode: print(n,f'{t:.1f}s',(r.stdout+r.stderr)[:260]); continue
    m=json.loads(subprocess.run([B+'harness/mass/target/release/mass',p],capture_output=True,text=True,timeout=200).stdout)
    if m.get('volume') is None: print(n,f'{t:.1f}s',str(m)[:250]); continue
    v,a=ref.get(n,(None,None))
    print(n,f'{t:.1f}s',m['volume'],m['area'],*( [f"dv {m['volume']/v-1:.1e} da {m['area']/a-1:.1e}"] if v else []))
