import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady (Net.rod (pt 10 0 (-0.5)) (pt 10 0 0.5) 1))

end Bench.swept.drum_swung_partway_into_ring_sector
