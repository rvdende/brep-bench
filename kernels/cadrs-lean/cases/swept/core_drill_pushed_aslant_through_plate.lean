import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.core_drill_pushed_aslant_through_plate

def solid (_ : Unit) : Res Solid :=
  -- A tube slid along its own axis is a longer tube.
  let u := vec (ratio 1 2) 0 (root 3 / 2)
  let rod := fun (r : Surd) => Solid.cylinder (vec 0 0 2 - u.smul 20) (vec 0 0 2 + u.smul 20) r
  .ok (block (vec (-10) (-10) 0) (vec 10 10 4) \ (rod 2.5 \ rod 1.5))

end Bench.swept.core_drill_pushed_aslant_through_plate
