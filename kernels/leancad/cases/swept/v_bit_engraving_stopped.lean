import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.v_bit_engraving_stopped

def solid (_ : Unit) : Res Net.Shape :=
  let bit := Net.turned (.along (pt 5 0 0) (pt 0 0 1)) (Net.outline #[(0, -2), (5, 3), (0, 3)])
  .ok (Net.box (pt 0 (-10) (-10)) (pt 30 10 0) \ (Net.Motion.slide (pt 15 0 0)).steady bit)

end Bench.swept.v_bit_engraving_stopped
