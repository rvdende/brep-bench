import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.pipe_on_twisted_cubic

def solid (_ : Unit) : Res Net.Shape :=
.ok (Net.carried (halves (along (Net.bez #[pt 0 0 0, pt 12 16 0, pt 26 8 0, pt 24 0 16]) (pt 0.3 (-0.2) 1))) (Net.round 8))

end Bench.spline.pipe_on_twisted_cubic
