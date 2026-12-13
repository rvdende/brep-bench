import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.nurbs.folded_patch_notched_at_its_rim

def solid (_ : Unit) : Res Net.Shape :=
  let block := blockUnder (ridge #[1, 0, -1/3, 0, 1] #[0.8, 0.2, 0.8, 0.2, 0.8]) 0.65 0 0.09 0 overSquare
  .ok (block \ Net.box (pt 0.05 (-1) (-1)) (pt 0.5 0.5 3))

end Bench.nurbs.folded_patch_notched_at_its_rim
