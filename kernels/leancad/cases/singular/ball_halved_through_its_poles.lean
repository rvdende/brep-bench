import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.ball_halved_through_its_poles

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∩ halfSpace (vec (-1) 0 0) 0)

end Bench.singular.ball_halved_through_its_poles
