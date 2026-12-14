import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.square_boss_root_mixed_corners

def solid (_ : Unit) : Res Solid := do
  let boss ← (block (vec 12 7 5) (vec 28 23 15)).filleted (atHeight 10) 3
  let root := fun (p : P3) => p.z = 5 && [p.x - 20, p.y - 15].all fun d => decide ((d * d - 65).sign < 0)
  (block o (vec 40 30 5) ∪ boss).filleted root 2

end Bench.fillet.square_boss_root_mixed_corners
