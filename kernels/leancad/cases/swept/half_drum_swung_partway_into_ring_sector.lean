import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.half_drum_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  let half := Net.rod (pt 10 0 (-0.5)) (pt 10 0 0.5) 1 ∩ Net.halfSpace (pt 10 0 0) (pt 0 1 0) 5
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady half)

end Bench.swept.half_drum_swung_partway_into_ring_sector
