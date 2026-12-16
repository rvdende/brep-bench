import cases.util
open LeanKernel Solid Bench

namespace Bench.nurbs.folded_patch_notched_at_its_rim

def solid (_ : Unit) : Res Solid := 
  let q := fun (a b : Surd) => a / b
  let patch := prim [(.trough (vec 0 0 (q 1 2)) (vec 1 0 0) (vec 0 (q (-3) 101) (q 30 101)), true)] none
  .ok ((Solid.block (vec (q 9 100) 0 0) (vec 1 1 2) ∩ patch) \ Solid.block (vec (q 1 20) (-1) (-1)) (vec (q 1 2) (q 1 2) 3))

end Bench.nurbs.folded_patch_notched_at_its_rim
