import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.frustum_ring_groove_deleted

def solid (_ : Unit) : Res Solid :=
  let groove := cylinders +++ lying zAxis 8 +++ lying (-zAxis) (-12) +++ lying zAxis 12 +++ lying (-zAxis) (-8)
  (frustum o (vec 0 0 20) 6 3 \ (drill 0 0 7 8 12 \ drill 0 0 4 8 12)).edited (without groove)

end Bench.edit.frustum_ring_groove_deleted
