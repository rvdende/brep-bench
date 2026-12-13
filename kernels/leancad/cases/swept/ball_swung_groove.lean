import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ball_swung_groove

def solid (_ : Unit) : Res Solid :=
  let tube := (ring o zAxis 12 3).sector 0 1
  .ok (cuts (block (vec (-6) (-6) (-8)) (vec 18 18 0)) [tube, ball (vec 12 0 0) 3, ball (vec 0 12 0) 3])

end Bench.swept.ball_swung_groove
