import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  let drill := Net.turned (.along (pt 10 0 0) (pt 0 0 1)) (Net.outline #[(0, -0.8), (1, -0.8 + 1 / (degF 59).tan), (1, 3), (0, 3)])
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady drill)

end Bench.swept.drill_swung_partway_into_ring_sector
