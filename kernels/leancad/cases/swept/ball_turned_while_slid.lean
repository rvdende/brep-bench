import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_turned_while_slid

def solid (_ : Unit) : Res Net.Shape :=
  let m : Net.Motion := (Net.Motion.turning (pt 0 0 0) (pt 0 0 1) 0 pi).andThen (Net.Motion.slide (pt 25 0 0))
  .ok (tubed (fun t => m.move t (pt 5 0 0)) 1 2)

end Bench.swept.ball_turned_while_slid
