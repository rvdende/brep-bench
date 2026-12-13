import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.integration.utah_teapot

-- Newell's patches: the body's, the lid's, the spout's and the handle's, each closed by flat faces.
def solid (_ : Unit) : Res Net.Shape :=
  let sheet := fun (c : Array (Array Pt)) => (⟨Net.bezierNet c, .spline⟩ : Skin)
  -- A ring's four patches, from its profile `(r, z)`; `k` is how far each row's inner points stand off.
  let ring := fun (l : Array (Float × Float)) (k : Nat → Float) => (Array.range 4).map fun q => show Array (Array Pt) from
    let turn := fun (p : Pt) => (Array.range q).foldl (fun (p : Pt) _ => pt p.y (-p.x) p.z) p
    l.mapIdx fun i (r, z) => #[pt r 0 z, pt r (-(k i) * r) z, pt (k i * r) (-r) z, pt 0 (-r) z].map turn
  let even := fun (_ : Nat) => (0.56 : Float)
  let rim := ring #[(1.4, 2.4), (1.3375, 2.53125), (1.4375, 2.53125), (1.5, 2.4)] even
  let body := rim ++ ring #[(1.5, 2.4), (1.75, 1.875), (2, 1.35), (2, 0.9)] even ++ ring #[(2, 0.9), (2, 0.45), (1.5, 0.225), (1.5, 0.15)] even ++
    ring #[(1.5, 0.15), (1.5, 0.075), (1.425, 0), (0, 0)] even
  let brim := ring #[(0.2, 2.7), (0.4, 2.55), (1.3, 2.55), (1.3, 2.4)] even
  let lid := ring #[(0, 3.15), (0.8, 3.15), (0, 2.85), (0.2, 2.7)] (fun i => if i = 1 then 0.5625 else 0.56) ++ brim
  let disk := fun (l : Array Path) => Net.lid (pt 0 0 2.4) l
  -- A tube of two patches and their images across y = 0, closed flat at its ends: what tells its inside, and its patches.
  let tube := fun (l : Array (Array (Array (Float × Float × Float)))) =>
    let a := l.map fun c => c.map fun r => r.map fun (x, y, z) => pt x y z
    let b := a.map fun c => c.map fun r => (r.map fun p => pt p.x (-p.y) p.z).reverse
    let end_ := fun (k i : Nat) =>
      let r := (a[k]!)[i]!; let s := (b[k]!)[i]!
      Net.lid ((r[0]!).mix r[3]! 0.5) #[Net.bez r, Net.bez s]
    let walls := (a ++ b).map sheet
    (⟨walls, (Net.closed (walls ++ end_ 0 0 ++ end_ 1 3)).side, false⟩ : Shape)
  let mouth := #[(2.7, 0, 2.4), (2.7, -0.25, 2.4), (3.3, -0.25, 2.4), (3.3, 0, 2.4)]
  let spout := tube #[
    #[#[(1.7, 0, 1.425), (1.7, -0.66, 1.425), (1.7, -0.66, 0.6), (1.7, 0, 0.6)],
      #[(2.6, 0, 1.425), (2.6, -0.66, 1.425), (3.1, -0.66, 0.825), (3.1, 0, 0.825)],
      #[(2.3, 0, 2.1), (2.3, -0.25, 2.1), (2.4, -0.25, 2.025), (2.4, 0, 2.025)], mouth],
    #[mouth, #[(2.8, 0, 2.475), (2.8, -0.25, 2.475), (3.525, -0.25, 2.49375), (3.525, 0, 2.49375)],
      #[(2.9, 0, 2.475), (2.9, -0.15, 2.475), (3.45, -0.15, 2.5125), (3.45, 0, 2.5125)],
      #[(2.8, 0, 2.4), (2.8, -0.15, 2.4), (3.2, -0.15, 2.4), (3.2, 0, 2.4)]]]
  let bend := #[(-2.7, 0, 1.8), (-2.7, -0.3, 1.8), (-3, -0.3, 1.8), (-3, 0, 1.8)]
  let handle := tube #[
    #[#[(-1.6, 0, 2.025), (-1.6, -0.3, 2.025), (-1.5, -0.3, 2.25), (-1.5, 0, 2.25)],
      #[(-2.3, 0, 2.025), (-2.3, -0.3, 2.025), (-2.5, -0.3, 2.25), (-2.5, 0, 2.25)],
      #[(-2.7, 0, 2.025), (-2.7, -0.3, 2.025), (-3, -0.3, 2.25), (-3, 0, 2.25)], bend],
    #[bend, #[(-2.7, 0, 1.575), (-2.7, -0.3, 1.575), (-3, -0.3, 1.35), (-3, 0, 1.35)],
      #[(-2.5, 0, 1.125), (-2.5, -0.3, 1.125), (-2.65, -0.3, 0.9375), (-2.65, 0, 0.9375)],
      #[(-2, 0, 0.9), (-2, -0.3, 0.9), (-1.9, -0.3, 0.6), (-1.9, 0, 0.6)]]]
  let pot := Net.closed (body.map sheet ++ disk (rim.map fun c => Net.bez c[0]!))
  let cover := Net.closed (lid.map sheet ++ disk (brim.map fun c => Net.bez c[3]!))
  -- (Its opening and the spout's mouth are each one flat sheet that runs on into what is round it; the other ends are inside.)
  let opening := Net.flat (pt 0 0 2.4) (pt 1.7 0 0) (pt 0 1.7 0)
  let lip := Net.flat (pt 3 0 2.4) (pt 0.22 0 0) (pt 0 0.12 0)
  .ok ((⟨(body.map sheet).push opening, pot.side, false⟩ : Shape) ∪ ⟨lid.map sheet, cover.side, false⟩ ∪ ⟨spout.skins.push lip, spout.side, false⟩ ∪ handle)

end Bench.integration.utah_teapot
