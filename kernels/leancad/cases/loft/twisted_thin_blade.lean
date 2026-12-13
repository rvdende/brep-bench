import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.twisted_thin_blade

def solid (_ : Unit) : Res Net.Shape :=
  .ok (column (evenly 0 1 8) 4 fun i t =>
    let a := 2 * Net.pi * t
    let (x, y) := #[(20.0, 0.2), (-20, 0.2), (-20, -0.2), (20, -0.2)][i]!
    pt (x * a.cos - y * a.sin) (x * a.sin + y * a.cos) (60 * t))

end Bench.loft.twisted_thin_blade
