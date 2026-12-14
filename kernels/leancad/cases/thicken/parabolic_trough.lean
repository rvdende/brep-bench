import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.thicken.parabolic_trough

def solid (_ : Unit) : Res Net.Shape :=
  let sheet := (Net.bezier ((#[(-4, 2), (0, -2), (4, 2)] : Array (Float × Float)).map fun ((x, z) : Float × Float) => #[pt x 0 z, pt x 10 z])).at_
  .ok (Net.thick { at_ := sheet } 1)

end Bench.thicken.parabolic_trough
