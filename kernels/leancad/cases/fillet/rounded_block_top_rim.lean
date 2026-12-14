import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.rounded_block_top_rim

def solid (_ : Unit) : Res Solid := do
  (← drawnRound [((-10, -6), 3), ((10, -6), 3), ((10, 6), 3), ((-10, 6), 3)] 0 5).filleted (atHeight 5) 1

end Bench.fillet.rounded_block_top_rim
