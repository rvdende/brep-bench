import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.frustum_rim_bevel_deleted

def solid (_ : Unit) : Res Solid :=
(revolve [(0, 0), (6, 0), (3.5, 5), (2, 6), (0, 6)]).edited (without fun s => match s with | .cone _ _ k2 => k2 ≠ ratio 1 4 | _ => false)

end Bench.edit.frustum_rim_bevel_deleted
