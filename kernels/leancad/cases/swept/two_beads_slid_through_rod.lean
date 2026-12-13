import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.two_beads_slid_through_rod

def solid (_ : Unit) : Res Solid := do
  -- Each bead's middle circle comes nearest the rod's axis at x = 11.5 - 6.
  return cuts (drill 0 0 5 0 20) [drill 5.5 0 2 (-1) 21, drill 5.5 1.5 1.5 (-1) 21, block (vec 5.5 (-2) (-1)) (vec 8 3 21)]

end Bench.swept.two_beads_slid_through_rod
