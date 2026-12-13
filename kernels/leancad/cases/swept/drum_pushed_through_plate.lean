import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drum_pushed_through_plate

-- A drum on its side slid upright: it at each end, and the block between.
def solid (_ : Unit) : Res Solid :=
.ok (cuts (block (vec 0 (-5) 0) (vec 20 5 4)) [block (vec 6 (-2) (-5)) (vec 14 2 11),
  Solid.cylinder (vec 6 0 (-5)) (vec 14 0 (-5)) 2, Solid.cylinder (vec 6 0 11) (vec 14 0 11) 2])

end Bench.swept.drum_pushed_through_plate
