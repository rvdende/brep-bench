import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.l_block_end_mixed_corner

def solid (_ : Unit) : Res Net.Shape :=
  let c := pt 8 8 0
  let l := (Net.sides #[pt 0 0 0, pt 20 0 0, pt 20 6 0, pt 8 6 0, pt 6 8 0, pt 6 20 0, pt 0 20 0]).set! 3 (arcOf c 2 270 180)
  let s := inFrame (sideways 10) ⟨(sectioned 0 10 (fun _ => l) (pt 2 2 0)).skins, fun p =>
    let box := fun (x y : Float) => max (max (-p.x) (p.x - x)) (max (-p.y) (p.y - y))
    let fill := max (2 - (pt p.x p.y 0 - c).len) (max (max (p.x - 8) (p.y - 8)) (max (5 - p.x) (5 - p.y)))
    max (min (min (box 20 6) (box 6 20)) fill) (max (-p.z) (p.z - 10)), false⟩
  let walls : Shape := ⟨s.skins.extract 2 5, s.side, false⟩
  let end_ : Shape := ⟨#[Net.flat (pt 10 0 10) (pt 15 0 0) (pt 0 0 15)], fun p => -p.y, false⟩
  .ok (s.rounded (Net.ways walls end_ 2 false) 3)

end Bench.fillet.l_block_end_mixed_corner
