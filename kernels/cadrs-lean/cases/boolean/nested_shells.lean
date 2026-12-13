import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.nested_shells

def solid (_ : Unit) : Res Solid := .ok <|
  (ball o 10 \ ball (vec 1 0 0) 8) ∪ (ball (vec 1 1 0) 6 \ ball (vec 1 1 1) 4) ∪
    ball (vec 1 (ratio 3 2) (ratio 3 2)) 2

end Bench.boolean.nested_shells
