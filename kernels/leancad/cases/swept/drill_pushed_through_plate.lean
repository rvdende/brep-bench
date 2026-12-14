import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drill_pushed_through_plate

def solid (_ : Unit) : Res Net.Shape :=
  let tip := 6 + 2 / (degF 59).tan
  let drill := Net.turned (.along (pt 10 0 0) (pt 0 0 1)) (Net.outline #[(0, 6), (2, tip), (2, 14), (0, 14)])
  .ok (Net.box (pt 0 (-5) 0) (pt 20 5 4) \ (Net.Motion.slide (pt 0 0 (-20))).steady drill true)

end Bench.swept.drill_pushed_through_plate
