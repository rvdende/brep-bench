import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.scale.cone_spun_about_a_line_through_it_ten_times_larger

def solid (_ : Unit) : Res Net.Shape := .ok (spunCone 10)

end Bench.scale.cone_spun_about_a_line_through_it_ten_times_larger
