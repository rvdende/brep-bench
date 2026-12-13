import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.block_bevel_deleted

def solid (_ : Unit) : Res Solid := do
(← (block o (vec 20 10 10)).bevelled (fun p => p.x = 20 && p.z = 10) planes (.two 3 3)).edited (without (lying (vec 1 0 1) 27))

end Bench.edit.block_bevel_deleted
