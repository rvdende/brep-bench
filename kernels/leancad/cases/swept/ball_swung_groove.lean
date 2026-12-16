import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ball_swung_groove

def solid (_ : Unit) : Res Solid :=
  do return block (vec (-6) (-6) (-8)) (vec 18 18 0) \
    (← carried (0, -3) [.arc (0, 0) true (0, 3)] (vec 12 0 0) [.round (0, 0) true (0, 12)])

end Bench.swept.ball_swung_groove
