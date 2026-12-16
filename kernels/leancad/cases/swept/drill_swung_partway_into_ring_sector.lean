import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := swungIn (0, -0.8) [.to (1, -0.8 + cotd 59), .to (1, 3), .to (0, 3)]

end Bench.swept.drill_swung_partway_into_ring_sector
