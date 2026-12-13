import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.plate_with_holes

def solid (_ : Unit) : Res Solid :=
.ok (cuts (block (vec (-10) (-10) (-1)) (vec 10 10 1)) [drill (-5) 0 3 (-2) 2, drill 5 0 3 (-2) 2])

end Bench.thicken.plate_with_holes
