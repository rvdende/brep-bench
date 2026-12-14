import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.end_mill_slid_across_block

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt 0 (-5) 0) (pt 20 5 10) \
    (Net.Motion.slide (pt 30 0 0)).steady (Net.rod (pt (-5) 0 7) (pt (-5) 0 15) 2) true)

end Bench.swept.end_mill_slid_across_block
