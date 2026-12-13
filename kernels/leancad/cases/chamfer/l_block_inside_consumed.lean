import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.l_block_inside_consumed

def solid (_ : Unit) : Res Solid := insideL.bevelled (fun p => p.x = 3 && p.z = 3) planes (.two 7 7)

end Bench.chamfer.l_block_inside_consumed
