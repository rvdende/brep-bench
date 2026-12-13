import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.tilted_box_pushed_aslant_through_plate

def solid (_ : Unit) : Res Solid :=
  let e := fun (x y z a : Surd) => (vec x y z).smul (a / 3)
  let box := [-1, 1].flatMap fun a => [-1, 1].flatMap fun b => [-1, 1].map fun c =>
    vec (-2) (-1) (-8) + e 2 1 2 (2 * a) + e (-2) 2 1 (ratio 3 2 * b) + e 1 2 (-2) c
  .ok (block (vec (-15) (-15) 0) (vec 15 15 4) \ slidHull box (vec 4 2 18))

end Bench.swept.tilted_box_pushed_aslant_through_plate
