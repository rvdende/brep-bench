import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.round_shrunk_to_an_edge

def solid (_ : Unit) : Res Solid := do (← tray).hollowed 2 top

end Bench.shell.round_shrunk_to_an_edge
