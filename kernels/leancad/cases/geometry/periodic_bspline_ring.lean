import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.periodic_bspline_ring

def solid (_ : Unit) : Res Solid := 
  let (p, q, r, s) := (((13, 3) : P2), ((7, 3) : P2), ((7, -3) : P2), ((13, -3) : P2))
  revolvePath (10, 3) [.bend q 1 (7, 0), .bend r 1 (10, -3), .bend s 1 (13, 0), .bend p 1 (10, 3)]

end Bench.geometry.periodic_bspline_ring
