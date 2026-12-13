import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cone_tip_on_face

def solid (_ : Unit) : Res Solid := .ok (block (vec (-10) (-10) 0) (vec 10 10 10) ∪ frustum (vec 0 0 15) o 5 0)

end Bench.tangent.cone_tip_on_face
