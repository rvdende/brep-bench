import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_pushed_in_at_a_lean

def solid (_ : Unit) : Res Net.Shape :=
  let a := pt (degF 30).sin 0 (degF 30).cos
  .ok (Net.box (pt (-8) (-8) (-8)) (pt 8 8 0) \ (Net.Motion.slide (pt 0 0 (-8))).steady (bullNose (Frame.along (pt 0 0 4) a) 3))

end Bench.swept.bull_nose_pushed_in_at_a_lean
