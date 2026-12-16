import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ring_lying_flat_turned_whole

def solid (_ : Unit) : Res Solid :=
  -- (The ring is at each height a disc with a hole that it passes over on its way.)
  carried (0, -1) [.to (3, -1), .arc (3, 0) true (3, 1), .to (0, 1)] (vec 8 0 0) [.round (0, 0) true (8, 0)]

end Bench.swept.ring_lying_flat_turned_whole
