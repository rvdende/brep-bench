import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.l_block_end_mixed_corner

def solid (_ : Unit) : Res Solid :=
  do
    -- (Drawn in the xz plane, along y from 0 to 10.)
    let l ← (extrudePath (0, 0) [.to (20, 0), .to (20, 6), .to (8, 6), .arc (8, 8) false (6, 8), .to (6, 20), .to (0, 20)] (-10) 0).upright
    l.filleted (fun p => p.y = 0 && (p.z = 6 || p.x = 6 || (p.x - 8) * (p.x - 8) + (p.z - 8) * (p.z - 8) = 4)) 2

end Bench.fillet.l_block_end_mixed_corner
