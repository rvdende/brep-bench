import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.elliptic_cylinder_shrunk_past_its_curvature

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((ovalDrum 5 3).offset (-2.5))

end Bench.offset.elliptic_cylinder_shrunk_past_its_curvature
