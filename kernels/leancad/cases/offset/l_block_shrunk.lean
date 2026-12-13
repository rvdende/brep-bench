import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.l_block_shrunk

def solid (_ : Unit) : Res Solid := (lBlock 8).shrunk 1

end Bench.offset.l_block_shrunk
