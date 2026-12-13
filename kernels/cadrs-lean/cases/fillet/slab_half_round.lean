import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.slab_half_round

def solid (_ : Unit) : Res Solid := (block o (vec 10 4 6)).filleted (fun p => p.z = 6 && (p.y = 0 || p.y = 4)) 2

end Bench.fillet.slab_half_round
