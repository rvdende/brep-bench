import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.pocketed_block_grown_past_its_corners

def solid (_ : Unit) : Res Solid := do (block (vec (-20) (-15) 0) (vec 20 15 10) \ (← window 4 11)).grown 3

end Bench.offset.pocketed_block_grown_past_its_corners
