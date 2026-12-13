import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.cylinder_rim_bevel_deleted

def solid (_ : Unit) : Res Solid := do (← (drill 0 0 6 0 10).bevelled (atHeight 10) planes (.two 2 2)).edited (without cones)

end Bench.edit.cylinder_rim_bevel_deleted
