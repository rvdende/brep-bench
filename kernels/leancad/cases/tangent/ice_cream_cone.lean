import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.ice_cream_cone

def solid (_ : Unit) : Res Solid := .ok (ball o 15 ∪ frustum (vec 0 0 (-9)) (vec 0 0 (-25)) 12 0)

end Bench.tangent.ice_cream_cone
