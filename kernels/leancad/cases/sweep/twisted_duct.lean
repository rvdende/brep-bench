import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.twisted_duct

def solid (_ : Unit) : Res Net.Shape :=
  .ok (column #[0, 1] 4 fun i t =>
    (#[pt 10 0 (-10), pt (-10) 0 (-10), pt (-10) 0 10, pt 10 0 10][i]!).mix #[pt 0 40 (-12), pt (-12) 40 0, pt 0 40 12, pt 12 40 0][i]! t)

end Bench.sweep.twisted_duct
