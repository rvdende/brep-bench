import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.plate_with_a_square_hole_grown

def solid (_ : Unit) : Res Solid := (block o (vec 10 10 2) \ block (vec 3 3 (-1)) (vec 7 7 3)).grown 1

end Bench.offset.plate_with_a_square_hole_grown
