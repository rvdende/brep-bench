import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.hole_through_post_at_plate_edge

def solid (_ : Unit) : Res Solid :=
  let post := block (vec (-50) (-50) 0) (vec 50 50 20) ∪ drill 45 0 15 0 40
  (post \ drill 45 0 6 (-1) 41).bevelled (fun p => (p.z = 0 || p.z = 40) && (p.x - 45) * (p.x - 45) + p.y * p.y = 36) planes (.two 1.5 1.5)

end Bench.chamfer.hole_through_post_at_plate_edge
