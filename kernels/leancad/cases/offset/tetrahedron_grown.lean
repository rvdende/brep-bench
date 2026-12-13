import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.tetrahedron_grown

def solid (_ : Unit) : Res Solid := (hull [vec 3 3 3, vec 3 (-3) (-3), vec (-3) 3 (-3), vec (-3) (-3) 3]).grown 1

end Bench.offset.tetrahedron_grown
