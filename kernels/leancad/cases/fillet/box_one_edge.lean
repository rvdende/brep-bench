import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.box_one_edge

def solid (_ : Unit) : Res Solid := (cube 10).filleted (fun p => p.x = 10 && p.y = 10) 2

end Bench.fillet.box_one_edge
