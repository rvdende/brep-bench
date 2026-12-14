import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.lens_of_two_nurbs_balls

def solid (_ : Unit) : Res Solid := do
  let (a, b) := (vec (-3) 0 0, vec 3 0 0)
  return (← (splineBall a).side a) ∩ (← (splineBall b).side b)

end Bench.nurbs.lens_of_two_nurbs_balls
