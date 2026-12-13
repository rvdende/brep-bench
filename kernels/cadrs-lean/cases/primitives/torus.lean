import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.torus

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 10 2)

end Bench.primitives.torus
