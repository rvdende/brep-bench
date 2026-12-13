import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cone_tip_on_a_ball_aslant

def solid (_ : Unit) : Res Solid :=
  let a := vec 1 (-0.3) 6
  .ok (frustum (a.smul (8 * (sqrt 37.09).inv)) o 5 0 ∪ ball (vec 0 0 (-2)) 2)

end Bench.tangent.cone_tip_on_a_ball_aslant
