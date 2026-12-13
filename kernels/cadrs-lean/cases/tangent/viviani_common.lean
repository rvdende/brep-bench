import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.viviani_common

def solid (_ : Unit) : Res Solid := .ok (ball o 10 ∩ drill 5 0 5 (-12) 12)

end Bench.tangent.viviani_common
