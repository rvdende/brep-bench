import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.sector_rim_distance_angle

def solid (asked : String → Rat → Rat) : Res Solid := do
  let radius := Surd.ofRat (asked "radius" 5)
  let tan := tanDeg (asked "half_angle" 36.869897645844021)
  if tan.sign ≤ 0 then throw "a sector of half a ball or more"
  return ← (ball o radius ∩ prim [(.cone o zAxis (tan * tan), false)] none).bevelled (fun _ => true) cones
    (bevel (Surd.ofRat (asked "distance" 2)) (asked "angle" 45))

end Bench.chamfer.sector_rim_distance_angle
