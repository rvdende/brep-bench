import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.narrow_cup_thickened_twice_its_bend

def solid (_ : Unit) : Res Solid := do Sheet.thickened (← openCup 3 2 10) 0 4

end Bench.thicken.narrow_cup_thickened_twice_its_bend
