import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := hullRailed (); let r := rail (); let h := hullOuter
  let a := sh.skins[72]!; let rim := sh.skins[317]!; let fil := sh.skins[451]!
  for x in (#[-4.2, -3.7, -3.2] : Array Float) do
    let start := fun (s : Skin) => Id.run do
      let mut lo := 0.0; let mut hi := 1.0
      let up := (s.at_ 1 1).x > (s.at_ 0 1).x
      for _ in [0:50] do
        let m := (lo + hi) / 2
        if ((s.at_ m 1).x < x) == up then lo := m else hi := m
      return s.at_ lo 1
    let p := start rim; let q := start fil
    let n := (a.normal 0.5 0.5).unit; let n := if n.z < 0 then -n else n
    IO.println s!"x {x} rim foot y {p.y} fillet foot y {q.y} in plane {(p - a.at_ 0.5 0.5).dot n}"
    for t in (#[-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 2.0] : Array Float) do
      let w := p + (q - p).smul t
      let show_ := fun (s : Pt → Float) => Id.run do
        let mut l := ""
        for e in (#[-1e-2,-1e-3,-1e-4,-1e-5,-1e-6,-1e-7,-1e-8,1e-8,1e-7,1e-6,1e-5,1e-4,1e-3,1e-2] : Array Float) do l := l ++ (if s (w + n.smul e) < 0 then "#" else ".")
        return l
      IO.println s!"  {t}: rail {show_ r.side} hull {show_ h.side} all {show_ sh.side}"
