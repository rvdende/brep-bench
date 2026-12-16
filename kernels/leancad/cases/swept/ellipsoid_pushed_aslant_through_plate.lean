import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ellipsoid_pushed_aslant_through_plate

def solid (_ : Unit) : Res Solid :=
  do return block (vec (-15) (-15) 0) (vec 15 15 4) \ (← (prim [(.egg (vec (-2) (-1.5) (-4)) (vec 3 0 0) (vec 0 2 0) (vec 0 0 1.5), false)] none).slid (vec 4 3 12))

end Bench.swept.ellipsoid_pushed_aslant_through_plate
