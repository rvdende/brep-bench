import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.pipe_on_planar_cubic

def solid (_ : Unit) : Res Net.Shape :=
.ok (Net.carried (halves (along (Net.bez #[pt 0 0 0, pt 12 (-16) 0, pt 32 (-16) 0, pt 44 0 0]) (pt 0 0 1))) (Net.round 20))

end Bench.spline.pipe_on_planar_cubic
