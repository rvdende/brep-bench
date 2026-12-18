import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.edge_chamfer_across_a_bore

def solid (_ : Unit) : Res Solid :=
(block o (vec 40 30 20) \ drill 20 6 4 (-1) 21).bevelled (fun p => p.y = 0 && p.z = 20) planes (.two 5 5)

end Bench.chamfer.edge_chamfer_across_a_bore
