import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.l_pocket_floor_round_as_tight_as_its_corners

def solid (_ : Unit) : Res Solid := do
  let floor ← drawnRound [((-11, -11), 0), ((11, -11), 0), ((11, -1), 0), ((-1, -1), 4), ((-1, 11), 0), ((-11, 11), 0)] 4 20
  return block (vec (-20) (-20) 0) (vec 20 20 8) \ (← floor.grown 1)

end Bench.fillet.l_pocket_floor_round_as_tight_as_its_corners
