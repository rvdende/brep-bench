import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.ball_in_band

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∪ drill 0 0 5 (-3) 3)

end Bench.tangent.ball_in_band
