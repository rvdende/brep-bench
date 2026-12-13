import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.cone_grown

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 4) 3 0).grown 1

end Bench.offset.cone_grown
