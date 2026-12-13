import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.nurbs.flat_bspline_slabs_united

-- Each slab with a patch lying flat for its face in the plane z = 4, on poles of its own.
def solid (_ : Unit) : Res Net.Shape :=
  let patch := fun (xs ys : Array Float) =>
    let d := xs.size - 1
    Net.splineNet d d (Net.clamped d) (Net.clamped d) (xs.map fun x => ys.map fun y => pt x y 4)
  let low := Net.under (patch #[0, 2, 7, 10] #[0, 4, 5, 10]) 0
  let high := Net.under (patch #[5, 12, 15] #[3, 4, 13]) 7
  .ok ((⟨low, (Net.box (pt 0 0 0) (pt 10 10 4)).side, false⟩ : Shape) ∪ ⟨high, (Net.box (pt 5 3 4) (pt 15 13 7)).side, false⟩)

end Bench.nurbs.flat_bspline_slabs_united
