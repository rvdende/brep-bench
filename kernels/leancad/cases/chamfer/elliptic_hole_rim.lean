import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.elliptic_hole_rim

def solid (_ : Unit) : Res Net.Shape :=
  let plate := Net.box (pt (-15) (-10) 0) (pt 15 10 4) \ standing (oval 6 3) (-1) 5
  .ok (plate.blended (fun p => p.z > 3.9 && p.x.abs < 7 && p.y.abs < 4) (fun _ => 1) (fun _ => 1) .chord)

end Bench.chamfer.elliptic_hole_rim
