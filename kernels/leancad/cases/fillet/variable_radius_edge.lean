import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.variable_radius_edge

def solid (_ : Unit) : Res Solid := (block (vec 0 0 0) (vec 10 10 10)).eased (fun p => p.x == 10 && p.y == 10) fun p => 1 + p.z / 10

end Bench.fillet.variable_radius_edge
