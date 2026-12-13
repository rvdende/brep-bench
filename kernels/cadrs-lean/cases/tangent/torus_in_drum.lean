import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.torus_in_drum

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 10 3 ∪ drill 0 0 13 (-1) 1)

end Bench.tangent.torus_in_drum
