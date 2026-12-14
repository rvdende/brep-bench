import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.elliptic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((standing (oval 10 6) 0 8).blended (·.z > 7.9) (fun _ => 2) (fun _ => 2) .chord)

end Bench.chamfer.elliptic_cylinder_rim
