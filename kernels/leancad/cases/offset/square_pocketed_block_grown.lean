import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.square_pocketed_block_grown

def solid (_ : Unit) : Res Solid := (block o (vec 20 20 6) \ block (vec 6 6 3) (vec 14 14 7)).grown 1

end Bench.offset.square_pocketed_block_grown
