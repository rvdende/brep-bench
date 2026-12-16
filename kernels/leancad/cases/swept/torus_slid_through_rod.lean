import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.torus_slid_through_rod

def solid (_ : Unit) : Res Solid :=
  do
    -- (Drawn with its axis up, and stood on its edge. At each height it is a disc with a hole that it passes over on its way.)
    let groove ← carried (0, -2) [.to (6, -2), .arc (6, 0) true (6, 2), .to (0, 2)] (vec 11.5 (-9) 0) [.to (vec 11.5 29 0)]
    return drill 0 0 5 0 20 \ (← groove.upright)

end Bench.swept.torus_slid_through_rod
