import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ring_slid_flat_past_its_hole

def solid (_ : Unit) : Res Solid :=
  -- (The ring is at each height a disc with a hole that it passes over on its way.)
  carried (0, -2) [.to (6, -2), .arc (6, 0) true (6, 2), .to (0, 2)] o [.to (vec 15 0 0)]

end Bench.swept.ring_slid_flat_past_its_hole
