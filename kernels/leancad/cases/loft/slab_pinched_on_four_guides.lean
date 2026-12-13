import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.slab_pinched_on_four_guides

def solid (_ : Unit) : Res Net.Shape := .ok (onGuides #[pt 12 3.2 0, pt 18 (-2.8) 8, pt 15 0.2 19, pt 3 12.2 24])

end Bench.loft.slab_pinched_on_four_guides
