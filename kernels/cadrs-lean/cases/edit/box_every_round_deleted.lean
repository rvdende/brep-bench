import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.box_every_round_deleted

def solid (_ : Unit) : Res Solid := do (← (block (vec 2 2 2) (vec 18 14 10)).grown 2).edited (without rounds)

end Bench.edit.box_every_round_deleted
