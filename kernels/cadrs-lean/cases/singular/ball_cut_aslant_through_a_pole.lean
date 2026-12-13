import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.ball_cut_aslant_through_a_pole

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∩ halfSpace (vec 1 0 1) 5)

end Bench.singular.ball_cut_aslant_through_a_pole
