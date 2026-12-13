import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.spheres_union

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∪ ball (vec 6 0 0) 5)

end Bench.boolean.spheres_union
