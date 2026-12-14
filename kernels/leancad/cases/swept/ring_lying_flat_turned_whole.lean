import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ring_lying_flat_turned_whole

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((swing 0 360).steady (donut (pt 8 0 0) (pt 0 0 1) 3 1) true)

end Bench.swept.ring_lying_flat_turned_whole
