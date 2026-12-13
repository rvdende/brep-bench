import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.box

def solid (_ : Unit) : Res Solid := .ok (block o (vec 10 20 30))

end Bench.primitives.box
