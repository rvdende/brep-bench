import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.l_block_open_top_sharp

def solid (_ : Unit) : Res Solid :=
((block o (vec 20 15 8)).diff (halfSpace (vec (-1) 0 0) (-5) ∩ halfSpace (vec 0 (-1) 0) (-5))).shell 1 top

end Bench.shell.l_block_open_top_sharp
