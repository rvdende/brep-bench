import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.offset_hole_sphere

def solid (_ : Unit) : Res Solid := .ok (ball o 20 \ Solid.cylinder (vec 5 (-21) 0) (vec 5 21 0) 6)

end Bench.boolean.offset_hole_sphere
