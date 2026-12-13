import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.cone_open_base

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 8) 6 0).shell 1 (facing (-zAxis) 0)

end Bench.shell.cone_open_base
