import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bull_nose_along_line_arc_line

def solid (_ : Unit) : Res Solid :=
  do return block (vec (-10) (-10) (-10)) (vec 40 40 0) \
    (← carried (0, 0) [.to (1.5, 0), .arc (1.5, 0.5) true (2, 0.5), .to (2, 6.5), .to (0, 6.5)] (vec 0 0 (-1.5))
      [.to (vec 20 0 (-1.5)), .round (20, 10) true (30, 10), .to (vec 30 30 (-1.5))])

end Bench.swept.bull_nose_along_line_arc_line
