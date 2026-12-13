import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.torus_nearly_horn

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 5 4.99)

end Bench.geometry.torus_nearly_horn
