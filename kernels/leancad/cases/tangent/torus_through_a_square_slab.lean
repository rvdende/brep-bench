import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.torus_through_a_square_slab

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 10 3 ∪ block (vec (-13) (-13) (-1)) (vec 13 13 1))

end Bench.tangent.torus_through_a_square_slab
