import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.cylinder_parted_both_ways

def solid (_ : Unit) : Res Solid := do
  let (c, s) := degrees 3
  return (← (drill 0 0 10 10 20).drafted cylinders zAxis 10 c s) ∪ (← (drill 0 0 10 0 10).drafted cylinders (-zAxis) (-10) c s)

end Bench.draft.cylinder_parted_both_ways
