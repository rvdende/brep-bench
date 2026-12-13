import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.balls_united_a_million_from_the_origin

def solid (_ : Unit) : Res Solid := .ok (ball (vec 600000 (-800000) 0) 5 ∪ ball (vec 600002 (-799997) 6) 4)

end Bench.scale.balls_united_a_million_from_the_origin
