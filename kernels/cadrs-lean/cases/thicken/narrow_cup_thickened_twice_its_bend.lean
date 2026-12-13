import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.narrow_cup_thickened_twice_its_bend

def solid (_ : Unit) : Res Solid := do (← cup 3 2 10).hollowed 4 (facing zAxis 10)

end Bench.thicken.narrow_cup_thickened_twice_its_bend
