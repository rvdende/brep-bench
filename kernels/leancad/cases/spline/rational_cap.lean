import cases.util
open LeanKernel Solid Bench

namespace Bench.spline.rational_cap

-- The curve is the arc of the circle of radius 10 about the origin.
def solid (_ : Unit) : Res Solid := revolvePath (0, -5) [.to (5 * root 3, -5), .arc (0, 0) true (0, 10)]

end Bench.spline.rational_cap
