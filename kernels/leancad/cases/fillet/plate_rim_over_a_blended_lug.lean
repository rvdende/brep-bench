import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.plate_rim_over_a_blended_lug

def solid (_ : Unit) : Res Solid := do
  -- Two within: the lug of radius 7, its blends of radius 10, meeting 7/17 of the way between their axes.
  let x := ratio 105 17
  let y := 25 + ratio 56 17
  let core := extrudePath (-30, -23) [.to (30, -23), .arc (30, -15) true (38, -15), .to (38, 15), .arc (30, 15) true (30, 23),
    .to (15, 23), .arc (15, 33) false (x, y), .arc (0, 25) true (-x, y), .arc (-15, 33) false (-15, 23),
    .to (-30, 23), .arc (-30, 15) true (-38, 15), .to (-38, -15), .arc (-30, -15) true (-30, -23)] 2 18
  return (← core.grown 2) ∩ halfSpace zAxis 13

end Bench.fillet.plate_rim_over_a_blended_lug
