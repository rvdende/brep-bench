import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.rounded_pocket_walls

def solid (_ : Unit) : Res Solid :=
  let sides := cylinders +++ facing (vec 1 0 0) 32 +++ facing (vec (-1) 0 0) (-8) +++ facing (vec 0 1 0) 22 +++ facing (vec 0 (-1) 0) (-8)
  -- Each corner's round is only used beyond its own axis.
  let round := fun x y lo hi => drill x y 4 5 15 ∩ block lo hi
  let pocket := unions [block (vec 8 12 5) (vec 32 18 15), block (vec 12 8 5) (vec 28 22 15),
    round 12 12 (vec 0 0 5) (vec 12 12 15), round 28 12 (vec 28 0 5) (vec 40 12 15),
    round 28 18 (vec 28 18 5) (vec 40 30 15), round 12 18 (vec 0 18 5) (vec 12 30 15)]
  (block o (vec 40 30 15) \ pocket) |> lean sides 5 5

end Bench.draft.rounded_pocket_walls
