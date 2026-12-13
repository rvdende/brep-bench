import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.hole_waist

def solid (_ : Unit) : Res Solid :=
(block (vec (-10) (-10) 0) (vec 10 10 2) \ drill 0 0 3 (-1) 3).filleted (fun p => p.x * p.x + p.y * p.y = 9) 1

end Bench.fillet.hole_waist
