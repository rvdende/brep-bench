import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.rectangle

def solid (_ : Unit) : Res Solid := .ok (block o (vec 10 8 2))

end Bench.thicken.rectangle
