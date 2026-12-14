import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.box_with_a_spheroidal_cavity_shrunk

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((Net.box (pt (-10) (-10) (-10)) (pt 10 10 10) \ spheroidal 6 3).offset (-1))

end Bench.offset.box_with_a_spheroidal_cavity_shrunk
