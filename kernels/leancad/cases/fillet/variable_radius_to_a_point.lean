import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_to_a_point

def solid (_ : Unit) : Res Net.Shape :=
  let r := fun (p : Pt) => 2 - p.z / 5
  .ok ((Net.box (pt 0 0 0) (pt 10 10 10)).blended (fun p => p.x > 9.9 && p.y > 9.9) r r)

end Bench.fillet.variable_radius_to_a_point
