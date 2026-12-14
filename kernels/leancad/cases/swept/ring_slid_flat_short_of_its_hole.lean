import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ring_slid_flat_short_of_its_hole

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((Net.Motion.slide (pt 6 0 0)).steady (donut (pt 0 0 0) (pt 0 0 1) 6 2))

end Bench.swept.ring_slid_flat_short_of_its_hole
