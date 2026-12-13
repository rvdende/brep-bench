import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_torus_thin

def solid (_ : Unit) : Res Net.Shape :=
  let (o, u) := leaningLine 45 0 0.5.sqrt
  .ok (tumbled 0.25 (-1) o u (-75) 75 3 2 0.015 2)

end Bench.swept.tumbling_torus_thin
