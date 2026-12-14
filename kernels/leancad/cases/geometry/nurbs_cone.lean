import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.nurbs_cone

def solid (_ : Unit) : Res Solid := do
  let wall := turnedSpline o 1 #[0, 0, 1, 1] #[((5, 0), 1), ((0, 10), 1)]
  return block (vec (-6) (-6) 0) (vec 6 6 11) ∩ (← wall.side (vec 0 0 5))

end Bench.geometry.nurbs_cone
