import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bar_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid :=
  do return ringBlock \ (← (block (vec 10 (-0.5) (-0.6)) (vec 11 0.5 0.6)).turn o (vec 0 0 1) (degrees (-140)) (degrees 30))

end Bench.swept.bar_swung_partway_into_ring_sector
