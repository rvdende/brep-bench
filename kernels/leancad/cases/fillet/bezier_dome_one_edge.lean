import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.bezier_dome_one_edge

def solid (_ : Unit) : Res Net.Shape :=
  let top := (bezierDome[0]!)[0]!
  let wall := Net.flat (pt 10 0 8) (pt 13 0 0) (pt 0 0 17)
  .ok (domeBlock.rounded (Net.spines (top.wider 0.08) wall (-1) (-1) 1) 2)

end Bench.fillet.bezier_dome_one_edge
