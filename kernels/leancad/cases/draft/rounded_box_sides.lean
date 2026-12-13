import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.rounded_box_sides

def solid (_ : Unit) : Res Solid :=
  -- (Only the sides lean: not the planes the parts meet across.)
  let sides := cylinders +++ facing (vec 1 0 0) 30 +++ facing (vec (-1) 0 0) 0 +++ facing (vec 0 1 0) 20 +++ facing (vec 0 (-1) 0) 0
  unions ([block (vec 0 4 0) (vec 30 16 10), block (vec 4 0 0) (vec 26 20 10)] ++
    [(4, 4), (26, 4), (26, 16), (4, 16)].map fun (x, y) => drill x y 4 0 10) |> lean sides 0 5

end Bench.draft.rounded_box_sides
