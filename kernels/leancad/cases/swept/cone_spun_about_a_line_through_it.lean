import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.cone_spun_about_a_line_through_it

def solid (_ : Unit) : Res Net.Shape := .ok (spunCone 1)

end Bench.swept.cone_spun_about_a_line_through_it
