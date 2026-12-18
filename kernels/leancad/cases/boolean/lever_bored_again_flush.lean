import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.lever_bored_again_flush

def solid (_ : Unit) : Res Solid :=
.ok ((drill 0 0 12 0 20 \ drill 0 0 8 (-1) 21 ∪ block (vec 0 (-5) 5) (vec 40 5 15)) \ drill 0 0 8 (-1) 21)

end Bench.boolean.lever_bored_again_flush
