import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.balls_united_tens_of_metres_across

def solid (_ : Unit) : Res Solid := .ok (ball o 50000 ∪ ball (vec 20000 30000 60000) 40000)

end Bench.scale.balls_united_tens_of_metres_across
