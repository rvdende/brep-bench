import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.equal_cylinders_crossing_a_hair_apart

def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-7) 0 0) (vec 7 0 0) 3.5 ∩ Solid.cylinder (vec 0 (-7) 0.0002) (vec 0 7 0.0002) 3.5)

end Bench.tangent.equal_cylinders_crossing_a_hair_apart
