import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.plate_full_round

def solid (_ : Unit) : Res Solid := (block o (vec 40 30 6)).filleted (fun _ => true) 3

end Bench.fillet.plate_full_round
