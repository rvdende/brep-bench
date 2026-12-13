import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.sliver_strip

def solid (_ : Unit) : Res Solid := (block o (vec 20 10 2)).filleted (fun p => p.y = 10 && (p.z = 0 || p.z = 2)) 0.9999

end Bench.fillet.sliver_strip
