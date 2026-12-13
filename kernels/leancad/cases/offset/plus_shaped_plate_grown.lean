import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.plus_shaped_plate_grown

def solid (_ : Unit) : Res Solid := (extrude plus 0 2).grown 1

end Bench.offset.plus_shaped_plate_grown
