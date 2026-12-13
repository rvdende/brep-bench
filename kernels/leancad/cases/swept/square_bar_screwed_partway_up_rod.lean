import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_bar_screwed_partway_up_rod

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 6 (-120) 600 (Net.box (pt 4 (-8) (-1)) (pt 12 8 1)) false)

end Bench.swept.square_bar_screwed_partway_up_rod
