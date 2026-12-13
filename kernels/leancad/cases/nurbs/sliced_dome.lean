import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.sliced_dome

def solid (_ : Unit) : Res Net.Shape :=
-- (The plane z = 4 + x / 2, over more than the block.)
  let n := pt (-0.5) 0 1
  .ok (domeBlock ∩ Net.halfSpace (pt 10 10 9) n 25)

end Bench.nurbs.sliced_dome
