import cases.util
open LeanKernel Solid Bench

namespace Bench.loft.square_spire_on_four_guides

def solid (_ : Unit) : Res Solid := do
  -- A quarter at a time: what is under each wall between the two upright planes of its ridges.
  let l ← [(1, 0), (0, 1), (-1, 0), (0, -1)].mapM fun ((x, y) : Surd × Surd) => do
    let at_ := fun (r z : Surd) => vec (r * x) (r * y) z
    let wall ← cubicWall (at_ 9 0) (at_ 15 8) (at_ 12 19) (at_ 0 24) (vec (-y) x 0) (at_ 1 1)
    boxed [wall, (.plane (vec (-x - y) (x - y) 0) 0, false), (.plane (vec (y - x) (-x - y) 0) 0, false), (.plane (vec 0 0 (-1)) 0, false),
      (.plane (vec 0 0 1) 24, false)]
  return unions l

end Bench.loft.square_spire_on_four_guides
