import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.nurbs.cuspidal_patch_sliced_through_its_cusp

def solid (_ : Unit) : Res Net.Shape :=
  let block := blockUnder (ridge #[1, -1/3, -1/3, 1] #[-0.5, 1.5, -0.5, 1.5]) 0.55 0 0.01 0 overSquare
  .ok (block ∩ Net.halfSpace (pt 0.5 0.5 0.55) (pt 0 (-1.1) 1) 3)

end Bench.nurbs.cuspidal_patch_sliced_through_its_cusp
