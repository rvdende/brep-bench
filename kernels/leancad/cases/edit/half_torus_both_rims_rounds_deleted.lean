import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.half_torus_both_rims_rounds_deleted

def solid (_ : Unit) : Res Solid := do (← halfRing true).edited (without (smallTori 0.5))

end Bench.edit.half_torus_both_rims_rounds_deleted
