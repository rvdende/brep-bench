import cases.util
open LeanKernel Solid Bench

namespace Bench.nurbs.flat_bspline_slabs_united

/-- A Bézier patch with no weights: its degree each way, and its poles at the height `z` over these `x` and `y`. -/
def patch (d : Nat) (xs ys : List Surd) (z : Surd) : Spline :=
  let ks := (List.replicate (d + 1) (0 : Rat) ++ List.replicate (d + 1) 1).toArray
  ⟨d, d, ks, ks, xs.toArray.map fun x => ys.toArray.map fun y => (vec x y z, 1)⟩

def solid (_ : Unit) : Res Solid := do
  -- Each slab is the box of its plane sides, on the side of its patch that it is on.
  let top ← (patch 3 [0, 2, 7, 10] [0, 4, 5, 10] 4).side (vec 5 5 0)
  let bottom ← (patch 2 [5, 12, 15] [3, 4, 13] 4).side (vec 10 8 7)
  return (block o (vec 10 10 7) ∩ top) ∪ (block (vec 5 3 0) (vec 15 13 7) ∩ bottom)

end Bench.nurbs.flat_bspline_slabs_united
