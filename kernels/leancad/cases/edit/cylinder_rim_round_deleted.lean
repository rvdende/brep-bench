import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.cylinder_rim_round_deleted

def solid (_ : Unit) : Res Solid := do (← (drill 0 0 6 0 10).filleted (atHeight 10) 2).edited (without tori)

end Bench.edit.cylinder_rim_round_deleted
