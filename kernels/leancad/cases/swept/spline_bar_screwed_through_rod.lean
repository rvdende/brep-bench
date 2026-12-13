import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.spline_bar_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape := .ok (splineBar 1)

end Bench.swept.spline_bar_screwed_through_rod
