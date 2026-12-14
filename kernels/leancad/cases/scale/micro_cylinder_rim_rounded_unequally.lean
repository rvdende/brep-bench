import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.scale.micro_cylinder_rim_rounded_unequally

def solid (_ : Unit) : Res Net.Shape :=
  .ok (pin 0.05 0.1 0.01 0.03)

end Bench.scale.micro_cylinder_rim_rounded_unequally
