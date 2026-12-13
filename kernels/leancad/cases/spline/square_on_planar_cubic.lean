import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.square_on_planar_cubic

def solid (_ : Unit) : Res Net.Shape :=
.ok (Net.carried (halves (along (Net.bez #[pt 0 0 0, pt 16 12 0, pt 18 26 0, pt 12 34 0]) (pt 0 0 1))) (Net.sides #[pt 10 10 0, pt (-10) 10 0, pt (-10) (-10) 0, pt 10 (-10) 0]))

end Bench.spline.square_on_planar_cubic
