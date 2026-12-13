import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.ball_swung_across_its_own_center_line

def solid (_ : Unit) : Res Solid := do
  let (c, s) := degrees 120
  -- (Each ball as far round as it is the nearer of the two.)
  return unions [(ring o zAxis 1 2).sector c s, ← ((ball (vec c s 0) 2).sector c s).turned c (-s), ← ((ball (vec 1 0 0) 2).sector c s).turned c s]

end Bench.swept.ball_swung_across_its_own_center_line
