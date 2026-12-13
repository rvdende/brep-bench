import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.rounded_frustum_shrunk_past_its_rounds

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 1.5 1.5).shrunk 2

end Bench.offset.rounded_frustum_shrunk_past_its_rounds
