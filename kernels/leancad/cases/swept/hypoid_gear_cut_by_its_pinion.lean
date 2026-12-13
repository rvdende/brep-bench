import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.hypoid_gear_cut_by_its_pinion

def solid (_ : Unit) : Res Net.Shape :=   .ok (bevelCut (pt 0 12 0) (24 / (75 - 5 * (5 : Float).sqrt)).asin (7 / 15) 70)

end Bench.swept.hypoid_gear_cut_by_its_pinion
