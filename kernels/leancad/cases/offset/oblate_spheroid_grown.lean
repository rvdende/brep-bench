import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.oblate_spheroid_grown

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((spheroidal 6 3).offset 1)

end Bench.offset.oblate_spheroid_grown
