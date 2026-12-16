import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.elliptic_cylinder_rim

def solid (_ : Unit) : Res Solid :=
  ((prim [(.tube (vec 0 0 0) (vec 10 0 0) (vec 0 6 0), false), (.plane (vec 0 0 1) 8, false), (.plane (-(vec 0 0 1)) 0, false)] (some ⟨(-10, -6, 0), (10, 6, 8)⟩)).bevelled
    (atHeight 8) (fun _ => false) (.two 2 2))

end Bench.chamfer.elliptic_cylinder_rim
