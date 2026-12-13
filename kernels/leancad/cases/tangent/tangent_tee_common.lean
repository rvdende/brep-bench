import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.tangent_tee_common

def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-15) 0 0) (vec 15 0 0) 5 ∩ Solid.cylinder (vec 0 (-15) 2) (vec 0 15 2) 3)

end Bench.tangent.tangent_tee_common
