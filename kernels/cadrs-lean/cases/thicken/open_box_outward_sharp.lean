import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.open_box_outward_sharp

def solid (_ : Unit) : Res Solid := do return (← (cube 10).sharply 1 (facing zAxis 10)) \ cube 10

end Bench.thicken.open_box_outward_sharp
