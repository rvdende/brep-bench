import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.double_frustum_ridge_round_deleted

def solid (_ : Unit) : Res Solid := do (← doubleFrustum).edited (without tori)

end Bench.edit.double_frustum_ridge_round_deleted
