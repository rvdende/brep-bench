import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.rounded_block_slid_aslant

def solid (_ : Unit) : Res Net.Shape :=
  -- The block 1 in from its sides, and its outline moved out and back as it rises by a round of 1 at its foot and its head.
  let round := Net.moulded {} (Net.outline #[(1, 1), (9, 1), (9, 5), (1, 5)])
    #[.arc (0, 1) 1 (-pi / 2) 0, .line (1, 1) (1, 3), .arc (0, 3) 1 0 (pi / 2)]
  .ok ((Net.Motion.slide (pt 8 5 3)).steady round)

end Bench.swept.rounded_block_slid_aslant
