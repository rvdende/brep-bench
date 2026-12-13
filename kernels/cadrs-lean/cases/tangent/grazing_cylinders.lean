import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.grazing_cylinders

def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-15) 0 0) (vec 15 0 0) 5 ∩ Solid.cylinder (vec 0 (-15) 9.99) (vec 0 15 9.99) 5)

end Bench.tangent.grazing_cylinders
