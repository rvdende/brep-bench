import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.elliptic_cylinder

def solid (_ : Unit) : Res Solid := .ok (ellipticCylinder 5 3 0 10)

end Bench.geometry.elliptic_cylinder
