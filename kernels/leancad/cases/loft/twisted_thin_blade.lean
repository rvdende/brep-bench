import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.twisted_thin_blade

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.guided ((#[(20, 0.2), (-20, 0.2), (-20, -0.2), (20, -0.2)] : Array (Float × Float)).map fun ((x, y) : Float × Float) => ((fun t =>
    let a := 2 * Net.pi * t
    pt (x * a.cos - y * a.sin) (x * a.sin + y * a.cos) (60 * t)) : Path)) 8)

end Bench.loft.twisted_thin_blade
