import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.nurbs_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let w := (0.5 : Float).sqrt
  let c := #[pt 5 0 0, pt 5 5 0, pt 0 5 0, pt (-5) 5 0, pt (-5) 0 0, pt (-5) (-5) 0, pt 0 (-5) 0, pt 5 (-5) 0, pt 5 0 0]
  let l := (Array.range 4).map fun i => (fun (t : Float) =>
    let x := (1 - t) * (1 - t); let y := 2 * t * (1 - t) * w; let z := t * t
    (c[2 * i]!.smul x + c[2 * i + 1]!.smul y + c[2 * i + 2]!.smul z).smul (1 / (x + y + z)) : Path)
  let s := drum l (fun p => p.len - 5) 0 10
  .ok (s.rounded (Net.ways (wallsOf s 4) (floorAt 10 9) 1 false) 1.5)

end Bench.fillet.nurbs_cylinder_rim
