import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.open_box_inward

def solid (_ : Unit) : Res Solid := Sheet.thickened openBox 0 1

end Bench.thicken.open_box_inward
