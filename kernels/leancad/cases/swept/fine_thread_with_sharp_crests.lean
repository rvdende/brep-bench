import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.fine_thread_with_sharp_crests

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 1 (-180) 7380 (Net.box (pt 4.5 (-8) (-0.45)) (pt 12 8 0.45)))

end Bench.swept.fine_thread_with_sharp_crests
