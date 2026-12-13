import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.wedge_a_millionth_steep

def solid (_ : Unit) : Res Solid := .ok (block (vec (-5) (-5) (-10)) (vec 5 5 0) ∩ halfSpace (vec 0 1e-6 (-1)) 0)

end Bench.tangent.wedge_a_millionth_steep
