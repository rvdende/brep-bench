import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let s := drum (oval 10 6) (ovalFar 10 6) 0 8
  .ok (s.rounded (Net.ways (wallsOf s 4) (floorAt 8 20) 2 false) 3)

end Bench.fillet.elliptic_cylinder_rim
