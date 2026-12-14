import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.frame_rim_lobe_into_reverse_arc

def solid (_ : Unit) : Res Solid :=
  (extrudePath (5, 0) [.to (30, 0), .arc (30, -5) false (35, -5), .arc (45, -5) true (55, -5), .to (55, 0),
    .arc (60, 0) false (60, 5), .to (75, 5), .arc (75, 10) true (80, 10), .to (80, 35), .arc (75, 35) true (75, 40),
    .to (5, 40), .arc (5, 35) true (0, 35), .to (0, 5), .arc (5, 5) true (5, 0)] 0 10).filleted (atHeight 10) 2

end Bench.fillet.frame_rim_lobe_into_reverse_arc
