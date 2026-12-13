import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.half_cylinder_boss_tangent

def solid (_ : Unit) : Res Solid := .ok (blockA ∪ drill 10 5 5 0 10)

end Bench.boolean.half_cylinder_boss_tangent
