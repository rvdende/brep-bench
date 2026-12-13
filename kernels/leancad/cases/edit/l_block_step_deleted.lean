import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.l_block_step_deleted

def solid (_ : Unit) : Res Solid := (lBlock 8).edited (without (lying (vec 1 0 0) 5 +++ lying (vec 0 1 0) 5))

end Bench.edit.l_block_step_deleted
