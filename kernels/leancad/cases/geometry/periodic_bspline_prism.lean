import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.periodic_bspline_prism

def solid (_ : Unit) : Res Solid :=
  .ok (extrudePath (0, 10) [.bend (-10, 10) 1 (-10, 0), .bend (-10, -10) 1 (0, -10), .bend (10, -10) 1 (10, 0), .bend (10, 10) 1 (0, 10)] 0 10)

end Bench.geometry.periodic_bspline_prism
