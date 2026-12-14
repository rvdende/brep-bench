import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.notched_cube_inside_corner

def solid (_ : Unit) : Res Solid :=
  let inside := fun (p : P3) => ([p.x, p.y, p.z].filter (· = 10)).length ≥ 2
  (cube 20 \ block (vec 10 10 10) (vec 21 21 21)).filleted inside 3

end Bench.fillet.notched_cube_inside_corner
