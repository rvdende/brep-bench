import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bull_nose_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := do
  let mill ← revolvePath (0, -0.5) [.to (0.7, -0.5), .arc (0.7, -0.2) true (1, -0.2), .to (1, 0.5), .to (0, 0.5)]
  let turned ← revolvePath (9.3, -0.5) [.to (10.7, -0.5), .arc (10.7, -0.2) true (11, -0.2), .to (11, 0.5), .to (9, 0.5),
    .to (9, -0.2), .arc (9.3, -0.2) true (9.3, -0.5)]
  return ringSector \ (← swungTo30 turned mill)

end Bench.swept.bull_nose_swung_partway_into_ring_sector
