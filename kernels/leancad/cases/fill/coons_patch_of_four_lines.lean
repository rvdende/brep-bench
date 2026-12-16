import cases.util
open LeanKernel Solid Bench

namespace Bench.fill.coons_patch_of_four_lines

def solid (_ : Unit) : Res Solid := 
  let half := fun (x : Surd) => x / 2
  .ok (Solid.block (vec 0 0 0) (vec 10 10 20) ∩
    prim [(.saddle (vec 5 5 (half 15)) (vec 5 0 (half 5)) (vec 0 5 (half 5)) (vec 0 0 (half 5)), false)] none)

end Bench.fill.coons_patch_of_four_lines
