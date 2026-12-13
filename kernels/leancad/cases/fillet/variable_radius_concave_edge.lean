import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_concave_edge

def solid (_ : Unit) : Res Net.Shape :=
.ok (inFrame (sideways 10) (sectioned 0 10 (fun d => let r := 3 - d / 5
  (Net.sides #[pt 0 0 0, pt 20 0 0, pt 20 4 0, pt (6 + r) 4 0, pt 6 (4 + r) 0, pt 6 12 0, pt 0 12 0]).set! 3 (arcOf (pt (6 + r) (4 + r) 0) r 270 180)) (pt 3 2 0)))

end Bench.fillet.variable_radius_concave_edge
