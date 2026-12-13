import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.g2_edge

def solid (_ : Unit) : Res Net.Shape :=
  let l := #[pt 0 0 0, pt 20 0 0, pt 20 7 0, pt 17 10 0, pt 0 10 0]
  let l := (Net.sides l).set! 2 (Net.bez #[pt 20 7 0, pt 20 8.5 0, pt 20 10 0, pt 18.5 10 0, pt 17 10 0])
  .ok (inFrame (sideways 10) (sectioned 0 10 (fun _ => l) (pt 10 5 0)))

end Bench.fillet.g2_edge
