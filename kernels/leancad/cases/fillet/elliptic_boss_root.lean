import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.elliptic_boss_root

def solid (_ : Unit) : Res Solid :=
  let boss := prim [(.tube (vec 0 0 0) (vec 10 0 0) (vec 0 6 0), false), (.plane (vec 0 0 1) 10, false), (.plane (-(vec 0 0 1)) (-2), false)] (some ⟨(-10, -6, 2), (10, 6, 10)⟩)
  (block (vec (-20) (-15) 0) (vec 20 15 4) ∪ boss).filleted (fun p => p.z == 4 && p.x.abs.lt 15 && p.y.abs.lt 10) 2

end Bench.fillet.elliptic_boss_root
