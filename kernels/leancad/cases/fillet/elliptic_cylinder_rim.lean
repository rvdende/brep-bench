import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.elliptic_cylinder_rim

def solid (_ : Unit) : Res Solid :=
  (prim [(.tube (vec 0 0 0) (vec 10 0 0) (vec 0 6 0), false), (.plane (vec 0 0 1) 8, false), (.plane (-(vec 0 0 1)) 0, false)] (some ⟨(-10, -6, 0), (10, 6, 8)⟩)).filleted
    (atHeight 8) 2

end Bench.fillet.elliptic_cylinder_rim
