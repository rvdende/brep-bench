import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.plate_full_round

def solid (_ : Unit) : Res Solid :=
  -- Every point within 3 of the rectangle its ball's centre is left.
  let at_ := [(3, 3), (37, 3), (37, 27), (3, 27)].map fun ((x, y) : P2) => vec x y 3
  .ok (unions (block (vec 3 3 0) (vec 37 27 6) :: at_.map (ball · 3) ++ (sides at_).map fun (p, q) => Solid.cylinder p q 3))

end Bench.fillet.plate_full_round
