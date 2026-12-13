import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.key_carried_along_a_spline

def solid (_ : Unit) : Res Net.Shape :=
  let m := Net.Motion.riding (ride sCurve)
  .ok (splineBlock \ m.drawn (Net.box (pt (-1.5) (-0.8) (-1.5)) (pt 1.5 0.8 2.5)) #[] 2)

end Bench.swept.key_carried_along_a_spline
