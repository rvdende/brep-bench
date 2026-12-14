import cases.util
import LeanKernel.Follow
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.pocket_with_an_island

def solid (_ : Unit) : Res Net.Shape :=
  let up := pt 0 0 1
  let plate := Net.box (pt 0 0 (-20)) (pt 160 110 0)
  -- A cut: over to above a place, down to a depth, along, and up from where that ends.
  let cut := fun (z : Float) (a : Float × Float) (l : Array Net.Go) (b : Float × Float) =>
    ((#[.to (pt a.1 a.2 5), .to (pt a.1 a.2 z)] : Array Net.Go) ++ l).push (.to (pt b.1 b.2 5))
  let pass := fun (z y : Float) =>
    -- Where its line meets the wall path, and the island's.
    let e := max 0 (max (32 - y) (y - 78)); let x := 32 - (7 * 7 - e * e).sqrt
    let w := 20 * 20 - (y - 55) * (y - 55)
    let spans := if w > 0 then #[(x, 60 - w.sqrt), (60 + w.sqrt, 160 - x)] else #[(x, 160 - x)]
    spans.flatMap fun ((a, b) : Float × Float) => cut z (a, y) #[.to (pt b y z)] (b, y)
  let pocket := (#[-4, -8, -12] : Array Float).flatMap fun z =>
    (Array.range 15).flatMap (fun k => pass z (26 + 4 * k.real)) ++
    cut z (80, 25) #[.to (pt 128 25 z), .round (pt 128 32 0) up (pi / 2), .to (pt 135 78 z), .round (pt 128 78 0) up (pi / 2),
      .to (pt 32 85 z), .round (pt 32 78 0) up (pi / 2), .to (pt 25 32 z), .round (pt 32 32 0) up (pi / 2), .to (pt 80 25 z)] (80, 25) ++
    cut z (80, 55) #[.round (pt 60 55 0) up (-2 * pi)] (80, 55)
  let bore := (#[-3, -6] : Array Float).flatMap fun z =>
    (#[.to (pt 60 55 z), .to (pt 66 55 z), .round (pt 60 55 0) up (2 * pi), .to (pt 60 55 z)] : Array Net.Go)
  let holes := (#[(8, 8), (152, 8), (152, 102), (8, 102)] : Array (Float × Float)).flatMap fun (x, y) =>
    (#[5, -5, 2, -10, 2, -14, 5] : Array Float).map fun z => Net.Go.to (pt x y z)
  let mill := fun (r : Float) => Net.rod (pt 0 0 0) (pt 0 0 30) r
  let drill := Net.turned (Frame.along (pt 0 0 0) up) (Net.outline #[(0, 0), (4, 4), (4, 30), (0, 30)])
  let cutBy := fun (s tool : Shape) (start : Pt) (l : Array Net.Go) => s \ tool.along (Net.course start l) plate.skins
  .ok (cutBy (cutBy (cutBy plate (mill 5) (pt (32 - (13 : Float).sqrt) 26 5) pocket) (mill 3) (pt 60 55 5) (bore.push (.to (pt 60 55 5)))) drill (pt 8 8 5) holes)

end Bench.cnc.pocket_with_an_island
