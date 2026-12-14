import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.open_box_outward_rounded

def solid (_ : Unit) : Res Solid := Sheet.thickened openBox 1 0

end Bench.thicken.open_box_outward_rounded
