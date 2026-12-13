import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.wide_hole_plate_grown_by_its_hole

def solid (_ : Unit) : Res Solid := (drilled 30 4 20).grown 20

end Bench.offset.wide_hole_plate_grown_by_its_hole
