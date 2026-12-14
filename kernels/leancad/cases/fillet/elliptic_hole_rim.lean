import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_hole_rim

def solid (_ : Unit) : Res Net.Shape :=
  let bored := Net.box (pt (-15) (-10) 0) (pt 15 10 8) \ standing (oval 6 3) (-1) 9
  -- (The hole's rim, not the block's.)
  let rim := Net.ways bored (floorAt 4 20) 1 false fun p => p.x.abs < 10 && p.y.abs < 8
  .ok ((bored ∩ floorAt 4 20).rounded rim 1.5)

end Bench.fillet.elliptic_hole_rim
