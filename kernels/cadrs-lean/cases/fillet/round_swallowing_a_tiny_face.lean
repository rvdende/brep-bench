import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.round_swallowing_a_tiny_face

def solid (_ : Unit) : Res Solid := do
  let block := extrude [(0, 0), (10, 0), (10, 9.9999), (9.9999, 10), (0, 10)] 0 5
  return ← (← block.edited (without (facing (vec 1 1 0) 19.9999))).filleted (fun p => p.x = 10 && p.y = 10) 1

end Bench.fillet.round_swallowing_a_tiny_face
