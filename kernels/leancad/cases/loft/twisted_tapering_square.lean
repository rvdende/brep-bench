import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.twisted_tapering_square

def solid (_ : Unit) : Res Net.Shape :=
  .ok (column (evenly 0 1 4) 4 fun i t =>
    let z := 40 * t; let r := (15 - z / 4) * (2.0).sqrt; let a := (45 + 4.5 * z + 90 * i.real) * Net.pi / 180
    pt (r * a.cos) (r * a.sin) z)

end Bench.loft.twisted_tapering_square
