import cases.util
import cases.benchy_boat
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_benchy

-- The boat rolled once over, pitched half over and yawed a quarter round about `(0, 0, 15)`, that carried along a spline.
def solid (_ : Unit) : Res Net.Shape :=
  let o := pt 0 0 15
  let turn := fun (z : Pt) (a : Float) => Net.Motion.turning o z 0 (degF a)
  let way : Path := Net.bez (#[o, pt 80 0 15, pt 120 80 75, pt 200 80 75].map (· - o))
  let slide : Net.Motion := ⟨fun t p => p + way t, fun t p => p - way t⟩
  let m := (((turn (pt 1 0 0) 360).andThen (turn (pt 0 1 0) 180)).andThen (turn (pt 0 0 1) 90)).andThen slide
  .ok (m.sweep (Bench.Benchy.boat ()).measured 8)

end Bench.swept.tumbling_benchy
