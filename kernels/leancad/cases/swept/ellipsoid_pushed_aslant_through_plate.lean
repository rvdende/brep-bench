import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ellipsoid_pushed_aslant_through_plate

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt (-15) (-15) 0) (pt 15 15 4) \
    (Net.Motion.slide (pt 4 3 12)).steady (Net.ellipsoid { o := pt (-2) (-1.5) (-4) } 3 2 1.5) true)

end Bench.swept.ellipsoid_pushed_aslant_through_plate
