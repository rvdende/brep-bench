import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_obtuse_edge

def solid (_ : Unit) : Res Net.Shape :=
  let foot := (Array.range 6).map fun i => let a := degF (60 * i.real); pt (6 * a.cos) (6 * a.sin) 0
  -- (A round of 120° touches its radius over √3 in.)
  let d := fun (p : Pt) => (1 + 3 * p.z / 10) / (3.0 : Float).sqrt
  .ok ((Net.between foot (foot.map (· + pt 0 0 10))).blended (fun p => p.x > 5.99) d d)

end Bench.fillet.variable_radius_obtuse_edge
