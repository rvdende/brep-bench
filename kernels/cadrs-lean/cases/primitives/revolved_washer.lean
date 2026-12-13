import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.revolved_washer

def solid (_ : Unit) : Res Solid := .ok (revolve washerOutline)

end Bench.primitives.revolved_washer
