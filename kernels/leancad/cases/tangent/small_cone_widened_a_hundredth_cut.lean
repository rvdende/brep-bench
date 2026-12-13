import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_cone_widened_a_hundredth_cut

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 0.0015) 0.0007575 0 \ frustum o (vec 0 0 0.0015) 0.00075 0)

end Bench.tangent.small_cone_widened_a_hundredth_cut
