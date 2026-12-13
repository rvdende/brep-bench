import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.lens_of_two_nurbs_balls

def solid (_ : Unit) : Res Net.Shape := .ok (Net.ball (pt (-3) 0 0) 5 ∩ Net.ball (pt 3 0 0) 5)

end Bench.nurbs.lens_of_two_nurbs_balls
