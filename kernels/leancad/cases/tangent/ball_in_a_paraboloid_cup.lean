import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.ball_in_a_paraboloid_cup

def solid (_ : Unit) : Res Solid := .ok (quadric 0 10 0 0 5 ∪ ball (vec 0 0 5) 5)

end Bench.tangent.ball_in_a_paraboloid_cup
