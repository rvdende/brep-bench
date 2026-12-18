import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.edge_round_across_a_square_hole

def solid (_ : Unit) : Res Solid :=
(block o (vec 40 30 20) \ block (vec 16 2 (-1)) (vec 24 10 21)).filleted (fun p => p.y = 0 && p.z = 20) 6

end Bench.fillet.edge_round_across_a_square_hole
