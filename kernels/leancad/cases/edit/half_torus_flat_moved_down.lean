import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.half_torus_flat_moved_down

def solid (_ : Unit) : Res Solid := (ring o zAxis 10 4 ∩ halfSpace (-zAxis) 0).edited (moving (-zAxis) 0 2)

end Bench.edit.half_torus_flat_moved_down
