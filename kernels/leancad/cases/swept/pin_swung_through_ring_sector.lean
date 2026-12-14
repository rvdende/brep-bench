import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.pin_swung_through_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  .ok (ringPart 1 0 60 \ (swing (-140) 140).steady (Net.rod (pt 6 0 0) (pt 11 0 0) 0.5) true)

end Bench.swept.pin_swung_through_ring_sector
