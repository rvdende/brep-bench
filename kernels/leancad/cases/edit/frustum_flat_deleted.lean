import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.frustum_flat_deleted

def solid (_ : Unit) : Res Solid :=
(frustum o (vec 0 0 20) 6 3 ∩ halfSpace (vec 0 (-1) 0) 4).edited (without (lying (vec 0 (-1) 0) 4))

end Bench.edit.frustum_flat_deleted
