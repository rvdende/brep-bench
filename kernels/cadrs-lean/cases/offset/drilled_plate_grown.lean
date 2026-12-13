import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.drilled_plate_grown

def solid (_ : Unit) : Res Solid := (drilled 10 4 3).grown 1

end Bench.offset.drilled_plate_grown
