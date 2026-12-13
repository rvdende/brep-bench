import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.cone_frustum

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 6) 5 2)

end Bench.primitives.cone_frustum
