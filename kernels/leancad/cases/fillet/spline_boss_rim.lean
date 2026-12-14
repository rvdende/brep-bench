import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.spline_boss_rim

def solid (_ : Unit) : Res Net.Shape :=
  let tall := standing bean 0 10
  .ok ((tall ∩ floorAt 6 20).rounded (Net.ways tall (floorAt 6 20) 1 false) 1.5)

end Bench.fillet.spline_boss_rim
