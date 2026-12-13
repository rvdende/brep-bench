import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.recessed_plate_grown_past_its_recess

def solid (_ : Unit) : Res Solid := (block (vec (-10) (-10) 0) (vec 10 10 4) \ drill 0 0 3 3 5).grown 4

end Bench.offset.recessed_plate_grown_past_its_recess
