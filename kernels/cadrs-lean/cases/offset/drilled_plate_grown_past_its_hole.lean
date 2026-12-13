import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.drilled_plate_grown_past_its_hole

def solid (_ : Unit) : Res Solid := (drilled 10 4 3).grown 4

end Bench.offset.drilled_plate_grown_past_its_hole
