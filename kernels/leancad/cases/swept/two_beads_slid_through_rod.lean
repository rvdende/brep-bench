import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.two_beads_slid_through_rod

def solid (_ : Unit) : Res Solid :=
  do
    -- (Drawn with their axis up, and stood on edge. At each height each is a disc with a hole that it passes over on its way.)
    let bead := fun (r y : Surd) => carried (0, -r) [.to (6, -r), .arc (6, 0) true (6, r), .to (0, r)] (vec 11.5 (-9) (-y)) [.to (vec 11.5 31 (-y))]
    let groove ← ((← bead 2 0) ∪ (← bead (3 / 2) (3 / 2))).placed o (vec 1 0 0) (vec 0 0 1) (vec 0 (-1) 0)
    return drill 0 0 5 0 20 \ groove

end Bench.swept.two_beads_slid_through_rod
