import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_screwed_round_a_tight_helix_on_a_tilted_axis

def solid (_ : Unit) : Res Net.Shape := .ok (tightHelix 1 tilted)

end Bench.swept.ball_screwed_round_a_tight_helix_on_a_tilted_axis
