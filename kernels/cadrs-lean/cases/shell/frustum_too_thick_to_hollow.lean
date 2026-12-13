import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.frustum_too_thick_to_hollow

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 4) 6 3).shell 3.5 top

end Bench.shell.frustum_too_thick_to_hollow
