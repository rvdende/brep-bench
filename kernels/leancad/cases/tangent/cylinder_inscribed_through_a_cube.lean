import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cylinder_inscribed_through_a_cube

def solid (_ : Unit) : Res Solid :=
.ok (block (vec (-5) (-5) (-5)) (vec 5 5 5) ∪ Solid.cylinder (vec (-10) 0 0) (vec 10 0 0) 5)

end Bench.tangent.cylinder_inscribed_through_a_cube
