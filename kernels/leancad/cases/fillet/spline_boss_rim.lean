import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.spline_boss_rim

def solid (_ : Unit) : Res Net.Shape :=
  let row := placed bean
  let s := drum bean (inRow row) 0 6
  .ok (s.rounded (Net.ways (wallsOf s 8) (floorAt 6 20) 1 false) 1.5)

end Bench.fillet.spline_boss_rim
