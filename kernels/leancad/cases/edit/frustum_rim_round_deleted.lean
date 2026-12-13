import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.frustum_rim_round_deleted

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 0 1).edited (without tori)

end Bench.edit.frustum_rim_round_deleted
