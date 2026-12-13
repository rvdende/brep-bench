import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := hullRailed ()
  let named : Array (String × Shape) := #[("hullOuter", hullOuter), ("under0", underRail 0), ("under.3", underRail 0.3), ("railOutside", railOutside), ("railPlate", railPlate), ("bowWalls", bowWalls), ("aft", aftSpace), ("star", behind starCarrier), ("port", behind portCarrier), ("rail", rail ()), ("pad0", pad 0), ("pad1", pad 1)]
  for i in (#[76] : Array Nat) do
    let a := sh.skins[i]!
    IO.print s!"{i} {repr (a.at_ 0.5 0)} {repr (a.at_ 0.5 1)}:"
    for (n, s) in named do
      for j in [0:s.skins.size] do
        let b := s.skins[j]!
        if (a.at_ 0.3 0.4 - b.at_ 0.3 0.4).len + (a.at_ 0.9 0.2 - b.at_ 0.9 0.2).len < 1e-6 then IO.print s!"  {n}[{j}]"
    IO.println ""
