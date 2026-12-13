import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.cone_frustum

def solid (_ : Unit) : Res Solid := .ok (revolve [(6, 0), (3, 4), (3.8, 4.6), (6.8, 0.6)])

end Bench.thicken.cone_frustum
