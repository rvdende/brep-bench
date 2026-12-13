import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.spherical_cap

def solid (_ : Unit) : Res Solid := .ok ((ball o 12 \ ball o 10) ∩ prim [(.cone o zAxis (ratio 16 9), false)] none)

end Bench.thicken.spherical_cap
