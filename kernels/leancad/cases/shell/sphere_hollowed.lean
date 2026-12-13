import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.sphere_hollowed

def solid (_ : Unit) : Res Solid := (ball o 5).shell 1 fun _ => false

end Bench.shell.sphere_hollowed
