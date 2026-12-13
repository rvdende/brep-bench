import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.elliptic_cylinder_grown

def solid (_ : Unit) : Res Net.Shape :=
  let l := (Array.range 4).map fun k =>
    let a := fun (t : Float) => Net.pi / 2 * (k.real + t)
    ((fun t => pt (5 * (a t).cos) (3 * (a t).sin) 0 : Path), (fun t => (pt (3 * (a t).cos) (5 * (a t).sin) 0).unit : Path))
  .ok (roundedPrism l (pt 0 0 0) 0 10 1)

end Bench.offset.elliptic_cylinder_grown
