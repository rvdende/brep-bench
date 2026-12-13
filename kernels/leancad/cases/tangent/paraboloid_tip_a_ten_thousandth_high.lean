import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.paraboloid_tip_a_ten_thousandth_high

def solid (_ : Unit) : Res Solid := .ok (quadric 0 8 0 0 8 ∩ halfSpace zAxis 0.0001)

end Bench.tangent.paraboloid_tip_a_ten_thousandth_high
