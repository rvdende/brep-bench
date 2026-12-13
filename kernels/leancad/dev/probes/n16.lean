import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := rail ()
  -- rail[30] = 87, and those that touch here
  let off := 87 - 30
  let k := sh.skins[87 - off]!; let w := sh.skins[137 - off]!; let a := sh.skins[250 - off]!; let b := sh.skins[306 - off]!
  for z in (#[21.16,21.163,21.1640,21.1645,21.1647,21.1649,21.1652,21.1655,21.1657,21.166,21.168,21.175] : Array Float) do
    match onBoth k w #[0.34792, 0.4999, 0.2458, 0.4445] (pt 10.2657 (-15.21962) z) (pt 0 0 1) 1 1e-11 with
    | none => IO.println s!"{z}: none"
    | some x =>
      let p := k.at_ x[0]! x[1]!
      let say := fun (s : Skin) (u v : Float) => let (u, v) := s.footOut p u v; let q := s.at_ u v; s!"({u} {v}) {(p - q).dot (s.normal u v).unit * 1e9}e-9"
      IO.println s!"{repr p.z}: on 250 {say a 0.0475 0.001}  on 306 {say b 0.0332 0.001}"
