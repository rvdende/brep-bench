import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.bent_flange_past_its_bend

def solid (_ : Unit) : Res Solid := do Sheet.thickened (← flange) 0 3

end Bench.thicken.bent_flange_past_its_bend
