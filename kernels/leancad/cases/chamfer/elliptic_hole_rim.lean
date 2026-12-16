import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.elliptic_hole_rim

def solid (_ : Unit) : Res Solid :=
  let plate := block (vec (-15) (-10) 0) (vec 15 10 4) \ prim [(.tube (vec 0 0 0) (vec 6 0 0) (vec 0 3 0), false), (.plane (vec 0 0 1) 5, false), (.plane (-(vec 0 0 1)) 1, false)]
    (some ⟨(-6, -3, -1), (6, 3, 5)⟩)
  plate.bevelled (fun p => p.z == 4 && p.x.abs.lt 7 && p.y.abs.lt 4) (fun _ => false) (.two 1 1)

end Bench.chamfer.elliptic_hole_rim
