import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := rail ()
  let b := sh.skins[150]!
  for t in (#[0.3,0.49,0.499,0.4999,0.49999,0.499999,0.5,0.500001,0.50001,0.5001,0.501,0.7] : Array Float) do
    let d := b.at_ t 0 - b.at_ 0.5 0
    let (x,y) := b.rates t 0.01
    let n := (b.normal t 0.01).unit
    let p := b.at_ t 0
    IO.println s!"{t} along/(t-.5) {d.len/(t-0.5)} rates {x.len} {y.len} n {repr n}"
    for e in (#[1e-9,1e-8,1e-7,1e-6,1e-5,1e-4] : Array Float) do
      IO.print s!"  {e*1e9}: {sh.side (p + n.smul e)} {sh.side (p - n.smul e)}"
    IO.println ""
