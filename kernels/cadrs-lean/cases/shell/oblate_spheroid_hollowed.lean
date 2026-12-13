import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.oblate_spheroid_hollowed

def solid (_ : Unit) : Res Solid := (spheroid 6 3).hollowed 1 fun _ => false

end Bench.shell.oblate_spheroid_hollowed
