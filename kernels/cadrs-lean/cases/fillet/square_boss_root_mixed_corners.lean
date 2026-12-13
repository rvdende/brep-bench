import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.square_boss_root_mixed_corners

def solid (_ : Unit) : Res Solid := do
  let boss ← (block (vec 12 7 0) (vec 28 23 15)).filleted (fun p => (p.x = 12 || p.x = 28) && (p.y = 7 || p.y = 23)) 3
  return ← (block o (vec 40 30 5) ∪ boss).filled 2

end Bench.fillet.square_boss_root_mixed_corners
