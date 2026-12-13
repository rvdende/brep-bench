import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.horn_torus

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 5 5)

end Bench.geometry.horn_torus
