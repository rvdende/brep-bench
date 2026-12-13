import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.l_block_sides_drafted_until_its_arms_close

def solid (_ : Unit) : Res Solid :=
  let corner := halfSpace (vec (-1) 0 0) (-5) ∩ halfSpace (vec 0 (-1) 0) (-5)
  (block o (vec 20 15 8)).diff corner |> lean upright 0 30

end Bench.draft.l_block_sides_drafted_until_its_arms_close
