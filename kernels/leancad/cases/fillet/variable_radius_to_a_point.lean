import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_to_a_point

def solid (_ : Unit) : Res Net.Shape :=
.ok (sectioned 0 10 (fun z => let r := 2 - z / 5
  (Net.sides #[pt 0 0 0, pt 10 0 0, pt 10 (10 - r) 0, pt (10 - r) 10 0, pt 0 10 0]).set! 2 (arcOf (pt (10 - r) (10 - r) 0) r 0 90)) (pt 4 4 0))

end Bench.fillet.variable_radius_to_a_point
