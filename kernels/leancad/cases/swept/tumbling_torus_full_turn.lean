import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_torus_full_turn

def solid (_ : Unit) : Res Net.Shape :=
  let (o, u) := leaningLine 30 20 0.7071
  .ok (tumbled 0.375 (-1) o u (-180) 180 3 2 0.16 6)

end Bench.swept.tumbling_torus_full_turn
