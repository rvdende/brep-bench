import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.box_with_a_spheroidal_cavity_grown

def solid (_ : Unit) : Res Net.Shape :=
  let l := #[pt (-10) (-10) 0, pt 10 (-10) 0, pt 10 10 0, pt (-10) 10 0]
  let sides := (Array.range 4).map fun i =>
    let a := l[i]!; let b := l[(i + 1) % 4]!; let n := ((b - a).cross (pt 0 0 1)).unit
    (Net.line a b, (fun _ => n : Path))
  let out := roundedPrism sides (pt 0 0 0) (-10) 10 1
  let box : Shape := ⟨out.skins, fun p =>
    let d := pt (max (p.x.abs - 10) 0) (max (p.y.abs - 10) 0) (max (p.z.abs - 10) 0)
    max d.len (max (p.x.abs - 11) (max (p.y.abs - 11) (p.z.abs - 11)) + 1) - 1, false⟩
  .ok (box \ ⟨spheroidSkins 6 3 (-1), fun p => spheroidFar 6 3 p + 1, false⟩)

end Bench.offset.box_with_a_spheroidal_cavity_grown
