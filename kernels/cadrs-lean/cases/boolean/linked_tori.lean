import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.linked_tori

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 3 (ratio 1 2) ∪ ring (vec 3 0 0) (vec 0 1 0) 3 (ratio 1 2))

end Bench.boolean.linked_tori
