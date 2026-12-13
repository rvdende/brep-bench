import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_open_top_outward_sharp

def solid (_ : Unit) : Res Solid := do return (← bench10.sharply 1 top) \ bench10

end Bench.shell.box_open_top_outward_sharp
