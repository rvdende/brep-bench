import cases.util
open LeanKernel Solid Bench

namespace Bench.spline.revolved_cubic_dome

def solid (_ : Unit) : Res Solid := do
  -- What is within the cubic turned about the z axis, and above its foot.
  let dome ← turnedCubic (9, 0) (12, 4) (9, 10) (0, 10) (vec 0 0 0) (vec 0 0 1) (vec 0 0 5)
  boxed [dome, (.plane (vec 0 0 (-1)) 0, false)]

end Bench.spline.revolved_cubic_dome
