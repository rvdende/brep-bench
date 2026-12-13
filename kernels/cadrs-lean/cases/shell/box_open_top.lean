import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_open_top

def solid (_ : Unit) : Res Solid := bench10.shell 1 top

end Bench.shell.box_open_top
