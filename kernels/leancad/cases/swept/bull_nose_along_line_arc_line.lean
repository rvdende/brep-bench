import cases.util
import LeanKernel.Follow
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_along_line_arc_line

def solid (_ : Unit) : Res Net.Shape :=
  let up := pt 0 0 1
  let block := Net.box (pt (-10) (-10) (-10)) (pt 40 40 0)
  let path := Net.course (pt 0 0 (-1.5)) #[.to (pt 20 0 (-1.5)), .round (pt 20 10 0) up (pi / 2), .to (pt 30 30 (-1.5))]
  .ok (block \ (bullNose (Frame.along (pt 0 0 0) up) 6.5).along path block.skins)

end Bench.swept.bull_nose_along_line_arc_line
