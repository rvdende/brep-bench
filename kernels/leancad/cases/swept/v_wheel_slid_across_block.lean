import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.v_wheel_slid_across_block

def solid (_ : Unit) : Res Solid :=
  do
    let h := 3 * tand 30
    -- (Drawn with its axis up, and laid down.)
    let groove ← carried (0, -h) [.to (3, -h), .to (6, 0), .to (3, h), .to (0, h)] (vec (-8) 14 0) [.to (vec 28 14 0)]
    return block (vec 0 (-5) 0) (vec 20 5 10) \ (← groove.upright)

end Bench.swept.v_wheel_slid_across_block
