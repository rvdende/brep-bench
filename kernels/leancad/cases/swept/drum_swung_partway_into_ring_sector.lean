import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drum_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := swungIn (0, -1 / 2) [.to (1, -1 / 2), .to (1, 1 / 2), .to (0, 1 / 2)]

end Bench.swept.drum_swung_partway_into_ring_sector
