import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.l_block_inside_consumed

def solid (_ : Unit) : Res Solid := insideL.filleted (fun p => p.x = 3 && p.z = 3) 7

end Bench.fillet.l_block_inside_consumed
