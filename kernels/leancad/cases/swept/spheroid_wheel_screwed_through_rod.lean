import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.spheroid_wheel_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let h := (2 * pi * 4.75 / 30).atan
  .ok (threaded 30 (-90) 330 (Net.ellipsoid (Frame.along (pt 10.5 0 0) (pt 0 h.cos (-h.sin))) 6 6 1.5))

end Bench.swept.spheroid_wheel_screwed_through_rod
