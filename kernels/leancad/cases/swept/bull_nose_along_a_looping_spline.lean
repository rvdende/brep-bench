import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_along_a_looping_spline

-- The curve turns the tightest, on less than the mill, at two places, one the other's image in the plane x = 10. From each on the
-- groove's inner wall folds over itself: so the curve is parted there, and what is before crosses what is after.
def solid (_ : Unit) : Res Net.Shape :=
  let mill : Array Net.Turned := #[.line (0, -1.5) (1.5, -1.5), .arc (1.5, -1) 0.5 (-pi / 2) 0, .line (2, -1) (2, 5), .line (2, 5) (0, 5)]
  .ok (Net.box (pt (-10) (-10) (-8)) (pt 30 25 0) \ Net.routed #[Net.bez #[pt 0 0 0, pt 30 20 0, pt (-10) 20 0, pt 20 0 0]] mill)

end Bench.swept.bull_nose_along_a_looping_spline
