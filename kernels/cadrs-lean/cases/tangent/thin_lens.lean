import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.thin_lens

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∩ ball (vec 9.999999 0 0) 5)

end Bench.tangent.thin_lens
