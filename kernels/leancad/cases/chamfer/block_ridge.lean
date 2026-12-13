import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.block_ridge

def solid (_ : Unit) : Res Solid :=
(block o (vec 10 4 6)).bevelled (fun p => p.z = 6 && (p.y = 0 || p.y = 4)) planes (.two 2 2)

end Bench.chamfer.block_ridge
