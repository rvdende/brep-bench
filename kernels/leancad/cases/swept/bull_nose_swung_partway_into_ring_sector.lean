import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  let mill := Net.turned (.along (pt 10 0 0) (pt 0 0 1)) #[.line (0, -0.5) (0.7, -0.5), .arc (0.7, -0.2) 0.3 (-pi / 2) 0, .line (1, -0.2) (1, 0.5), .line (1, 0.5) (0, 0.5)]
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady mill)

end Bench.swept.bull_nose_swung_partway_into_ring_sector
