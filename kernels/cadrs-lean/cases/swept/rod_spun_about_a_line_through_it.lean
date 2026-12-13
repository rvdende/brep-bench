import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.rod_spun_about_a_line_through_it

def solid (_ : Unit) : Res Solid := do
  -- Its ends' rims are 25.25 and 9.25 from the origin, squared: they turn along balls.
  let (c, s) := degrees 120
  let bar := Solid.cylinder (vec (-4) 0 0) (vec 6 0 0) 0.5
  let full := fun r2 => prim [(.sphere o r2, false)] (some ((Box.point o).grow 6))
  let rod := (bar ∩ full (ratio 101 4) ∩ halfSpace (vec (-1) 0 0) 0) ∪ (bar ∩ full (ratio 37 4) ∩ halfSpace (vec 1 0 0) 0)
  let fan := fun r2 => (prim [(.sphere o r2, false)] (some ((Box.point o).grow 6)) ∩ prim [(.plane zAxis 0.5, false), (.plane (-zAxis) 0.5, false)] none).sector c s
  return unions [rod, ← rod.turned c s, fan (ratio 101 4), ← (fan (ratio 37 4)).turned (-1) 0]

end Bench.swept.rod_spun_about_a_line_through_it
