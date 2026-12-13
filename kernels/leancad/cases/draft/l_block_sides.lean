import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.l_block_sides

def solid (_ : Unit) : Res Solid :=
  let corner := halfSpace (vec (-1) 0 0) (-10) ∩ halfSpace (vec 0 (-1) 0) (-10)
  (block o (vec 30 25 12)).diff corner |> lean upright 0 6

end Bench.draft.l_block_sides
