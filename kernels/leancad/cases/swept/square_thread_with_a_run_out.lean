import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_thread_with_a_run_out

-- The bar's faces where the screw stops are on those of what its slide out draws.
def solid (_ : Unit) : Res Net.Shape :=
  .ok (threaded 6 (-90) 900 (Net.box (pt 4 (-8) (-1)) (pt 12 8 1)) \ Net.box (pt (-15) (-8) 14) (pt (-4) 8 16))

end Bench.swept.square_thread_with_a_run_out
