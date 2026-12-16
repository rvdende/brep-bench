import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.v_bit_engraving_stopped

def solid (_ : Unit) : Res Solid :=
  do return block (vec 0 (-10) (-10)) (vec 30 10 0) \
    (← carried (0, -2) [.to (5, 3), .to (0, 3)] (vec 5 0 0) [.to (vec 20 0 0)])

end Bench.swept.v_bit_engraving_stopped
