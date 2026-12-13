import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.end_mill_turned_about_a_line_through_its_end

def solid (_ : Unit) : Res Solid := do
  let (c, s) := degrees 120
  return cuts (block (vec (-10) (-10) (-5)) (vec 10 10 0)) [drill 1.5 0 3 (-2) 4, drill (1.5 * c) (1.5 * s) 3 (-2) 4, (drill 0 0 4.5 (-2) 4).sector c s]

end Bench.swept.end_mill_turned_about_a_line_through_its_end
