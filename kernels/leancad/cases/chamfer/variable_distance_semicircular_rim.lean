import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.variable_distance_semicircular_rim

def solid (_ : Unit) : Res Net.Shape :=
  .ok (halfDrum.blended (fun p => p.z > 5.9 && p.x > 0.1) growing growing .chord)

end Bench.chamfer.variable_distance_semicircular_rim
