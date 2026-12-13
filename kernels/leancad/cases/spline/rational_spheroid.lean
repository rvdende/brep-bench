import cases.util
open LeanKernel Solid Bench

namespace Bench.spline.rational_spheroid

-- The curve's two pieces are quarters of the ellipse x²/36 + z²/100 = 1.
def solid (_ : Unit) : Res Solid := .ok (spheroid 6 10)

end Bench.spline.rational_spheroid
