import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.nurbs_cylinder_rim

def solid (_ : Unit) : Res Solid := do
  let w : Surd := root 2 / 2
  let legs ← Leg.conics ((5, 0), 1)
    [((5, 5), w), ((0, 5), 1), ((-5, 5), w), ((-5, 0), 1), ((-5, -5), w), ((0, -5), 1), ((5, -5), w), ((5, 0), 1)]
  (extrudePath (5, 0) legs 0 10).filleted (atHeight 10) 1

end Bench.fillet.nurbs_cylinder_rim
