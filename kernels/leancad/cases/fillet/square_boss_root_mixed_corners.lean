import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.square_boss_root_mixed_corners

def solid (_ : Unit) : Res Net.Shape :=
  -- The boss's wall and its root are carried round its outline.
  let lines := #[(15.0, 7.0, 25.0, 7.0), (28, 10, 28, 20), (25, 23, 15, 23), (12, 20, 12, 10)]
  let up := pt 0 0 1
  let sides := lines.mapIdx fun i (a, b, c, d) =>
    let n := #[pt 0 (-1) 0, pt 1 0 0, pt 0 1 0, pt (-1) 0 0][i]!
    (Net.line (pt a b 0) (pt c d 0), (fun _ => n : Path))
  let turns := #[(25.0, 10.0), (25, 20), (15, 20), (15, 10)].mapIdx fun i (x, y) =>
    let n := fun (u : Float) => let t := Net.pi / 2 * (i.real - 1 + u); pt t.cos t.sin 0
    ((fun u => pt x y 0 + (n u).smul 3 : Path), (n : Path))
  let round := sides ++ turns
  let far := fun (p : Pt) =>
    let x := (p.x - 20).abs - 5; let y := (p.y - 15).abs - 5
    (max x 0 * max x 0 + max y 0 * max y 0).sqrt + min (max x y) 0 - 3
  let walls := round.flatMap fun (f, n) => #[
    Net.ruled (fun t => f t + up.smul 7) (fun t => f t + up.smul 15),
    rolled (fun t => f t + (n t).smul 2 + up.smul 7) (fun t => -(n t)) (fun _ => -up) 2]
  let order := #[0, 4, 1, 5, 2, 6, 3, 7]
  let boss : Shape := ⟨walls ++ Net.lid (pt 20 15 15) (order.map fun i t => (round[i]!).1 t + up.smul 15), fun p =>
    let d := far p
    max (max (4 - p.z) (p.z - 15)) (if p.z ≥ 7 then d else max (d - 2) (2 - ((d - 2) * (d - 2) + (p.z - 7) * (p.z - 7)).sqrt)), false⟩
  .ok (Net.box (pt 0 0 0) (pt 40 30 5) ∪ boss)

end Bench.fillet.square_boss_root_mixed_corners
