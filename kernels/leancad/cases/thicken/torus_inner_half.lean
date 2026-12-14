import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.torus_inner_half

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨ring o zAxis 6 2, drill 0 0 6 (-3) 3⟩ 1 0

end Bench.thicken.torus_inner_half
