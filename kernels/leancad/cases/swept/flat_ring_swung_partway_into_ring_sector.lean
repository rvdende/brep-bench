import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.flat_ring_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady (donut (pt 10 0 0) (pt 0 0 1) 1 0.4))

end Bench.swept.flat_ring_swung_partway_into_ring_sector
