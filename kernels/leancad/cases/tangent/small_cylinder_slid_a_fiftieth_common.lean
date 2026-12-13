import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_cylinder_slid_a_fiftieth_common

def solid (_ : Unit) : Res Solid := .ok (smallPost 0 0.00075 0 ∩ smallPost 0.000015 0.00075 0)

end Bench.tangent.small_cylinder_slid_a_fiftieth_common
