import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.cup_past_its_bend

def solid (_ : Unit) : Res Solid := do (← cup 4 2 10).hollowed 3 (facing zAxis 10)

end Bench.thicken.cup_past_its_bend
