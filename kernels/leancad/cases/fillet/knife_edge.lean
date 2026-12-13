import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.knife_edge

def solid (_ : Unit) : Res Solid :=
  (extrude [(0, 0), (10, 0), (10, 10 * tanDeg 5)] 0 6).filleted (fun p => p.x = 0 && p.y = 0) 0.1

end Bench.fillet.knife_edge
