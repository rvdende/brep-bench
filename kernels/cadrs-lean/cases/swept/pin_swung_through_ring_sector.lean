import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.pin_swung_through_ring_sector

def solid (_ : Unit) : Res Solid :=
  -- The pin's side keeps |z| ≤ 1/2, and its end's rim turns on a sphere about the origin.
  .ok (ringSector \ (ball o (sqrt (121 + 0.25)) ∩ halfSpace zAxis 0.5 ∩ halfSpace (-zAxis) 0.5))

end Bench.swept.pin_swung_through_ring_sector
