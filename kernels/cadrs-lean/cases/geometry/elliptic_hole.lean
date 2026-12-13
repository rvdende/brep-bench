import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.elliptic_hole

def solid (_ : Unit) : Res Solid := .ok (block (vec (-12) (-8) 0) (vec 12 8 8) \ ellipticCylinder 6 3 (-1) 9)

end Bench.geometry.elliptic_hole
