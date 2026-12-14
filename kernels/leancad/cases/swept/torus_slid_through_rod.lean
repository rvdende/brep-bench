import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.torus_slid_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.rod (pt 0 0 0) (pt 0 0 20) 5 \ (Net.Motion.slide (pt 0 0 38)).steady (donut (pt 11.5 0 (-9)) (pt 0 1 0) 6 2) true)

end Bench.swept.torus_slid_through_rod
