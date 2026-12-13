import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.prolate_spheroid_hollowed

def solid (_ : Unit) : Res Solid := (spheroid 3 6).hollowed 1 fun _ => false

end Bench.shell.prolate_spheroid_hollowed
