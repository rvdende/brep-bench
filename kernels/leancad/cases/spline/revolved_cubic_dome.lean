import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.revolved_cubic_dome

def solid (_ : Unit) : Res Net.Shape :=
  -- (Its third side is on the axis.)
  .ok (Net.spun {} #[Net.line (pt 0 0 0) (pt 9 0 0), Net.bez #[pt 9 0 0, pt 12 0 4, pt 9 0 10, pt 0 0 10]])

end Bench.spline.revolved_cubic_dome
