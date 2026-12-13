import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bar_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid := do
  let far := ratio 485 4
  let front := prim [(.cyl o zAxis far, false), (.plane (vec (-1) 0 0) (-10), false), (.plane (vec 0 (-1) 0) 0, false), (.plane (vec 0 1 0) 0.5, false),
    (.plane zAxis 0.6, false), (.plane (-zAxis) 0.6, false)] (some ((Box.point (vec 10 0 (-0.6))).join (Box.point (vec 12 0.5 0.6))))
  let (c, s) := degrees 30
  let turned := prim [(.cyl o zAxis far, false), (.plane zAxis 0.6, false), (.plane (-zAxis) 0.6, false)] (some ((Box.point o).grow 12)) \ drill 0 0 10 (-0.6) 0.6
  return ringSector \ ((turned ∩ halfSpace (vec (-s) c 0) 0) ∪ (← front.turned c s))

end Bench.swept.bar_swung_partway_into_ring_sector
