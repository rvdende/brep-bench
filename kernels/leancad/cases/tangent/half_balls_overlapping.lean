import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.half_balls_overlapping

def solid (_ : Unit) : Res Solid := .ok ((ball o 5 ∩ halfSpace (vec 0 0 (-1)) 0) ∪ (ball o 5 ∩ halfSpace (vec (-1) 0 0) 0))

end Bench.tangent.half_balls_overlapping
