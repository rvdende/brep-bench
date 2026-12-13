import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ring_slid_flat_past_its_hole

def solid (_ : Unit) : Res Solid :=
  let bar := fun (y : Surd) => Solid.cylinder (vec 0 y 0) (vec 15 y 0) 2
  -- (Half of each: the other halves are in the block between.)
  let end_ := fun (x way : Surd) => (ring (vec x 0 0) zAxis 6 2 ∪ drill x 0 6 (-2) 2) ∩ halfSpace (vec way 0 0) (way * x)
  .ok (unions [end_ 0 1, end_ 15 (-1), bar 6, bar (-6), block (vec 0 (-6) (-2)) (vec 15 6 2)])

end Bench.swept.ring_slid_flat_past_its_hole
