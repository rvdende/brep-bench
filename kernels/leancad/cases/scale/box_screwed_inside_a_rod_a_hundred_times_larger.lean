import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.scale.box_screwed_inside_a_rod_a_hundred_times_larger

def solid (_ : Unit) : Res Net.Shape := .ok (tunnel 100 {})

end Bench.scale.box_screwed_inside_a_rod_a_hundred_times_larger
