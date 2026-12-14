import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_pushed_through_plate

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt 0 (-5) 0) (pt 20 5 4) \
    (Net.Motion.slide (pt 0 0 16)).steady (Net.rod (pt 6 0 (-5)) (pt 14 0 (-5)) 2) true)

end Bench.swept.drum_pushed_through_plate
