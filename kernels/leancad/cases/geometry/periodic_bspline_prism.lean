import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.periodic_bspline_prism

def solid (_ : Unit) : Res Net.Shape :=
.ok (prism (Net.closedSpans 2 #[pt 10 10 0, pt (-10) 10 0, pt (-10) (-10) 0, pt 10 (-10) 0]) (pt 0 0 0) 10)

end Bench.geometry.periodic_bspline_prism
