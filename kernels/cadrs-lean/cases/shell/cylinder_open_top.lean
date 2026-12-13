import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.cylinder_open_top

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).shell 1 fun s => s.kind = "plane" && !facing (-zAxis) 0 s

end Bench.shell.cylinder_open_top
