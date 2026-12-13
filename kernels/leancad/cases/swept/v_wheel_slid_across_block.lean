import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.v_wheel_slid_across_block

def solid (_ : Unit) : Res Solid :=
  let t := root 3
  -- (From the rim's lowest point at z = 8, its flanks 30° from upright.)
  let cutter := [vec (-1) 0 8, vec (-1) (-3 / t) 11, vec (-1) (3 / t) 11]
  .ok (block (vec 0 (-5) 0) (vec 20 5 10) \ slidHull cutter (vec 22 0 0))

end Bench.swept.v_wheel_slid_across_block
