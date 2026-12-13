import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ring_lying_flat_turned_whole

def solid (_ : Unit) : Res Solid :=
  revolvePath (5, -1) [.to (11, -1), .arc (11, 0) true (11, 1), .to (5, 1), .arc (5, 0) true (5, -1)]

end Bench.swept.ring_lying_flat_turned_whole
