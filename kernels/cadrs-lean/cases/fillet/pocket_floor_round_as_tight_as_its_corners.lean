import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.pocket_floor_round_as_tight_as_its_corners

def solid (_ : Unit) : Res Solid := do
  -- The pocket is every point within 4 of what its ball's centre may reach.
  return block (vec (-40) (-30) 0) (vec 40 30 16) \ (← (block (vec (-21) (-11) 10) (vec 21 11 30)).grown 4)

end Bench.fillet.pocket_floor_round_as_tight_as_its_corners
