import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.circle_along_arc

def solid (_ : Unit) : Res Solid := .ok ((ring o zAxis 10 2).sector 0 1)

end Bench.sweep.circle_along_arc
