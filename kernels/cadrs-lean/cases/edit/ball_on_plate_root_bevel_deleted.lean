import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.ball_on_plate_root_bevel_deleted

def solid (_ : Unit) : Res Solid := (drill 0 0 8 (-2) 0 ∪ ball (vec 0 0 1) 3 ∪ frustum o zAxis 4 3).edited (without cones)

end Bench.edit.ball_on_plate_root_bevel_deleted
