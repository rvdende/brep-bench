import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.rectangle

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨halfSpace zAxis 0, block (vec 0 0 (-1)) (vec 10 8 1)⟩ 2 0

end Bench.thicken.rectangle
