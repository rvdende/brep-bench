import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_thread_groove

def solid (_ : Unit) : Res Net.Shape := .ok (threaded 4 (-180) 1980 (Net.ball (pt 5 0 0) 1))

end Bench.swept.ball_thread_groove
