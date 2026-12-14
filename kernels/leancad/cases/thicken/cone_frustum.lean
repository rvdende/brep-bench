import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.cone_frustum

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨revolve [(0, 0), (6, 0), (3, 4), (0, 4)], slice 0 4⟩ 1 0

end Bench.thicken.cone_frustum
