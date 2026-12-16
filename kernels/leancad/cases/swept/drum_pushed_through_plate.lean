import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.drum_pushed_through_plate

def solid (_ : Unit) : Res Solid :=
  do
    -- (Drawn with its axis up, and laid down.)
    let slot ← (← carried (0, 0) (drum 2 8) (vec 0 (-5) 6) [.to (vec 0 11 6)]).placed o (vec 0 (-1) 0) (vec 0 0 1) (vec (-1) 0 0)
    return block (vec (-20) (-5) 0) (vec 0 5 4) \ slot

end Bench.swept.drum_pushed_through_plate
