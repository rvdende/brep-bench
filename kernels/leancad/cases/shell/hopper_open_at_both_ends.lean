import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.hopper_open_at_both_ends

def solid (_ : Unit) : Res Solid := do
  let square := [vec (-20) (-20) 0, vec 20 (-20) 0, vec 20 20 0, vec (-20) 20 0]
  let top30 := [vec (-15) (-5) 30, vec 15 (-5) 30, vec 15 5 30, vec (-15) 5 30]
  let hopper ← Solid.loft square top30
  hopper.shell 2 fun s => top s || facing (-zAxis) 0 s

end Bench.shell.hopper_open_at_both_ends
