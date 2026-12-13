import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.nurbs.pinched_patch_sliced_beside_its_pinch

def solid (_ : Unit) : Res Net.Shape :=
  let xs : Array Float := #[-1, 1, -1, 1]; let ss : Array Float := #[-1, -1/3, 1/3, 1]
  let net := xs.zipWith (fun x s => xs.zipWith (fun y t => pt x y (0.5 + s * t)) ss) ss
  let block := blockUnder net 0.55 0.55 0.001 0.001 fun x y => ((1 + x.cbrt) / 2, (1 + y.cbrt) / 2)
  .ok (block ∩ Net.halfSpace (pt 0.5 0.502 0.5) (pt (-1) 1 0.1) 3)

end Bench.nurbs.pinched_patch_sliced_beside_its_pinch
