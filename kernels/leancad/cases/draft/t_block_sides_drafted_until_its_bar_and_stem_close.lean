import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.t_block_sides_drafted_until_its_bar_and_stem_close

def solid (_ : Unit) : Res Solid :=
  let left := halfSpace (vec 1 0 0) 7 ∩ halfSpace (vec 0 (-1) 0) (-4)
  let right := halfSpace (vec (-1) 0 0) (-13) ∩ halfSpace (vec 0 (-1) 0) (-4)
  ((block o (vec 20 16 8)).diff left |>.diff right) |> lean upright 0 45

end Bench.draft.t_block_sides_drafted_until_its_bar_and_stem_close
