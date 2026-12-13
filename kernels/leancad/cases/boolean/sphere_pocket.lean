import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.sphere_pocket

def solid (_ : Unit) : Res Solid := .ok (block (vec (-10) (-10) (-10)) (vec 10 10 0) \ ball o 5)

end Bench.boolean.sphere_pocket
