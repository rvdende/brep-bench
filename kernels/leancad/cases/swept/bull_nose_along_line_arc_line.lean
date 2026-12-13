import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_along_line_arc_line

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt (-10) (-10) (-10)) (pt 40 40 0) \
    milledAlong #[Net.line (pt 0 0 0) (pt 20 0 0), arcOf (pt 20 10 0) 10 (-90) 0, Net.line (pt 30 10 0) (pt 30 30 0)] 2 0.5 (-1.5) 5)

end Bench.swept.bull_nose_along_line_arc_line
