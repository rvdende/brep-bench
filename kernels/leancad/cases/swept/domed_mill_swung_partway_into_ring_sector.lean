import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.domed_mill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := swungIn (0, -0.8) [.arc (0, 1.2) true (1, 1.2 - root 3), .to (1, 3), .to (0, 3)]

end Bench.swept.domed_mill_swung_partway_into_ring_sector
