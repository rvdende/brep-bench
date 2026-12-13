import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.torus_screwed_through_a_tilted_rod

def solid (_ : Unit) : Res Net.Shape := .ok (groundTorus tilted)

end Bench.swept.torus_screwed_through_a_tilted_rod
