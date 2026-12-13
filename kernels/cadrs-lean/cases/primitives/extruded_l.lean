import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.extruded_l

def solid (_ : Unit) : Res Solid := .ok (extrude [(0, 0), (20, 0), (20, 5), (5, 5), (5, 15), (0, 15)] 0 8)

end Bench.primitives.extruded_l
