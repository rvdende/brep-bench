import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.elliptic_cylinder_shrunk

def solid (_ : Unit) : Res Solid :=
  (prim [(.tube (vec 0 0 0) (vec 5 0 0) (vec 0 3 0), false), (.plane (vec 0 0 1) 10, false), (.plane (vec 0 0 (-1)) 0, false)]
    (some ⟨(-5, -3, 0), (5, 3, 10)⟩)).shrunk 1

end Bench.offset.elliptic_cylinder_shrunk
