import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.conic_edge

def solid (_ : Unit) : Res Solid :=
  (Solid.block (vec 0 0 0) (vec 20 10 10)).blended (fun p => p.x == 20 && p.z == 10) (fun _ => false) (.two 3 3) 1

end Bench.fillet.conic_edge
