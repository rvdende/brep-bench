import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.conic_edge

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((Net.box (pt 0 0 0) (pt 20 10 10)).blended (fun p => p.x > 19.9 && p.z > 9.9) (fun _ => 3) (fun _ => 3) (.conic 1))

end Bench.fillet.conic_edge
