import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_bar_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 6 (-90) 1350 (Net.box (pt 4 (-8) (-1)) (pt 12 8 1)))

end Bench.swept.square_bar_screwed_through_rod
