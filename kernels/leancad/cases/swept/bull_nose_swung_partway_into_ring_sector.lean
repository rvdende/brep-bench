import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bull_nose_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid :=
  swungIn (0, -1 / 2) [.to (0.7, -1 / 2), .arc (0.7, -0.2) true (1, -0.2), .to (1, 1 / 2), .to (0, 1 / 2)]

end Bench.swept.bull_nose_swung_partway_into_ring_sector
