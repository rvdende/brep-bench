import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.torus_slid_through_rod

def solid (_ : Unit) : Res Solid :=
  -- (The slide, from wholly below the rod to wholly above it, carries the near side's circle.)
  .ok (drill 0 0 5 0 20 \ (drill 5.5 0 2 (-1) 21 ∪ block (vec 5.5 (-2) (-1)) (vec 8 2 21)))

end Bench.swept.torus_slid_through_rod
