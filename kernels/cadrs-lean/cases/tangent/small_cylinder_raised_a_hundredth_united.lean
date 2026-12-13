import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_cylinder_raised_a_hundredth_united

def solid (_ : Unit) : Res Solid := .ok (smallPost 0 0.00075 0 ∪ smallPost 0 0.00075 0.000015)

end Bench.tangent.small_cylinder_raised_a_hundredth_united
