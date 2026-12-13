import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.rounded_block_slid_aslant

def solid (_ : Unit) : Res Solid := (slidHull (corners (vec 1 1 1) (vec 9 5 3)) (vec 8 5 3)).grown 1

end Bench.swept.rounded_block_slid_aslant
