import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.cylinder_both_rims_rounds_deleted

def solid (_ : Unit) : Res Solid := do (← puck 2 2).edited (without tori)

end Bench.edit.cylinder_both_rims_rounds_deleted
