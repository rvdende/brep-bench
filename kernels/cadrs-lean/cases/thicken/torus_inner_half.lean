import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.torus_inner_half

def solid (_ : Unit) : Res Solid := .ok ((ring o zAxis 6 3 \ ring o zAxis 6 2) ∩ drill 0 0 6 (-5) 5)

end Bench.thicken.torus_inner_half
