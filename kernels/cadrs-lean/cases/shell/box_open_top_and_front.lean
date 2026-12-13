import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_open_top_and_front

def solid (_ : Unit) : Res Solid := bench10.shell 1 fun s => top s || facing (vec 0 (-1) 0) 0 s

end Bench.shell.box_open_top_and_front
