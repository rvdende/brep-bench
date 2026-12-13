import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_hollowed

def solid (_ : Unit) : Res Solid := bench10.shell 1 fun _ => false

end Bench.shell.box_hollowed
