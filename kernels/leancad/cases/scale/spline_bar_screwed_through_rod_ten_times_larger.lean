import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.scale.spline_bar_screwed_through_rod_ten_times_larger

def solid (_ : Unit) : Res Net.Shape := .ok (splineBar 10)

end Bench.scale.spline_bar_screwed_through_rod_ten_times_larger
