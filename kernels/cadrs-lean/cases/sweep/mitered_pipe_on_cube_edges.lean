import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.mitered_pipe_on_cube_edges

def solid (_ : Unit) : Res Solid :=
  let run := fun (a b : P3) => prim [(.cyl a (b - a) 4, false)] (some ((Box.point a).join (Box.point b) |>.grow 2))
  let p := vec 30 0 0
  let q := vec 30 30 0
  let m := halfSpace (vec 1 1 0) 30
  let m' := halfSpace (vec 0 (-1) (-1)) (-30)
  .ok ((run o p ∩ halfSpace (vec (-1) 0 0) 0 ∩ m) ∪ (run p q ∩ halfSpace (vec (-1) (-1) 0) (-30) ∩ halfSpace (vec 0 1 1) 30) ∪
    (run q (vec 30 30 30) ∩ m' ∩ halfSpace zAxis 30))

end Bench.sweep.mitered_pipe_on_cube_edges
