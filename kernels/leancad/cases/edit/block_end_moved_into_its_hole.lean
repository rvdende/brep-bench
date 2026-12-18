import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.block_end_moved_into_its_hole

def solid (_ : Unit) : Res Solid := (block o (vec 40 30 10) \ drill 30 15 5 (-1) 11).edited (moving (vec 1 0 0) 40 (-12))

end Bench.edit.block_end_moved_into_its_hole
