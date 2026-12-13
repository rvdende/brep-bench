import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bar_plunged_aslant_into_plate

def solid (_ : Unit) : Res Solid :=
  let bar := [6, 14].flatMap fun x => [vec x 0 (-7), vec x 1 (-6), vec x 0 (-5), vec x (-1) (-6)]
  .ok (block (vec 0 (-5) 0) (vec 20 5 4) \ slidHull bar (vec 2.4 0 (8 * sqrt 0.91)))

end Bench.swept.bar_plunged_aslant_into_plate
