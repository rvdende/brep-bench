import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.l_block_open_at_its_step_sharp

def solid (_ : Unit) : Res Solid := stepBlock.shell 1 (facing (vec 0 (-1) 0) (-5))

end Bench.shell.l_block_open_at_its_step_sharp
