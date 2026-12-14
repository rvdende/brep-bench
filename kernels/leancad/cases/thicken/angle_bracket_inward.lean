import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.angle_bracket_inward

def solid (_ : Unit) : Res Solid := Sheet.thickened bracket 0 1

end Bench.thicken.angle_bracket_inward
