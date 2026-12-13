import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.tori_common

def solid (_ : Unit) : Res Solid := .ok (ring (vec 0 0 (-1)) zAxis 5 2 ∩ ring (vec 0 0 1) zAxis 5 2)

end Bench.boolean.tori_common
