import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.half_torus_outer_rim_round_deleted

def solid (_ : Unit) : Res Solid := do (← halfRing false).edited (without (smallTori 0.5))

end Bench.edit.half_torus_outer_rim_round_deleted
