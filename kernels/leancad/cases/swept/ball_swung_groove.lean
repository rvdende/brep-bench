import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_swung_groove

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt (-6) (-6) (-8)) (pt 18 18 0) \ (swing 0 90).steady (Net.ball (pt 12 0 0) 3))

end Bench.swept.ball_swung_groove
