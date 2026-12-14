import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.flat_elliptic_cylinder_grown

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((ovalDrum 10 2).offset 1)

end Bench.offset.flat_elliptic_cylinder_grown
