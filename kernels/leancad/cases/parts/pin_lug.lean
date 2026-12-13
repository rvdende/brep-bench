import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.pin_lug

def solid (_ : Unit) : Res Solid :=
.ok (block (vec 0 (-5) 0) (vec 80 5 40) \ Solid.cylinder (vec 60 (-6) 20) (vec 60 6 20) 8)

end Bench.parts.pin_lug
