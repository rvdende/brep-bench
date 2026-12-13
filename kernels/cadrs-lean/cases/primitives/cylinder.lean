import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.cylinder

def solid (_ : Unit) : Res Solid := .ok (Solid.cylinder o (vec 0 0 10) 5)

end Bench.primitives.cylinder
