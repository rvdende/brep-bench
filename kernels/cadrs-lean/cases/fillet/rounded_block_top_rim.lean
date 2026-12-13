import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.rounded_block_top_rim

def solid (_ : Unit) : Res Solid := do
  -- Every point within 1 of the block 1 smaller, cut off at its foot.
  return (← (← drawnRound [((-9, -5), 2), ((9, -5), 2), ((9, 5), 2), ((-9, 5), 2)] (-5) 4).grown 1) ∩ halfSpace (-zAxis) 0

end Bench.fillet.rounded_block_top_rim
