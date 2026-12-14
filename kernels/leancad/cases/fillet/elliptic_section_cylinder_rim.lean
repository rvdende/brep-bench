import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.elliptic_section_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  .ok (pin 5 10 1 3)

end Bench.fillet.elliptic_section_cylinder_rim
