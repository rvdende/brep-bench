import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.variable_distance_edge

def solid (_ : Unit) : Res Solid := 
  (Solid.block (vec 0 0 0) (vec 10 10 10)).bevelledTo (fun p => p.x == 10 && p.y == 10) (fun | .plane n _ => !n.x.isZero | _ => false)
    fun p => .two (1 + p.z / 5) 2

end Bench.chamfer.variable_distance_edge
