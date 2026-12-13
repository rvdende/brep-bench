import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_cube_raised_a_hundredth_united

def solid (_ : Unit) : Res Solid := .ok (smallCube 0 ∪ smallCube 0.000015)

end Bench.tangent.small_cube_raised_a_hundredth_united
