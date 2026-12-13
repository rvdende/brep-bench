import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.bent_flange

def solid (_ : Unit) : Res Solid := do (← flange).wrapped 1 fun s => !flangeSheet s

end Bench.thicken.bent_flange
