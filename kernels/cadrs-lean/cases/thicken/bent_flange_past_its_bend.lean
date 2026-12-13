import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.bent_flange_past_its_bend

def solid (_ : Unit) : Res Solid := do (← flange).hollowed 3 fun s => !flangeSheet s

end Bench.thicken.bent_flange_past_its_bend
