import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.v_wheel_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let h := (2 * pi * 4.5 / 30).atan
  let w := 2.5 * (pi / 6).tan
  .ok (threaded 30 (-144) 336 (Net.turned (Frame.along (pt 14 0 0) (pt 0 h.cos (-h.sin))) (Net.outline #[(10, 0), (7.5, w), (7.5, -w)])))

end Bench.swept.v_wheel_screwed_through_rod
