import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_end_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 6 (-90) 1350 (Net.rod (pt 4 0 0) (pt 12 0 0) 1.2))

end Bench.swept.drum_end_screwed_through_rod
