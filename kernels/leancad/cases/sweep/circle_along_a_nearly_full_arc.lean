import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.circle_along_a_nearly_full_arc

def solid (_ : Unit) : Res Solid :=
  let (c, s) := degrees 350
  .ok (ring o zAxis 10 2 \ (halfSpace (vec 0 1 0) 0 ∩ halfSpace (vec s (-c) 0) 0))

end Bench.sweep.circle_along_a_nearly_full_arc
