import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.cube_spun_on_its_diagonal_inside_a_block

def solid (_ : Unit) : Res Solid :=
  do return block (vec (-3) (-3) (-3)) (vec 3 3 3) \ (← (block (vec (-1) (-1) (-1)) (vec 1 1 1)).spin o (vec 1 1 1))

end Bench.swept.cube_spun_on_its_diagonal_inside_a_block
