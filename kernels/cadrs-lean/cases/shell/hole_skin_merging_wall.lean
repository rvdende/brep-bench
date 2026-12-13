import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.hole_skin_merging_wall

def solid (_ : Unit) : Res Solid := (block o (vec 20 20 10) \ drill 15.5 10 3 (-1) 11).shell 1 (facing zAxis 10)

end Bench.shell.hole_skin_merging_wall
