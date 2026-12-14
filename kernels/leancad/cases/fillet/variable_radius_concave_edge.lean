import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_concave_edge

def solid (_ : Unit) : Res Net.Shape :=
  let r := fun (p : Pt) => 1 + p.y / 5
  .ok ((Net.box (pt 0 0 0) (pt 20 10 4) ∪ Net.box (pt 0 0 0) (pt 6 10 12)).blended (fun p => (p.x - 6).abs < 0.01 && (p.z - 4).abs < 0.01) r r)

end Bench.fillet.variable_radius_concave_edge
