import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_cube_turned_about_its_edge_common

def solid (_ : Unit) : Res Solid := do
  let (c, s) := degrees 1.2
  return cube 0.001 ∩ (← (cube 0.001).turned c s)

end Bench.tangent.small_cube_turned_about_its_edge_common
