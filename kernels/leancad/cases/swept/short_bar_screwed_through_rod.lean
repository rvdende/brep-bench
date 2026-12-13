import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.short_bar_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 6 (-90) 1350 (Net.box (pt 4 (-1.5) (-1)) (pt 12 1.5 1)))

end Bench.swept.short_bar_screwed_through_rod
