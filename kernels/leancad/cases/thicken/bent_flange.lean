import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.bent_flange

def solid (_ : Unit) : Res Solid := do Sheet.thickened (← flange) 1 0

end Bench.thicken.bent_flange
