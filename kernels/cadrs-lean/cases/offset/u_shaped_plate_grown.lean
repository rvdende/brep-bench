import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.u_shaped_plate_grown

def solid (_ : Unit) : Res Solid := (extrude [(0, 0), (9, 0), (9, 9), (6, 9), (6, 3), (3, 3), (3, 9), (0, 9)] 0 2).grown 1

end Bench.offset.u_shaped_plate_grown
