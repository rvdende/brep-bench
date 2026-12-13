import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.l_block_grown

def solid (_ : Unit) : Res Solid := (lBlock 8).grown 1

end Bench.offset.l_block_grown
