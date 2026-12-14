import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.periodic_bspline_ring

def solid (_ : Unit) : Res Net.Shape := .ok (Net.spun {} (Net.closedSpans 2 #[pt 13 0 3, pt 7 0 3, pt 7 0 (-3), pt 13 0 (-3)]))

end Bench.geometry.periodic_bspline_ring
