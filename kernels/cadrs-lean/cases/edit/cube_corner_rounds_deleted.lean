import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.cube_corner_rounds_deleted

def solid (_ : Unit) : Res Solid := do (cube 10 ∩ (← (block (vec (-9) (-9) (-9)) (vec 8 8 8)).grown 2)).edited (without rounds)

end Bench.edit.cube_corner_rounds_deleted
