import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.cube_spun_on_its_diagonal_inside_a_block

def solid (_ : Unit) : Res Solid := do
  -- Along the diagonal its corners stand at ±√3, on it, and at ±1/√3, √(8/3) from it.
  let t := (root 3).inv
  let side := sqrt (8 / 3)
  let spun := quadric 2 0 2 (-t) t ∪ frustum (vec 0 0 t) (vec 0 0 (root 3)) side 0 ∪
    frustum (vec 0 0 (-t)) (vec 0 0 (-root 3)) side 0
  let spun ← spun.placed o ((vec 1 (-1) 0).smul (root 2).inv) ((vec 1 1 (-2)).smul (root 6).inv) ((vec 1 1 1).smul t)
  return block (vec (-3) (-3) (-3)) (vec 3 3 3) \ spun

end Bench.swept.cube_spun_on_its_diagonal_inside_a_block
