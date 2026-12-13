import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.square_spire_on_four_guides

def solid (_ : Unit) : Res Net.Shape := .ok (onGuides #[pt 9 9 0, pt 15 15 8, pt 12 12 19, pt 0 0 24])

end Bench.loft.square_spire_on_four_guides
