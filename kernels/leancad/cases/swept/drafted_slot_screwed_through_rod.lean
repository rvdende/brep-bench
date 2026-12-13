import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drafted_slot_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let k := (3 * pi / 180).tan
  -- Two half cones and the flat sides between them.
  let half := fun (s : Float) => #[0.0, 1.0].map fun (e : Float) => (⟨fun u v =>
    let x := 4 + 8 * v; let r := 1 - (12 - x) * k; let a := pi / 2 * (u + e)
    pt x (s * (1.5 + r * a.sin)) (r * a.cos), .spline⟩ : Skin)
  let wall := fun (s : Float) => (⟨fun u v => let x := 4 + 8 * v; pt x (3 * u - 1.5) (s * (1 - (12 - x) * k)), .spline⟩ : Skin)
  let end_ := fun (x : Float) =>
    let r := 1 - (12 - x) * k
    let arc := fun (s : Float) => #[0.0, 1.0].map fun (e : Float) => (fun t => let a := pi / 2 * (t + e); pt x (s * (1.5 + r * a.sin)) (r * a.cos) : Path)
    Net.lid (pt x 0 0) (#[Net.line (pt x (-1.5) r) (pt x 1.5 r)] ++ arc 1 ++ #[Net.line (pt x 1.5 (-r)) (pt x (-1.5) (-r))] ++ (arc (-1)).reverse.map fun f t => f (1 - t))
  .ok (threaded 6 (-90) 1350 ⟨half 1 ++ half (-1) ++ #[wall 1, wall (-1)] ++ end_ 4 ++ end_ 12, fun p =>
    let y := max 0 (p.y.abs - 1.5)
    max ((y * y + p.z * p.z).sqrt - (1 - (12 - p.x) * k)) (max (4 - p.x) (p.x - 12)), false⟩)

end Bench.swept.drafted_slot_screwed_through_rod
