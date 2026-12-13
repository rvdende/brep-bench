import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cube_turned_a_hair

def solid (_ : Unit) : Res Solid := do
  let c := block (vec (-5) (-5) 0) (vec 5 5 10)
  let (x, y) := degrees 0.001
  return c ∪ (← c.turned x y)

end Bench.tangent.cube_turned_a_hair
