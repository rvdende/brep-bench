import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_swung_across_its_own_center_line

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((swing 0 120).steady (Net.ball (pt 1 0 0) 2))

end Bench.swept.ball_swung_across_its_own_center_line
