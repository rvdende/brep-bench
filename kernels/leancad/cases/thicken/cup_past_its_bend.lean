import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.cup_past_its_bend

def solid (_ : Unit) : Res Solid := do Sheet.thickened (← openCup 4 2 10) 0 3

end Bench.thicken.cup_past_its_bend
