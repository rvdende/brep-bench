import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.angle_bracket_sharp

def solid (_ : Unit) : Res Solid := Sheet.thickened bracket 1 0 (sharp := true)

end Bench.thicken.angle_bracket_sharp
