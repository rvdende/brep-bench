import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_hole_rim

def solid (_ : Unit) : Res Net.Shape :=
  let hole := drum (oval 6 3) (ovalFar 6 3) (-1) 5
  let plate := Net.box (pt (-15) (-10) 0) (pt 15 10 4) \ hole
  let walls : Shape := ⟨(wallsOf hole 4).skins, fun p => -(ovalFar 6 3 p), false⟩
  .ok (plate.rounded (Net.ways walls (floorAt 4 20) 1 false) 1.5)

end Bench.fillet.elliptic_hole_rim
