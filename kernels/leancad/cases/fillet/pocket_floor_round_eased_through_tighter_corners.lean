import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.pocket_floor_round_eased_through_tighter_corners

def solid (_ : Unit) : Res Net.Shape :=
  -- The pocket's outline, each side in two halves, as its round's radius turns back at the middle.
  let outline := Net.drawn (25, 0) [.to (25, 21), .round (21, 21) true (21, 25), .to (0, 25), .to (-21, 25), .round (-21, 21) true (-25, 21),
    .to (-25, 0), .to (-25, -21), .round (-21, -21) true (-21, -25), .to (0, -25), .to (21, -25), .round (21, -21) true (25, -21), .to (25, 0)]
  let well := Net.extruded {} outline 5 17
  -- (From a side's end its radius grows evenly to the middle; round a corner it is the corner's own.)
  let r := fun (p : Pt) => 4 + 2 * max 0 (21 - min p.x.abs p.y.abs) / 21
  .ok ((Net.box (pt (-40) (-40) 0) (pt 40 40 16) \ (well \ floorAt 6 30)).blended (fun p => (p.z - 6).abs < 0.01) r r)

end Bench.fillet.pocket_floor_round_eased_through_tighter_corners
