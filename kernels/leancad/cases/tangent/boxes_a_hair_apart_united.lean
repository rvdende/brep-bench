import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.boxes_a_hair_apart_united

def solid (_ : Unit) : Res Solid :=
.ok (block o (vec 10 6 4) ∪ block (vec (-1e-7) 2e-7 (-1e-5)) (vec 10.000001 5.99999999 4.00000005))

end Bench.tangent.boxes_a_hair_apart_united
