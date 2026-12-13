import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.l_block_riser_moved

def solid (_ : Unit) : Res Solid := do
(← (extrude [(0, 0), (40, 0), (40, 10), (15, 10), (15, 30), (0, 30)] (-20) 0).upright).edited (moving (vec 1 0 0) 15 10)

end Bench.edit.l_block_riser_moved
