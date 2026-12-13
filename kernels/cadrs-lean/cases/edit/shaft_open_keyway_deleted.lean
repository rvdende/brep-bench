import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.shaft_open_keyway_deleted

def solid (_ : Unit) : Res Solid :=
  let key := lying (vec 0 1 0) (-3) +++ lying (vec 1 0 0) 1 +++ lying (vec (-1) 0 0) 1 +++ lying (-zAxis) (-8)
  (drill 0 0 5 0 20 \ block (vec (-1) (-6) 8) (vec 1 (-3) 21)).edited (without key)

end Bench.edit.shaft_open_keyway_deleted
