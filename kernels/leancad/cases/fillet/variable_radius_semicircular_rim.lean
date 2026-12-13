import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_semicircular_rim

def solid (_ : Unit) : Res Net.Shape :=
  let at_ := fun (k u r z : Float) => let a := pi / 2 * (k - 1 + u); pt (r * a.cos) (r * a.sin) z
  let d := fun (k u : Float) => 1.5 + (k - 1 + u) / 2
  let two := #[0.0, 1.0]
  let foot := two.map fun k u => at_ k u 5 0
  let low := two.map fun k u => at_ k u 5 (6 - d k u)
  let top := two.map fun k u => at_ k u (5 - d k u) 6
  let round := two.map fun k => (⟨fun u v => let r := d k u; let t := pi / 2 * v; at_ k u (5 - r + r * t.cos) (6 - r + r * t.sin), .spline⟩ : Skin)
  let face := (Net.sides #[pt 0 (-5) 0, pt 0 5 0, pt 0 5 4, pt 0 3 6, pt 0 (-4) 6, pt 0 (-5) 5]).set! 2 (fun t => let t := pi / 2 * t; pt 0 (3 + 2 * t.cos) (4 + 2 * t.sin))
  let face := face.set! 4 (fun t => let t := pi / 2 * (1 - t); pt 0 (-4 - t.cos) (5 + t.sin))
  .ok ⟨foot.zipWith (Net.ruled · · (.cyl (pt 0 0 0) (pt 0 0 1) 5)) low ++ round ++
    Net.lid (pt 1 0 0) (foot.push (Net.line (pt 0 5 0) (pt 0 (-5) 0))) ++ Net.lid (pt 1 0 6) (top.push (Net.line (pt 0 3 6) (pt 0 (-4) 6))) ++
    Net.lid (pt 0 0 3) face, fun _ => 1, true⟩

end Bench.fillet.variable_radius_semicircular_rim
