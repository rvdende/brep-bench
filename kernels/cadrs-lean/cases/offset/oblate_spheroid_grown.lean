import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.oblate_spheroid_grown

def solid (_ : Unit) : Res Solid := (spheroid 6 3).grown 1

end Bench.offset.oblate_spheroid_grown
