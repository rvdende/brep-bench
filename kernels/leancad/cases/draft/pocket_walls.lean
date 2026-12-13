import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.pocket_walls

def solid (_ : Unit) : Res Solid :=
  let pocket := facing (vec 1 0 0) 32 +++ facing (vec (-1) 0 0) (-8) +++ facing (vec 0 1 0) 22 +++ facing (vec 0 (-1) 0) (-8)
  (block o (vec 40 30 15) \ block (vec 8 8 5) (vec 32 22 15)) |> lean pocket 5 5

end Bench.draft.pocket_walls
