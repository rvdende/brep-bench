import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drill_pushed_through_plate

-- What slides along its own axis passes through the cylinder of its widest circle.
def solid (_ : Unit) : Res Solid := .ok (block (vec 0 (-5) 0) (vec 20 5 4) \ drill 10 0 2 (-10) 14)

end Bench.swept.drill_pushed_through_plate
