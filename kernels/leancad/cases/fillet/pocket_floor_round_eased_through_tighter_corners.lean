import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.pocket_floor_round_eased_through_tighter_corners

def solid (_ : Unit) : Res Net.Shape :=
  -- A quarter turn of the pocket's wall: half a side, the corner, half the next.
  let up := pt 0 0 1
  let turn := fun (k : Nat) (p : Pt) => #[p, pt (-p.y) p.x p.z, pt (-p.x) (-p.y) p.z, pt p.y (-p.x) p.z][k]!
  let quarter := fun (k : Nat) =>
    let half := fun (s0 s1 : Float) =>
      let y := fun (t : Float) => s0 + (s1 - s0) * t; let r := fun (t : Float) => 4 + 2 * (21 - (y t).abs) / 21
      let foot : Path := fun t => turn k (pt (25 - r t) (y t) 6)
      (#[(⟨fun u v => turn k (pt 25 (y u) (6 + r u + (11 - r u) * v)), .plane (turn k (pt 25 0 0)) (turn k (pt 1 0 0))⟩ : Skin),
        rolled (fun t => turn k (pt (25 - r t) (y t) (6 + r t))) (fun _ => turn k (pt 1 0 0)) (fun _ => -up) 1], foot, r)
    let round := fun (g : Array Skin × Path × (Float → Float)) (s0 s1 : Float) =>
      let y := fun (t : Float) => s0 + (s1 - s0) * t; let r := g.2.2
      #[g.1[0]!, (⟨fun u v => let a := pi / 2 * v; turn k (pt (25 - r u + r u * a.cos) (y u) (6 + r u - r u * a.sin)), .spline⟩ : Skin)]
    let a := half (-21) 0; let b := half 0 21
    let n : Path := fun t => let a := pi / 2 * t; turn k (pt a.cos a.sin 0)
    let c := turn k (pt 21 21 10)
    (round a (-21) 0 ++ round b 0 21 ++ #[Net.ruled (fun t => c + (n t).smul 4) (fun t => c + (n t).smul 4 + up.smul 7),
      rolled (fun _ => c) n (fun _ => -up) 4],
      #[a.2.1, b.2.1], #[Net.line (turn k (pt 25 (-21) 17)) (turn k (pt 25 0 17)), Net.line (turn k (pt 25 0 17)) (turn k (pt 25 21 17)), fun t => c + (n t).smul 4 + up.smul 7])
  let all := (Array.range 4).map quarter
  let far := fun (p : Pt) =>
    let x := p.x.abs - 21; let y := p.y.abs - 21
    let d := (max x 0 * max x 0 + max y 0 * max y 0).sqrt + min (max x y) 0 - 4
    let r := if x > 0 && y > 0 then 4 else 4 + 2 * (21 - (min p.x.abs p.y.abs)) / 21
    let h := p.z - 6
    let fill := max (r - ((d + r) * (d + r) + (h - r) * (h - r)).sqrt) (max (h - r) (-(d + r)))
    max (max d (max (-h) (p.z - 17))) (-fill)
  .ok (Net.box (pt (-40) (-40) 0) (pt 40 40 16) \ ⟨all.flatMap (·.1) ++ Net.lid (pt 0 0 6) (all.flatMap (·.2.1)) ++ Net.lid (pt 0 0 17) (all.flatMap (·.2.2)), far, false⟩)

end Bench.fillet.pocket_floor_round_eased_through_tighter_corners
