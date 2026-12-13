import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.paraboloid_tip_on_face

def solid (_ : Unit) : Res Solid := .ok (block (vec (-10) (-10) 0) (vec 10 10 10) ∪ quadric 0 8 0 0 12.5)

end Bench.tangent.paraboloid_tip_on_face
