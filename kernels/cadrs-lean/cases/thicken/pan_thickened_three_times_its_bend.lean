import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.pan_thickened_three_times_its_bend

def solid (_ : Unit) : Res Solid := do (← cup 5 1 8).hollowed 3 (facing zAxis 8)

end Bench.thicken.pan_thickened_three_times_its_bend
