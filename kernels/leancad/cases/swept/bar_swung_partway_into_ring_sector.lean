import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bar_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady (Net.box (pt 10 (-0.5) (-0.6)) (pt 11 0.5 0.6)))

end Bench.swept.bar_swung_partway_into_ring_sector
