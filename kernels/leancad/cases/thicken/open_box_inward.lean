import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.open_box_inward

def solid (_ : Unit) : Res Solid := (cube 10).hollowed 1 (facing zAxis 10)

end Bench.thicken.open_box_inward
