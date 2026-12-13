import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ellipsoid_pushed_aslant_through_plate

def solid (_ : Unit) : Res Solid := do
  -- In the numbers that make the ellipsoid a ball of radius 1 its outline is the circle square to the push.
  let d := vec 4 3 12
  let d' := vec (ratio 4 3) (ratio 3 2) 8
  let .circle _ _ u w _ ← Curve.mkCircle o d' 1 | throw "no circle"
  -- (Back, and laid square to the push.)
  let back := fun (p : P3) => let q := vec (3 * p.x) (2 * p.y) (1.5 * p.z); q - d.smul (q.dot d / d.dot d)
  return block (vec (-15) (-15) 0) (vec 15 15 4) \ prim [(.tube (vec (-2) (-1.5) (-4)) (back u) (back w), false)] (some ((Box.point o).grow 20))

end Bench.swept.ellipsoid_pushed_aslant_through_plate
