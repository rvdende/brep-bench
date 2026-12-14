import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.parabolic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((Net.rod (pt 0 0 0) (pt 0 0 10) 5).blended (·.z > 9.9) (fun _ => 2) (fun _ => 2) (.conic 1))

end Bench.fillet.parabolic_cylinder_rim
