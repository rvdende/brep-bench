import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.peanut_prism

def solid (_ : Unit) : Res Net.Shape :=
  let l := Net.closedSpans 3 (#[(14, 0), (12, 8), (4, 6), (0, -21 / 8), (-4, 6), (-12, 8), (-14, 0), (-12, -8), (-4, -6), (0, 21 / 8), (4, -6), (12, -8)].map fun (x, y) => pt x y 0)
  .ok (Net.prism {} l 10)

end Bench.spline.peanut_prism
