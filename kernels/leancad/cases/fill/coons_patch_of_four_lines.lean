import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.fill.coons_patch_of_four_lines

def solid (_ : Unit) : Res Net.Shape :=
  let (a, b, c, d) := (pt 0 0 5, pt 10 0 5, pt 10 10 15, pt 0 10 5)
  .ok (Net.below #[#[Net.coons (Net.line a b) (Net.line d c) (Net.line a d) (Net.line b c)]] 0)

end Bench.fill.coons_patch_of_four_lines
