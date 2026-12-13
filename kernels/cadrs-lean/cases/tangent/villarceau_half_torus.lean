import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.villarceau_half_torus

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 5 3 ∩ halfSpace (vec (-3) 0 4) 0)

end Bench.tangent.villarceau_half_torus
