import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.plate_rim_over_a_blended_lug

def solid (_ : Unit) : Res Solid := do
  let plate ← drawnRound [((-40, -25), 10), ((40, -25), 10), ((40, 25), 10), ((-40, 25), 10)] 0 13
  let blended ← (plate ∪ drill 0 25 9 0 13).filleted (fun p => p.y = 25 && p.x * p.x = 81) 8
  blended.filleted (atHeight 0) 2

end Bench.fillet.plate_rim_over_a_blended_lug
