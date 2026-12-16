import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.rounded_block_slid_aslant

def solid (_ : Unit) : Res Solid :=
  -- (The round goes about what the block within it passes through.)
    let corners := [1, 9].flatMap fun x => [1, 5].flatMap fun y => [1, 3].map fun z => (vec x y z : P3)
    (slidHull corners (vec 8 5 3)).grown 1

end Bench.swept.rounded_block_slid_aslant
