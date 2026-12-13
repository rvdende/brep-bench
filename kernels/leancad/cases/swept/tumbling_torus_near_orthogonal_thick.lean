import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_torus_near_orthogonal_thick

def solid (_ : Unit) : Res Net.Shape :=
  let (o, u) := leaningLine 1 89 0
  .ok (tumbled 1.01 (-1) o u (-180) 180 2.02 1 0.16 6)

end Bench.swept.tumbling_torus_near_orthogonal_thick
