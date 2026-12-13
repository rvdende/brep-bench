import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.v_bit_engraving_stopped

def solid (_ : Unit) : Res Solid :=
  let bit := fun (x : Surd) => frustum (vec x 0 3) (vec x 0 (-2)) 5 0
  let slid := hull ([5, 20].flatMap fun x => [vec x 0 (-2), vec x 5 3, vec x (-5) 3])
  .ok (cuts (block (vec 0 (-10) (-10)) (vec 30 10 0)) [bit 5, bit 20, slid])

end Bench.swept.v_bit_engraving_stopped
