import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.frustum_screwed_across_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
.ok (ringPart 1 0 60 \ milled 2 140 (Net.turned { o := pt 10 0 0 } (Net.outline #[(0, -0.6), (0.4, -0.6), (1, 1.4), (0, 1.4)])))

end Bench.swept.frustum_screwed_across_ring_sector
