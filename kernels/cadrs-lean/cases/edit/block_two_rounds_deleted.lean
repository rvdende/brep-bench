import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.block_two_rounds_deleted

def solid (_ : Unit) : Res Solid := do
(← (block o (vec 20 10 10)).filleted (fun p => p.z = 10 && (p.y = 0 || p.y = 10)) 2).edited (without cylinders)

end Bench.edit.block_two_rounds_deleted
