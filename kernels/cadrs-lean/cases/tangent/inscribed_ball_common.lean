import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.inscribed_ball_common

def solid (_ : Unit) : Res Solid := .ok (cube 10 ∩ ball (vec 5 5 5) 5)

end Bench.tangent.inscribed_ball_common
