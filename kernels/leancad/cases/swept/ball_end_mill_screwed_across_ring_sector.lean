import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_end_mill_screwed_across_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
.ok (ringPart 2 (-30) 60 \ milled 3 60 (Net.turned { o := pt 10 0 0 } #[.arc (0, 0) 1 (-pi / 2) 0, .line (1, 0) (1, 3), .line (1, 3) (0, 3)]))

end Bench.swept.ball_end_mill_screwed_across_ring_sector
