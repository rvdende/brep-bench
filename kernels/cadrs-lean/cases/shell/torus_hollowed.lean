import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.torus_hollowed

def solid (_ : Unit) : Res Solid := (ring o zAxis 6 2).shell 0.5 fun _ => false

end Bench.shell.torus_hollowed
