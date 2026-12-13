import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bull_nose_along_a_looping_spline

-- The curve turns the tightest, on less than the mill, at two places, one the other's image in the plane x = 10. From each on the
-- groove's inner wall folds over itself: so the curve is parted there, and what is before crosses what is after.
def solid (_ : Unit) : Res Net.Shape :=
  let f := Net.bez #[pt 0 0 0, pt 30 20 0, pt (-10) 20 0, pt 20 0 0]
  let bend := fun (t : Float) => let d := Path.rate f t; let e := Path.rate (Path.rate f) t; d.len * d.len * d.len / (d.cross e).len
  let t := lowest bend 0.3 0.499
  let cuts := #[0, 0.25, t, 0.5, 1 - t, 0.75, 1]
  .ok (Net.box (pt (-10) (-10) (-8)) (pt 30 25 0) \ milledAlong ((Array.range 6).map fun i => Path.part f cuts[i]! cuts[i + 1]!) 2 0.5 (-1.5) 5)

end Bench.swept.bull_nose_along_a_looping_spline
