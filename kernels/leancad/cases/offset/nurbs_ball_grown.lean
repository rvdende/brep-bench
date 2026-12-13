import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.nurbs_ball_grown

def solid (_ : Unit) : Res Net.Shape :=
  let w := (0.5 : Float).sqrt
  -- A quarter circle as a rational curve, its points and weights those of the surface's spans.
  let arc := fun (a b c : Pt) (t : Float) =>
    let x := (1 - t) * (1 - t); let y := 2 * t * (1 - t) * w; let z := t * t
    (a.smul x + b.smul y + c.smul z).smul (1 / (x + y + z))
  let round := #[pt 1 0 0, pt 1 1 0, pt 0 1 0, pt (-1) 1 0, pt (-1) 0 0, pt (-1) (-1) 0, pt 0 (-1) 0, pt 1 (-1) 0, pt 1 0 0]
  let up := #[pt 0 0 (-5), pt 5 0 (-5), pt 5 0 0, pt 5 0 5, pt 0 0 5]
  let ball := (Array.range 4).flatMap fun i => (Array.range 2).map fun j => (⟨fun u v =>
    let c := arc round[2 * i]! round[2 * i + 1]! round[2 * i + 2]! u; let m := arc up[2 * j]! up[2 * j + 1]! up[2 * j + 2]! v
    pt (m.x * c.x) (m.x * c.y) m.z, .spline⟩ : Skin)
  .ok ⟨ball.map (·.moved 2), fun _ => 1, true⟩

end Bench.offset.nurbs_ball_grown
