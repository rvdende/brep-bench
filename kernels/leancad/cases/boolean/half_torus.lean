import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.half_torus

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 10 2 ∩ halfSpace (vec (-1) 0 0) 0)

end Bench.boolean.half_torus
