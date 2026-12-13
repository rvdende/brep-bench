import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.straight_bevel_gear_cut_by_its_pinion

def solid (_ : Unit) : Res Net.Shape :=   .ok (bevelCut (pt 0 0 0) 0 0.5 60)

end Bench.swept.straight_bevel_gear_cut_by_its_pinion
