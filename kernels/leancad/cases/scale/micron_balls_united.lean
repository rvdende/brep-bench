import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.micron_balls_united

def solid (_ : Unit) : Res Solid := .ok (ball o 0.005 ∪ ball (vec 0.002 0.003 0.006) 0.004)

end Bench.scale.micron_balls_united
