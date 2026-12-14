import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.spline_boss_rim

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((standing bean 0 6).blended (·.z > 5.9) (fun _ => 1) (fun _ => 1) .chord)

end Bench.chamfer.spline_boss_rim
