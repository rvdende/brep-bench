import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.rounded_frustum_shrunk_to_a_stub

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 1.5 1.5).shrunk 2.5

end Bench.offset.rounded_frustum_shrunk_to_a_stub
