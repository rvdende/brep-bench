import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.core_drill_pushed_aslant_through_plate

def solid (_ : Unit) : Res Net.Shape :=
  let u := pt (degF 30).sin 0 (degF 30).cos
  let tube := Net.turned (.along (pt 0 0 2) u) #[.line (1.5, -18) (2.5, -18), .line (2.5, -18) (2.5, -6), .line (2.5, -6) (1.5, -6), .line (1.5, -6) (1.5, -18)]
  .ok (Net.box (pt (-10) (-10) 0) (pt 10 10 4) \ (Net.Motion.slide (u.smul 24)).steady tube true)

end Bench.swept.core_drill_pushed_aslant_through_plate
