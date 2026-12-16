import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.end_mill_turned_about_a_line_through_its_end

def solid (_ : Unit) : Res Solid :=
  do return block (vec (-10) (-10) (-5)) (vec 10 10 0) \
    (← carried (0, 0) (drum 3 6) (vec (3 / 2) 0 (-2)) [.round (0, 0) true (3 / 2 * cosd 120, 3 / 2 * sind 120)])

end Bench.swept.end_mill_turned_about_a_line_through_its_end
