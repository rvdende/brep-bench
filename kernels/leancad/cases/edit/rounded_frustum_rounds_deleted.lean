import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.rounded_frustum_rounds_deleted

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 1.5 1.5).edited (without tori)

end Bench.edit.rounded_frustum_rounds_deleted
