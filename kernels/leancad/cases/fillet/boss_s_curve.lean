import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.boss_s_curve

def solid (_ : Unit) : Res Net.Shape :=
  let boss := Net.turned (.along (pt 0 0 0) (pt 0 0 1)) #[.line (0, 2) (7, 2), .line (7, 2) (7, 4), .arc (7, 6) 2 (-pi / 2) (-pi), .arc (3, 6) 2 0 (pi / 2), .line (3, 8) (0, 8)]
  .ok (Net.box (pt (-20) (-20) 0) (pt 20 20 4) ∪ boss)

end Bench.fillet.boss_s_curve
