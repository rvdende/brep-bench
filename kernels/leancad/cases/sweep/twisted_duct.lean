import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.twisted_duct

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.guided #[Net.line (pt 10 0 (-10)) (pt 0 40 (-12)), Net.line (pt (-10) 0 (-10)) (pt (-12) 40 0),
    Net.line (pt (-10) 0 10) (pt 0 40 12), Net.line (pt 10 0 10) (pt 12 40 0)])

end Bench.sweep.twisted_duct
