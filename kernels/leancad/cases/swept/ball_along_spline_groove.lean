import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_along_spline_groove

def solid (_ : Unit) : Res Net.Shape := .ok (splineBlock \ tubed sCurve 3 2)

end Bench.swept.ball_along_spline_groove
