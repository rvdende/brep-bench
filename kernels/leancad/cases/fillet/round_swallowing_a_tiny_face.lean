import cases.util
import LeanKernel.Round
open LeanKernel Solid Bench

namespace Bench.fillet.round_swallowing_a_tiny_face

def solid (_ : Unit) : Res Solid :=
  let block := extrude [(0, 0), (10, 0), (10, 9.9999), (9.9999, 10), (0, 10)] 0 5
  block.rounded fun p => if p.x = 10 && p.y = 9.9999 || p.x = 9.9999 && p.y = 10 then some 1 else none

end Bench.fillet.round_swallowing_a_tiny_face
