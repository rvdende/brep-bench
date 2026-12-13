import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.hyperboloid

def solid (_ : Unit) : Res Solid := .ok (quadric 16 0 (ratio 4 9) (-6) 6)

end Bench.geometry.hyperboloid
