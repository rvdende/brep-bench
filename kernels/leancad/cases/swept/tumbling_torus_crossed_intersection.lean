import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_torus_crossed_intersection

def solid (_ : Unit) : Res Net.Shape := .ok (crossed (-1) ∩ crossed 1)

end Bench.swept.tumbling_torus_crossed_intersection
