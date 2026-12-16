import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.variable_radius_concave_edge

def solid (_ : Unit) : Res Solid :=
  (block (vec 0 0 0) (vec 20 10 4) ∪ block (vec 0 0 0) (vec 6 10 12)).eased (fun p => p.x == 6 && p.z == 4) fun p => 1 + p.y / 5

end Bench.fillet.variable_radius_concave_edge
