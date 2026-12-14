import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.v_wheel_slid_across_block

def solid (_ : Unit) : Res Net.Shape :=
  let h := 3 * (degF 30).tan
  let wheel := Net.turned (.along (pt (-8) 0 14) (pt 0 1 0)) #[.line (6, 0) (3, h), .line (3, h) (3, -h), .line (3, -h) (6, 0)]
  .ok (Net.box (pt 0 (-5) 0) (pt 20 5 10) \ (Net.Motion.slide (pt 36 0 0)).steady wheel true)

end Bench.swept.v_wheel_slid_across_block
