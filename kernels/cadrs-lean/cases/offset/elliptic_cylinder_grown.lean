import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.elliptic_cylinder_grown

def solid (_ : Unit) : Res Solid := (ellipticCylinder 5 3 0 10).grown 1

end Bench.offset.elliptic_cylinder_grown
