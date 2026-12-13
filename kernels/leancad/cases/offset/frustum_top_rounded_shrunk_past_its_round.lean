import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.frustum_top_rounded_shrunk_past_its_round

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 0 1.5).shrunk 2

end Bench.offset.frustum_top_rounded_shrunk_past_its_round
