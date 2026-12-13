import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.rounded_tray

def solid (_ : Unit) : Res Solid := do (← tray).hollowed 1 top

end Bench.shell.rounded_tray
