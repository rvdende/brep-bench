import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.l_block_open_top

def solid (_ : Unit) : Res Solid := (lBlock 8).hollowed 1 top

end Bench.shell.l_block_open_top
