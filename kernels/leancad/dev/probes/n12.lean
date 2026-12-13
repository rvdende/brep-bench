import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let hull := hullOuter; let r := rail ()
  let u0 := underRail 0; let u3 := underRail 0.3
  let sh := hullRailed ()
  let a := sh.skins[59]!; let k := sh.skins[49]!
  IO.println s!"u0 {u0.skins.size} u3 {u3.skins.size}"
  for (x, z) in (#[(9.0,17.6),(9.5,18.35),(9.75,18.7),(9.87,18.9),(9.95,19.0),(10.05,19.15),(10.2,19.3),(11,20.5)] : Array (Float × Float)) do
    let (u, v) := a.footOut (pt x (-15.4) z) 0.29 0.45
    let p := a.at_ u v; let n := (a.normal u v).unit
    let m := (k.normal 0.5 0.5).unit
    -- How far the hull is in from the face, and what each says just within it.
    let mut depth := 0.0
    for i in [0:400] do
      if hull.side (p - n.smul (0.005 * (i.real - 100))) < 0 then depth := 0.005 * (i.real - 100); break
    let q := p - n.smul 1e-5
    IO.println s!"{repr p} n {repr n} hull in by {depth} over 49 by {(p - k.at_ 0.5 0.5).dot m} hull {hull.side q} u0 {u0.side q} u3 {u3.side q} rail {r.side q} all {sh.side q}"
