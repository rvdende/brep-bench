import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.crossed_cylinders_a_hair_deep_united

def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-13) 0 0) (vec 13 0 0) 2 ∪ Solid.cylinder (vec 0 (-13) 7.499995) (vec 0 13 7.499995) 5.5)

end Bench.tangent.crossed_cylinders_a_hair_deep_united
