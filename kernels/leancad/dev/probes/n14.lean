import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := hullRailed (); let r := rail ()
  let a := sh.skins[59]!; let k := sh.skins[49]!
  let d := (k.normal 0.5 0.5).unit
  for (x, z) in (#[(9.8682,18.9513),(9.0,17.72),(8.188,16.574),(7.0,14.9)] : Array (Float × Float)) do
    let (u, v) := a.footOut (pt x (-15.4) z) 0.29 0.45
    let p := a.at_ u v; let n := (a.normal u v).unit
    IO.println s!"{repr p} over {(p - k.at_ 0.5 0.5).dot d}"
    for s in (#[-0.1,-0.03,-0.01,-0.001,0.001,0.005,0.01,0.015,0.02,0.025,0.03,0.04,0.1] : Array Float) do
      let q := p + d.smul s
      let (u, v) := a.footOut q u v; let q := a.at_ u v
      IO.println s!"  {s}: {sh.side (q + n.smul 1e-6)} {sh.side (q - n.smul 1e-6)} rail {r.side (q - n.smul 1e-6)}"
