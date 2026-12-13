import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.l_block_inside_round_deleted

def solid (_ : Unit) : Res Solid := do (← (lBlock 8).filleted (fun p => p.x = 5 && p.y = 5) 2).edited (without cylinders)

end Bench.edit.l_block_inside_round_deleted
