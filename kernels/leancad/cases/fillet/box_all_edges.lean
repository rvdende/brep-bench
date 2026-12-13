import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.box_all_edges

def solid (_ : Unit) : Res Solid := (cube 10).opened 1

end Bench.fillet.box_all_edges
