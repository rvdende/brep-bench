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
  let boat := Bench.Benchy.boat ()
  let times := 8
  let swept := m.sweep boat times
  -- (`sweep` knows the edges two sheets share as a border. The boat's sheets run past each other, so what the edges
  -- draw that are crossings of them is added here.)
  let size := (pt 60 31 48).len
  let known := Net.outEdges boat size
  let edges := (boat.creases fun _ => true).filter fun e => e.convex && !known.any fun f => Net.Path.within e.path f (size * 1e-7)
  let more := (edges.map fun e => Task.spawn fun _ => (Array.range times).flatMap fun k =>
    Net.netted (fun u v => m.move ((k.real + v) / times.real) (e.path u)) (size * Net.held)).flatMap Task.get
  .ok ⟨swept.skins ++ more, swept.side, false⟩

end Bench.swept.tumbling_benchy
