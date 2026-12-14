import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.l_pocket_floor_round_as_tight_as_its_corners

def solid (_ : Unit) : Res Solid := do
  let pocket ← drawnRound [((-12, -12), 1), ((12, -12), 1), ((12, 0), 1), ((0, 0), 3), ((0, 12), 1), ((-12, 12), 1)] 3 9
  (block (vec (-20) (-20) 0) (vec 20 20 8) \ pocket).filleted (atHeight 3) 1

end Bench.fillet.l_pocket_floor_round_as_tight_as_its_corners
