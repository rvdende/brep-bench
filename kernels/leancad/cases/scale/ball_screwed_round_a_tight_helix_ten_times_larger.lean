import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.scale.ball_screwed_round_a_tight_helix_ten_times_larger

def solid (_ : Unit) : Res Net.Shape := .ok (tightHelix 10 {})

end Bench.scale.ball_screwed_round_a_tight_helix_ten_times_larger
