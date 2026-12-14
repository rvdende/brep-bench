import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.variable_distance_edge

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((Net.box (pt 0 0 0) (pt 10 10 10)).blended (fun p => p.x > 9.9 && p.y > 9.9) (fun p => 1 + p.z / 5) (fun _ => 2) .chord (first := (·.x > 0.5)))

end Bench.chamfer.variable_distance_edge
