import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.block_top_moved_up

def solid (_ : Unit) : Res Solid := (block o (vec 40 30 10) \ drill 20 15 5 (-1) 11).edited (moving zAxis 10 6)

end Bench.edit.block_top_moved_up
