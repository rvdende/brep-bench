import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drum_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid :=
  let (c, s) := degrees 30
  let notch := revolve [(9, -0.5), (11, -0.5), (11, 0.5), (9, 0.5)]
  .ok (cuts ringSector [notch ∩ halfSpace (vec (-s) c 0) 0, drill (10 * c) (10 * s) 1 (-0.5) 0.5])

end Bench.swept.drum_swung_partway_into_ring_sector
