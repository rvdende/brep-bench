import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.boss_s_curve

def solid (_ : Unit) : Res Solid :=
  (block (vec (-20) (-20) 0) (vec 20 20 4) ∪ drill 0 0 5 4 8).filleted (fun p => p.x * p.x + p.y * p.y = 25) 2

end Bench.fillet.boss_s_curve
