import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.notched_cube_inside_corner

def solid (_ : Unit) : Res Solid := do
  -- The notch is every point within 3 of where its ball's centre may reach.
  return cube 20 \ (← (block (vec 13 13 13) (vec 30 30 30)).grown 3)

end Bench.fillet.notched_cube_inside_corner
