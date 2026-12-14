import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.pocket_floor_round_as_tight_as_its_corners

def solid (_ : Unit) : Res Solid := do
  let pocket ← drawnRound [((-25, -15), 4), ((25, -15), 4), ((25, 15), 4), ((-25, 15), 4)] 6 17
  (block (vec (-40) (-30) 0) (vec 40 30 16) \ pocket).filleted (atHeight 6) 4

end Bench.fillet.pocket_floor_round_as_tight_as_its_corners
