import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.l_block_grown_sharp

def solid (_ : Unit) : Res Solid :=
((block o (vec 20 15 8)).diff (halfSpace (vec (-1) 0 0) (-5) ∩ halfSpace (vec 0 (-1) 0) (-5))).sharply 1 fun _ => false

end Bench.offset.l_block_grown_sharp
