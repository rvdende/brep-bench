import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.drilled_block_open_top

def solid (_ : Unit) : Res Solid := (block o (vec 20 20 10) \ drill 10 10 3 (-1) 11).shell 1 (facing zAxis 10)

end Bench.shell.drilled_block_open_top
