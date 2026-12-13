import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_carried_along_a_spline

def solid (_ : Unit) : Res Net.Shape :=
  let a := pt (degF 30).sin 0 (degF 30).cos
  .ok (splineBlock \ (Net.Motion.riding (ride sCurve)).sweep (bullNose (Frame.along (pt 0 0 (-1)) a) 3) 4 3)

end Bench.swept.bull_nose_carried_along_a_spline
