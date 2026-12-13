import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_screwed_across_ring_sector

def solid (_ : Unit) : Res Net.Shape := .ok (ringPart 1 0 60 \ milled 0.5 140 (Net.rod (pt 10 0 (-0.5)) (pt 10 0 0.5) 1))

end Bench.swept.drum_screwed_across_ring_sector
