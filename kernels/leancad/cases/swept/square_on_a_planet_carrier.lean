import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_on_a_planet_carrier

def solid (_ : Unit) : Res Net.Shape :=
  let m : Net.Motion := (Net.Motion.turning (pt 5 0 0) (pt 0 0 1) 0 (-6 * pi)).andThen (Net.Motion.turning (pt 0 0 0) (pt 0 0 1) 0 (2 * pi))
  .ok (m.drawn (Net.box (pt 4 (-1) 0) (pt 6 1 2)) #[] 8)

end Bench.swept.square_on_a_planet_carrier
