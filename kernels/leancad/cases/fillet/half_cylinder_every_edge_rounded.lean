import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.half_cylinder_every_edge_rounded

def solid (_ : Unit) : Res Solid :=
  (drill 0 0 5 0 10 ∩ halfSpace (vec 0 (-1) 0) 0).opened 1

end Bench.fillet.half_cylinder_every_edge_rounded
