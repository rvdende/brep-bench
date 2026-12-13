import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.flat_ring_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := do
  let turned ← revolvePath (9, -0.4) [.to (11, -0.4), .arc (11, 0) true (11, 0.4), .to (9, 0.4), .arc (9, 0) true (9, -0.4)]
  let filled ← revolvePath (0, -0.4) [.to (1, -0.4), .arc (1, 0) true (1, 0.4), .to (0, 0.4)]
  return ringSector \ (← swungTo30 turned filled)

end Bench.swept.flat_ring_swung_partway_into_ring_sector
