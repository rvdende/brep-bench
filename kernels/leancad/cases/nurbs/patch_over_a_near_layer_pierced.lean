import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.nurbs.patch_over_a_near_layer_pierced

def solid (_ : Unit) : Res Net.Shape :=
  let block := blockUnder (ridge #[1, 0, -1/3, 0, 1] #[0.799, 0.2005, 0.8, 0.1995, 0.801]) 0.65 0 0.09 0 overSquare
  .ok (block \ Net.box (pt 0.4 0.3 (-1)) (pt 0.7 0.6 3))

end Bench.nurbs.patch_over_a_near_layer_pierced
