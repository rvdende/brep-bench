import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.round_cornered_pipe

def solid (_ : Unit) : Res Solid :=
  let quarter := ball o 3 ∩ halfSpace (vec (-1) 0 0) 0 ∩ halfSpace (vec 0 1 0) 0
  .ok (Solid.cylinder (vec (-30) 0 0) o 3 ∪ Solid.cylinder o (vec 0 30 0) 3 ∪ quarter)

end Bench.sweep.round_cornered_pipe
