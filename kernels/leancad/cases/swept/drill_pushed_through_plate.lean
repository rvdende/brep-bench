import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drill_pushed_through_plate

def solid (_ : Unit) : Res Solid :=
  do return block (vec 0 (-5) 0) (vec 20 5 4) \
    (← carried (0, 6) [.to (2, 6 + 2 * cotd 59), .to (2, 14), .to (0, 14)] (vec 10 0 0) [.to (vec 10 0 (-20))])

end Bench.swept.drill_pushed_through_plate
