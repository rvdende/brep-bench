import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.pan_thickened_three_times_its_bend

def solid (_ : Unit) : Res Solid := do Sheet.thickened (← openCup 5 1 8) 0 3

end Bench.thicken.pan_thickened_three_times_its_bend
