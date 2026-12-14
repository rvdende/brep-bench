import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.domed_mill_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  let z := 1.2 - (3.0 : Float).sqrt
  let mill := Net.turned (.along (pt 10 0 0) (pt 0 0 1)) #[.arc (0, 1.2) 2 (-pi / 2) (-pi / 3), .line (1, z) (1, 3), .line (1, 3) (0, 3)]
  .ok (ringPart 1 0 60 \ (swing (-140) 30).steady mill)

end Bench.swept.domed_mill_swung_partway_into_ring_sector
