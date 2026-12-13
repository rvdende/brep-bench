import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.wide_cone_tip_on_a_block_aslant

def solid (_ : Unit) : Res Solid :=
  let a := vec 1 0.3 3
  .ok (block (vec (-10) (-10) (-4)) (vec 10 10 0) ∪ frustum (a.smul (3 * (sqrt 10.09).inv)) o 3 0)

end Bench.tangent.wide_cone_tip_on_a_block_aslant
