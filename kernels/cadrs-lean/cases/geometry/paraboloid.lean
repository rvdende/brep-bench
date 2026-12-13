import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.paraboloid

def solid (_ : Unit) : Res Solid := .ok (quadric 0 8 0 0 8)

end Bench.geometry.paraboloid
