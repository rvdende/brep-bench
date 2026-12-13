import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.l_block_open_at_its_step_outward_sharp

def solid (_ : Unit) : Res Solid := do return (← stepBlock.sharply 1 (facing (vec 0 (-1) 0) (-5))) \ stepBlock

end Bench.shell.l_block_open_at_its_step_outward_sharp
