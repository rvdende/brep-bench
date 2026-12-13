import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.l_prism_convex_edges

def solid (_ : Unit) : Res Solid := (extrude [(0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7)] 0 5).opened 1

end Bench.fillet.l_prism_convex_edges
