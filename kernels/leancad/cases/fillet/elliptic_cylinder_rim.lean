import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let tall := standing (oval 10 6) 0 12
  .ok ((tall ∩ floorAt 8 20).rounded (Net.ways tall (floorAt 8 20) 2 false) 3)

end Bench.fillet.elliptic_cylinder_rim
