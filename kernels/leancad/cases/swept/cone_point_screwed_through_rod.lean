import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.cone_point_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let f : Frame := ⟨pt 4 0 0, pt 0 1 0, pt 0 0 1, pt 1 0 0⟩
  .ok (threaded 6 (-90) 1350 (Net.turned f (Net.outline #[(0, 0), (8 * (pi / 6).tan, 8), (0, 8)])))

end Bench.swept.cone_point_screwed_through_rod
