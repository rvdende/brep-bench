import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := do
  let h := (tanDeg 59).inv
  let section_ : List P2 := [(0, -0.8), (1, -0.8 + h), (1, 3), (-1, 3), (-1, -0.8 + h)]
  let mill := revolve [(0, -0.8), (1, -0.8 + h), (1, 3), (0, 3)]
  return ringSector \ (← swungTo30 (revolve (section_.map fun (x, z) => (10 + x, z))) mill)

end Bench.swept.drill_swung_partway_into_ring_sector
