import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := hullRailed (); let r := rail (); let hull := hullOuter
  let a := sh.skins[76]!; let b := sh.skins[482]!; let c := sh.skins[431]!
  let n := (a.normal 0.8550 0.5019).unit
  let (p, q) := (a.at_ 0.855066 0.501926, a.at_ 0.855071 0.501930)
  let d := (q - p).unit
  for t in (#[-3e-4,-1e-4,-5e-5,-2e-5,-1e-5,0,1e-5,2e-5,5e-5,7e-5,1e-4,1.5e-4,2e-4,3e-4,1e-3,3e-3] : Array Float) do
    let x := p + d.smul t
    let (u, v) := a.footOut x 0.855 0.5019; let x := a.at_ u v
    -- The depth, along the normal, at which each changes.
    let find := fun (s : Pt → Float) => Id.run do
      let mut l := ""
      for e in (#[-1e-5,-1e-6,-1e-7,-3e-8,-1e-8,-3e-9,-1e-9,1e-9,3e-9,1e-8,3e-8,1e-7,1e-6,1e-5] : Array Float) do l := l ++ (if s (x + n.smul e) < 0 then "#" else ".")
      return l
    let (u, v) := c.footOut x 0.94 1
    IO.println s!"{t*1e6}e-6: rail {find r.side} all {find sh.side} hull {hull.side x}  off 431 {(c.at_ u v - x).len*1e9}e-9 at {u} {v}"
