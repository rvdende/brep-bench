import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.variable_radius_obtuse_edge

def solid (_ : Unit) : Res Solid :=
  let h := 3 * root 3
  (extrude [(6, 0), (3, h), (-3, h), (-6, 0), (-3, -h), (3, -h)] 0 10).eased (fun p => p.x == 6) fun p => 1 + 3 * p.z / 10

end Bench.fillet.variable_radius_obtuse_edge
