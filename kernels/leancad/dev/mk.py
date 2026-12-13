# mk.py FILE: writes each `@@ cat/name` block as a bench case file, and the registry from all files
import sys,os,glob,re
B=os.path.abspath(__file__+'/../../../..')+'/'; K=B+'kernels/leancad/'
for f in sys.argv[1:]:
    for blk in open(f).read().split('\n@@ ')[1:]:
        head,body=blk.split('\n',1)
        name,_,note=head.partition(' ! ')
        name=name.strip(); snake=name.replace('-','_'); mod='Bench.'+snake.replace('/','.')
        doc=''; body=body.strip('\n')
        m=re.match(r'((?:--[^\n]*\n)+)',body)
        if m: doc=m[1]; body=body[len(m[1]):]
        shape=body.startswith('SHAPE\n'); body=body[6:] if shape else body
        assert os.path.exists(B+'cases/'+name+'.md'),name
        doit=' do' if 'return ' in body or '←' in body else ''
        one='\n' not in body and len(body)<90
        os.makedirs(K+'cases/'+snake.split('/')[0],exist_ok=True)
        mod2='.'.join(x if re.match(r'[A-Za-z_]\w*$',x) and x not in('union','loft') else x for x in mod.split('.'))
        open(K+'cases/'+snake+'.lean','w').write(f"import cases.util\nopen LeanKernel Solid Bench{chr(10)+"open Net (pi Pt Shape Skin Frame Path rolled)"+chr(10)+"open scoped FloatConst" if shape else ""}\n\nnamespace {mod2}\n\n{doc}def solid ({'asked' if 'asked "' in body else '_'} : {'String → Rat → Rat' if 'asked "' in body else 'Unit'}) : Res {'Net.Shape' if shape else 'Solid'} :={doit}"+(' '+body if one else '\n'+body)+f"\n\nend {mod2}\n")
        if note:
            w=K+'workarounds.toml'
            s=open(w).read() if os.path.exists(w) else "# The cases built by working around a feature the kernel lacks, and what that is (SPEC.md, \"A\n# workaround is flagged\").\n"
            s='\n'.join(l for l in s.split('\n') if not l.startswith(f'"{name}"')).rstrip('\n')+f'\n"{name}" = "{note}"\n'
            open(w,'w').write(s)
fs=sorted(os.path.relpath(p,K+'cases')[:-5] for p in glob.glob(K+'cases/*/*.lean'))
real={p[:-3].replace('-','_').split('cases/')[1]:p[:-3].split('cases/')[1] for p in glob.glob(B+'cases/*/*.md')}
free={f for f in fs if 'solid (asked' in open(K+'cases/'+f+'.lean').read()}
nets={f for f in fs if 'Res Net.Shape' in open(K+'cases/'+f+'.lean').read()}
row=lambda f: f'  ("{real[f]}", Bench.{f.replace("/",".")}.solid)'
open(K+'registry.lean','w').write('\n'.join('import cases.'+f.replace('/','.') for f in fs)+"\n\n/-- The cases under their names. -/\ndef registry : List (String × (Unit → LeanKernel.Res LeanKernel.Solid)) := [\n"+',\n'.join(row(f) for f in fs if f not in free|nets)+"]\n\n/-- Those made from numbers given by name, each with the case's own where none is. -/\ndef parameterized : List (String × ((String → Rat → Rat) → LeanKernel.Res LeanKernel.Solid)) := [\n"+',\n'.join(row(f) for f in fs if f in free-nets)+"]\n\n/-- Those bounded by sheets of any kind. -/\ndef shapes : List (String × (Unit → LeanKernel.Res LeanKernel.Net.Shape)) := [\n"+',\n'.join(row(f) for f in fs if f in nets)+']\n')
print(len(fs),'cases')
