import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.tube_bore_ring_groove_deleted

def solid (_ : Unit) : Res Solid :=
  let groove := lying zAxis 12 +++ lying (-zAxis) (-8) +++ fun s => match s with | .cyl _ _ r2 => r2 = 36 | _ => false
  (cuts (drill 0 0 10 0 20) [drill 0 0 4 (-1) 21, drill 0 0 6 8 12]).edited (without groove)

end Bench.edit.tube_bore_ring_groove_deleted
