import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.domed_mill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := do
  let z := 1.2 - root 3
  let mill ← revolvePath (0, -0.8) [.arc (0, 1.2) true (1, z), .to (1, 3), .to (0, 3)]
  return ringSector \ (← swungTo30 (← revolvePath (9, z) [.arc (10, 1.2) true (11, z), .to (11, 3), .to (9, 3)]) mill)

end Bench.swept.domed_mill_swung_partway_into_ring_sector
