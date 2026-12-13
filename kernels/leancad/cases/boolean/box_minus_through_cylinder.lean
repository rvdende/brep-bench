import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.box_minus_through_cylinder

def solid (_ : Unit) : Res Solid := .ok (blockA \ drill 5 5 3 (-1) 11)

end Bench.boolean.box_minus_through_cylinder
