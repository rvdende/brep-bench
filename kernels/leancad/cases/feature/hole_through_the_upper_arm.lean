import cases.util
open LeanKernel Solid Bench

namespace Bench.feature.hole_through_the_upper_arm

def solid (_ : Unit) : Res Solid := do
  let bracket := (extrude [(0, 0), (40, 0), (40, 6), (6, 6), (6, 24), (40, 24), (40, 30), (0, 30)] (-10) 10).upright
  -- (The gap's floor is the first wall's far side: the drill stops in the gap.)
  return (← bracket) \ drill 28 0 4 24 31

end Bench.feature.hole_through_the_upper_arm
