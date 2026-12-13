import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.half_cylinder_every_edge_rounded

def solid (_ : Unit) : Res Net.Shape :=
  -- Every point within 1 of the bar whose sides are each 1 further in.
  let x := (15.0 : Float).sqrt; let a := Float.atan2 1 x
  let arc := fun (k : Float) =>
    let t := fun (u : Float) => a + (Net.pi - 2 * a) * (k + u) / 2
    ((fun u => pt (4 * (t u).cos) (4 * (t u).sin) 0 : Path), (fun u => pt (t u).cos (t u).sin 0 : Path))
  let foot := (Net.line (pt (-x) 1 0) (pt x 1 0), (fun _ => pt 0 (-1) 0 : Path))
  .ok (roundedPrism #[arc 0, arc 1, foot] (pt 0 2 0) 1 9 1)

end Bench.fillet.half_cylinder_every_edge_rounded
