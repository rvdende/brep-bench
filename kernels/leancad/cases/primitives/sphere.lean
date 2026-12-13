import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.sphere

def solid (_ : Unit) : Res Solid := .ok (ball o 5)

end Bench.primitives.sphere
