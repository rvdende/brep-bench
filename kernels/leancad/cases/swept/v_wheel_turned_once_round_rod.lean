import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.v_wheel_turned_once_round_rod

def solid (_ : Unit) : Res Net.Shape :=
  let w := 2.5 * (pi / 6).tan
  let m := Net.Motion.turning (pt 0 0 0) (pt 0 0 1) 0 (2 * pi)
  .ok (Net.rod (pt 0 0 0) (pt 0 0 20) 5 \ m.steady (Net.turned (Frame.along (pt 14 0 10) (pt 0 (degF 20).sin (degF 20).cos)) (Net.outline #[(10, 0), (7.5, w), (7.5, -w)])) true 3)

end Bench.swept.v_wheel_turned_once_round_rod
