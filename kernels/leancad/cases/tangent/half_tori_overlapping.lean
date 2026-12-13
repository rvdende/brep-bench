import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.half_tori_overlapping

def solid (_ : Unit) : Res Solid :=
.ok ((ring o zAxis 10 3 ∩ halfSpace (vec 0 0 (-1)) 0) ∪ (ring o zAxis 10 3 ∩ halfSpace (vec (-1) 0 0) 0))

end Bench.tangent.half_tori_overlapping
