import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.frame_rim_lobe_into_reverse_arc

def solid (_ : Unit) : Res Solid := do
  let core := extrudePath (5, 2) [.to (30, 2), .arc (30, -5) false (37, -5), .arc (45, -5) true (53, -5), .to (53, 0),
    .arc (60, 0) false (60, 7), .to (75, 7), .arc (75, 10) true (78, 10), .to (78, 35), .arc (75, 35) true (75, 38),
    .to (5, 38), .arc (5, 35) true (2, 35), .to (2, 5), .arc (5, 5) true (5, 2)] (-5) 8
  return (← core.grown 2) ∩ halfSpace (-zAxis) 0

end Bench.fillet.frame_rim_lobe_into_reverse_arc
