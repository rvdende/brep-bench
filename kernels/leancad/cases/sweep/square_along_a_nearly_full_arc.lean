import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.square_along_a_nearly_full_arc

def solid (_ : Unit) : Res Solid :=
  let (c, s) := degrees 350
  .ok (revolve [(9, -1), (11, -1), (11, 1), (9, 1)] \ (halfSpace (vec 0 1 0) 0 ∩ halfSpace (vec s (-c) 0) 0))

end Bench.sweep.square_along_a_nearly_full_arc
