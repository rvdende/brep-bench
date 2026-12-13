import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.box_screwed_inside_a_tilted_rod

def solid (_ : Unit) : Res Net.Shape := .ok (tunnel 1 tilted)

end Bench.swept.box_screwed_inside_a_tilted_rod
