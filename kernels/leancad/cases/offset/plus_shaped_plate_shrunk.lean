import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.plus_shaped_plate_shrunk

def solid (_ : Unit) : Res Solid := (extrude plus 0 4).shrunk 1

end Bench.offset.plus_shaped_plate_shrunk
