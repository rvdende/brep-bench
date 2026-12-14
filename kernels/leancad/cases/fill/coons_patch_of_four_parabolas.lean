import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.fill.coons_patch_of_four_parabolas

def solid (_ : Unit) : Res Net.Shape :=
  let arc := fun (a b c : Pt) => (Net.bez #[a, b, c] : Path)
  .ok (Net.below #[#[Net.coons (arc (pt 0 0 10) (pt 5 0 14) (pt 10 0 10)) (arc (pt 0 10 10) (pt 5 10 6) (pt 10 10 10))
    (arc (pt 0 0 10) (pt 0 5 14) (pt 0 10 10)) (arc (pt 10 0 10) (pt 10 5 6) (pt 10 10 10))]] 0)

end Bench.fill.coons_patch_of_four_parabolas
