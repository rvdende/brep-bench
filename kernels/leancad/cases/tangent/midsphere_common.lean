import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.midsphere_common

def solid (_ : Unit) : Res Solid := .ok (block (vec (-5) (-5) (-5)) (vec 5 5 5) ∩ ball o (5 * root 2))

end Bench.tangent.midsphere_common
