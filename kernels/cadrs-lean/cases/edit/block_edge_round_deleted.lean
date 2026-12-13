import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.block_edge_round_deleted

def solid (_ : Unit) : Res Solid := do
(← (block o (vec 20 10 10)).filleted (fun p => p.x = 20 && p.z = 10) 2).edited (without cylinders)

end Bench.edit.block_edge_round_deleted
