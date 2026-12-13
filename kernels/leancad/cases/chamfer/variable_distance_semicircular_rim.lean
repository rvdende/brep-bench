import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.variable_distance_semicircular_rim

def solid (_ : Unit) : Res Net.Shape :=
  let at_ := fun (k u r z : Float) => let a := pi / 2 * (k - 1 + u); pt (r * a.cos) (r * a.sin) z
  let d := fun (k u : Float) => 1.5 + (k - 1 + u) / 2
  let two := #[0.0, 1.0]
  let foot := two.map fun k u => at_ k u 5 0
  let low := two.map fun k u => at_ k u 5 (6 - d k u)
  let top := two.map fun k u => at_ k u (5 - d k u) 6
  .ok ⟨foot.zipWith (Net.ruled · · (.cyl (pt 0 0 0) (pt 0 0 1) 5)) low ++ low.zipWith (Net.ruled · ·) top ++
    Net.lid (pt 1 0 0) (foot.push (Net.line (pt 0 5 0) (pt 0 (-5) 0))) ++ Net.lid (pt 1 0 6) (top.push (Net.line (pt 0 3 6) (pt 0 (-4) 6))) ++
    Net.lid (pt 0 0 3) (Net.sides #[pt 0 (-5) 0, pt 0 5 0, pt 0 5 4, pt 0 3 6, pt 0 (-4) 6, pt 0 (-5) 5]), fun _ => 1, true⟩

end Bench.chamfer.variable_distance_semicircular_rim
