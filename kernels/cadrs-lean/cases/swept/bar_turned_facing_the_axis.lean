import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bar_turned_facing_the_axis

def solid (_ : Unit) : Res Solid :=
  -- The inner side's middle line stands 10 + z tan 20° from the axis.
  let t := tanDeg 20
  .ok (ringSector ∩ revolve [(0, -2), (10 - 2 * t, -2), (10 + 2 * t, 2), (0, 2)])

end Bench.swept.bar_turned_facing_the_axis
