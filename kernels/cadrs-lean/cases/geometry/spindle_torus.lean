import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.spindle_torus

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 3 5)

end Bench.geometry.spindle_torus
