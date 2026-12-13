import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.cylinder_side_open

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).shell 1 fun s => s.kind = "cylinder"

end Bench.shell.cylinder_side_open
