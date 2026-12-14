import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tapered_thread_turned_once_in_mesh

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((mesh 30 6).sweep (worm 30 6 6 (degF 5).tan 30 40).solid 4 4)

end Bench.swept.tapered_thread_turned_once_in_mesh
