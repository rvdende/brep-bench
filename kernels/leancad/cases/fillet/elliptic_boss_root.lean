import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_boss_root

def solid (_ : Unit) : Res Net.Shape :=
  let boss := drum (oval 10 6) (ovalFar 10 6) 2 10
  .ok ((Net.box (pt (-20) (-15) 0) (pt 20 15 4) ∪ boss).filled (Net.ways (wallsOf boss 4) (floorAt 4 20) 2 true) 3)

end Bench.fillet.elliptic_boss_root
