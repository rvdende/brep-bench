import cases.util
import LeanKernel.Follow
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.ball_end_surface_raster

-- The moves from one pass to the next, the plunge and the rise are all off the plate.
def solid (_ : Unit) : Res Net.Shape :=
  let tip := fun (i j : Nat) =>
    let (x, y) := (5 * i.real - 5, 2 * j.real)
    pt x y (-5 + 4 * (pi * x / 50).sin * (pi * y / 40).sin)
  -- Down, pass by pass there and back, and up.
  let passes := (Array.range 41).flatMap fun (j : Nat) => (Array.range 23).map fun (i : Nat) => Net.Go.to (tip (if j % 2 = 0 then i else 22 - i) j)
  let mill := Net.turned (Frame.along (pt 0 0 0) (pt 0 0 1)) #[.arc (0, 3) 3 (-pi / 2) 0, .line (3, 3) (3, 30), .line (3, 30) (0, 30)]
  let plate := Net.box (pt 0 0 (-20)) (pt 100 80 0)
  .ok (plate \ mill.along (Net.course (pt (-5) 0 5) (passes.push (.to (pt 105 80 5)))) plate.skins)

end Bench.cnc.ball_end_surface_raster
