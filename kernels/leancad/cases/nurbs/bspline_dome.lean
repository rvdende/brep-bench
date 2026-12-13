import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.bspline_dome

def solid (_ : Unit) : Res Net.Shape :=
  let net := domeNet #[0, 3, 7, 11, 16, 20] #[0, 5, 10, 15, 20]
    #[#[3, 5, 6, 5, 4], #[5, 9, 11, 8, 5], #[6, 12, 15, 10, 6], #[4, 10, 18, 9, 5], #[5, 8, 9, 7, 4], #[2, 4, 5, 4, 3]]
  .ok ⟨Net.under (Net.splineNet 3 3 #[0, 0, 0, 0, 2/5, 2/5, 1, 1, 1, 1] #[0, 0, 0, 0, 1/3, 1, 1, 1, 1] net) 0, fun _ => 1, true⟩

end Bench.nurbs.bspline_dome
